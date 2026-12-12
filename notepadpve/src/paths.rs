//! Where notepadpve keeps its files. Goal: one-folder deployment. Log, settings and hot-exit
//! backups all live next to the executable, so the folder can be copied or moved as a whole
//! (USB stick, another PC, another drive).
//!
//! Order: `NOTEPADPVE_HOME` (explicit override) > the executable's folder if it is writable >
//! the per-user data folder (for installs below `Program Files`, where the exe folder is read-only).

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub dir: PathBuf,
    /// True when `dir` is the executable's own folder (or the explicit override).
    pub portable: bool,
}

impl AppPaths {
    pub fn locate() -> AppPaths {
        if let Some(home) = std::env::var_os("NOTEPADPVE_HOME").map(PathBuf::from) {
            if fs::create_dir_all(&home).is_ok() && is_writable(&home) {
                return AppPaths { dir: home, portable: true };
            }
        }
        if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
            if is_writable(&dir) {
                return AppPaths { dir, portable: true };
            }
        }
        let fallback = directories::ProjectDirs::from("ch", "pve", "notepadpve").map(|d| d.data_local_dir().to_path_buf()).unwrap_or_else(std::env::temp_dir);
        let _ = fs::create_dir_all(&fallback);
        AppPaths { dir: fallback, portable: false }
    }

    pub fn with_dir(dir: PathBuf) -> AppPaths {
        AppPaths { dir, portable: true }
    }

    pub fn log_file(&self) -> PathBuf {
        self.dir.join("notepadpve.log")
    }

    pub fn config_file(&self) -> PathBuf {
        self.dir.join("notepadpve.toml")
    }

    pub fn hot_exit_dir(&self) -> PathBuf {
        self.dir.join("hot_exit")
    }
}

/// Can files be created in `dir`? (Checked by really creating one: read-only attributes and
/// ACLs make metadata checks unreliable.)
fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".notepadpve_write_test_{}", std::process::id()));
    let ok = OpenOptions::new().write(true).create_new(true).open(&probe).is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_live_in_one_folder() {
        let p = AppPaths::with_dir(PathBuf::from("X:\\app"));
        for f in [p.log_file(), p.config_file(), p.hot_exit_dir()] {
            assert!(f.starts_with("X:\\app"));
        }
    }

    #[test]
    fn explicit_override_wins_and_is_created() {
        let d = std::env::temp_dir().join(format!("notepadpve_home_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        std::env::set_var("NOTEPADPVE_HOME", &d);
        let p = AppPaths::locate();
        std::env::remove_var("NOTEPADPVE_HOME");
        assert_eq!(p.dir, d);
        assert!(p.portable);
        fs::remove_dir_all(&d).unwrap();
    }
}
