//! One window per user: a second `notepadpve file` hands its files to the running instance and
//! exits. The running instance listens on a loopback port; port and a random token are kept in
//! `notepadpve.instance` next to the settings (a stale file just means nobody answers).
//!
//! Wire format: one JSON line [`Message`], answered by `ok\n`; with `wait` the connection stays
//! open and `done\n` follows when the tabs from that request are closed.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::cli::Target;
use crate::core::fileio::atomic_write_private;

const FILE: &str = "notepadpve.instance";
/// Largest accepted request (piped stdin text included).
const MAX_MESSAGE: u64 = 256 << 20;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub token: String,
    pub targets: Vec<Target>,
    pub stdin: Option<String>,
    pub wait: bool,
}

/// What the window has to do for one forwarded command line.
pub struct Request {
    pub targets: Vec<Target>,
    pub stdin: Option<String>,
    pub wait: bool,
    /// Send `()` when the tabs of this request are closed (only read when `wait` is set).
    pub done: mpsc::Sender<()>,
}

pub struct Server {
    pub rx: mpsc::Receiver<Request>,
    lock: PathBuf,
    token: String,
}

fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let s = std::collections::hash_map::RandomState::new();
    let mut a = s.build_hasher();
    a.write_u32(std::process::id());
    let mut b = std::collections::hash_map::RandomState::new().build_hasher();
    b.write_u8(1);
    format!("{:016x}{:016x}", a.finish(), b.finish())
}

impl Server {
    /// Listen and publish port and token. `wake` runs when a request arrived (repaint the window).
    pub fn start(dir: &Path, wake: impl Fn() + Send + Sync + 'static) -> std::io::Result<Server> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        let port = listener.local_addr()?.port();
        let token = token();
        let lock = dir.join(FILE);
        atomic_write_private(&lock, format!("{port}\n{token}\n").as_bytes())?;
        let (tx, rx) = mpsc::channel();
        let wake = std::sync::Arc::new(wake);
        let tok = token.clone();
        std::thread::Builder::new().name("instance-listener".into()).spawn(move || {
            for stream in listener.incoming().flatten() {
                let (tx, tok, wake) = (tx.clone(), tok.clone(), wake.clone());
                let _ = std::thread::Builder::new().name("instance-client".into()).spawn(move || serve(stream, &tok, tx, &*wake));
            }
        })?;
        Ok(Server { rx, lock, token })
    }
}

fn serve(mut stream: TcpStream, token: &str, tx: mpsc::Sender<Request>, wake: &(dyn Fn() + Send + Sync)) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut line = String::new();
    let Ok(clone) = stream.try_clone() else { return };
    if BufReader::new(clone.take(MAX_MESSAGE)).read_line(&mut line).is_err() {
        return;
    }
    let Ok(msg) = serde_json::from_str::<Message>(line.trim()) else { return };
    if msg.token != token {
        return;
    }
    let (done_tx, done_rx) = mpsc::channel();
    if tx.send(Request { targets: msg.targets, stdin: msg.stdin, wait: msg.wait, done: done_tx }).is_err() {
        return;
    }
    wake();
    if stream.write_all(b"ok\n").is_err() || !msg.wait {
        return;
    }
    if done_rx.recv().is_ok() {
        let _ = stream.write_all(b"done\n");
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Remove the file only when it is still ours (a newer instance may have replaced it).
        if std::fs::read_to_string(&self.lock).is_ok_and(|s| s.lines().nth(1) == Some(self.token.as_str())) {
            let _ = std::fs::remove_file(&self.lock);
        }
    }
}

/// Hand a command line to the running instance. `Ok(true)` when it took it (and, with `wait`,
/// when its tabs were closed); `Ok(false)` when nobody answers, so the caller starts a window.
pub fn forward(dir: &Path, targets: Vec<Target>, stdin: Option<String>, wait: bool) -> std::io::Result<bool> {
    let Ok(info) = std::fs::read_to_string(dir.join(FILE)) else { return Ok(false) };
    let mut it = info.lines();
    let (Some(port), Some(token)) = (it.next().and_then(|p| p.parse::<u16>().ok()), it.next()) else { return Ok(false) };
    let Ok(mut s) = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), Duration::from_millis(500)) else { return Ok(false) };
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    let msg = Message { token: token.to_owned(), targets, stdin, wait };
    let mut text = serde_json::to_string(&msg).map_err(std::io::Error::other)?;
    text.push('\n');
    if s.write_all(text.as_bytes()).is_err() {
        return Ok(false);
    }
    let mut reader = BufReader::new(s);
    let mut ack = String::new();
    if reader.read_line(&mut ack).is_err() || ack.trim() != "ok" {
        return Ok(false);
    }
    if wait {
        reader.get_ref().set_read_timeout(None)?;
        let mut done = String::new();
        let _ = reader.read_line(&mut done); // "done" or the window closing
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> PathBuf {
        let d = std::env::temp_dir().join(format!("notepadpve_inst_{}_{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn nobody_listening_means_start_a_window() {
        let d = dir();
        assert!(!forward(&d, vec![], None, false).unwrap(), "no lock file");
        std::fs::write(d.join(FILE), "1\nabc\n").unwrap(); // stale: port 1 refuses
        assert!(!forward(&d, vec![], None, false).unwrap());
        std::fs::write(d.join(FILE), "garbage").unwrap();
        assert!(!forward(&d, vec![], None, false).unwrap());
    }

    #[test]
    fn a_request_reaches_the_server_and_wait_blocks_until_done() {
        let d = dir();
        let server = Server::start(&d, || {}).unwrap();
        let t = Target { path: "a.txt".into(), line: Some(3), col: None };
        let (dd, t2) = (d.clone(), t.clone());
        let client = std::thread::spawn(move || forward(&dd, vec![t2], Some("piped".into()), true).unwrap());
        let req = server.rx.recv_timeout(Duration::from_secs(5)).expect("request");
        assert_eq!(req.targets, vec![t]);
        assert_eq!(req.stdin.as_deref(), Some("piped"));
        assert!(req.wait);
        std::thread::sleep(Duration::from_millis(150));
        assert!(!client.is_finished(), "--wait keeps the client until the tabs are closed");
        req.done.send(()).unwrap();
        assert!(client.join().unwrap());
        drop(server);
        assert!(!d.join(FILE).exists(), "the lock file is removed on exit");
    }

    #[test]
    fn a_wrong_token_is_ignored() {
        let d = dir();
        let server = Server::start(&d, || {}).unwrap();
        let info = std::fs::read_to_string(d.join(FILE)).unwrap();
        let port: u16 = info.lines().next().unwrap().parse().unwrap();
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let m = Message { token: "wrong".into(), targets: vec![], stdin: None, wait: false };
        writeln!(s, "{}", serde_json::to_string(&m).unwrap()).unwrap();
        assert!(server.rx.recv_timeout(Duration::from_millis(400)).is_err());
    }
}
