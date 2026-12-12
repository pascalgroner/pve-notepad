//! File saving: write to a temporary file next to the target, flush to disk,
//! then replace the target. A crash or full disk never leaves a half-written file.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

/// Read a whole file in 4 MiB chunks, publishing the byte count in `progress`
/// so a UI thread can show a progress bar. Returns the bytes and the modification time.
pub fn read_file(path: &Path, progress: &AtomicU64) -> io::Result<(Vec<u8>, Option<SystemTime>)> {
    let mut f = File::open(path)?;
    let meta = f.metadata()?;
    let mut buf = Vec::with_capacity(meta.len() as usize);
    let mut chunk = vec![0u8; 4 << 20];
    loop {
        let n = f.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        progress.store(buf.len() as u64, Ordering::Relaxed);
    }
    Ok((buf, meta.modified().ok()))
}

/// Replace `path` with `bytes` atomically. Symlinks are followed so the link survives.
/// If a temporary file cannot be created beside the target (read-only folder), the
/// error is returned and the original is untouched.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let target = match fs::canonicalize(path) {
        Ok(p) => p,
        Err(e) if e.kind() == io::ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };
    let dir = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let name = target.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let tmp = temp_path(dir, &name.to_string_lossy());

    let result = (|| {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        // Keep the permissions (read-only flag etc.) of an existing target.
        if let Ok(meta) = fs::metadata(&target) {
            fs::set_permissions(&tmp, meta.permissions())?;
        }
        fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn temp_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!(".{name}.{}.tmp", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notepadpve_test_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn read_file_reports_progress_and_content() {
        let d = scratch("read");
        let p = d.join("r.txt");
        fs::write(&p, vec![b'a'; 5 << 20]).unwrap();
        let progress = AtomicU64::new(0);
        let (bytes, mtime) = read_file(&p, &progress).unwrap();
        assert_eq!(bytes.len(), 5 << 20);
        assert_eq!(progress.load(Ordering::Relaxed), 5 << 20);
        assert!(mtime.is_some());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn creates_and_replaces_without_leftovers() {
        let d = scratch("atomic");
        let p = d.join("a.txt");
        atomic_write(&p, b"one").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"one");
        atomic_write(&p, b"two two").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"two two");
        let names: Vec<_> = fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names.len(), 1, "temp file left behind: {names:?}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn missing_directory_is_an_error_and_target_untouched() {
        let d = scratch("missing");
        let p = d.join("no_such_dir").join("a.txt");
        assert!(atomic_write(&p, b"x").is_err());
        fs::remove_dir_all(&d).unwrap();
    }
}
