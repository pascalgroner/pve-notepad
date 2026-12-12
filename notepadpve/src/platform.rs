//! OS integration: file type association.
//!
//! Windows: per-user registration under HKCU (no admin rights). Windows 10/11 do not
//! allow a program to make itself the default (the choice is hash-protected), so
//! registration adds notepadpve to "Open with" and to Settings > Default apps, and the
//! user picks it there once. macOS: associations come from `CFBundleDocumentTypes` in
//! the app bundle's Info.plist (packaging step, not runtime).

/// Extensions notepadpve offers to open.
pub const EXTENSIONS: &[&str] = &[".txt", ".md", ".markdown", ".log"];

const PROG_ID: &str = "notepadpve.File";
const APP_KEY: &str = "Software\\notepadpve";

/// The `reg add` / `reg delete` argument lists that register (or remove) the association.
/// Pure so it can be tested on any OS.
pub fn registry_commands(exe: &str, register: bool) -> Vec<Vec<String>> {
    let hkcu = |sub: &str| format!("HKCU\\Software\\Classes\\{sub}");
    let open_cmd = format!("\"{exe}\" \"%1\"");
    let mut v: Vec<Vec<String>> = Vec::new();
    let add = |key: String, name: Option<&str>, ty: &str, data: Option<&str>| {
        let mut a = vec!["add".to_owned(), key, "/f".into()];
        match name {
            Some(n) => a.extend(["/v".to_owned(), n.to_owned()]),
            None => a.push("/ve".into()),
        }
        a.extend(["/t".to_owned(), ty.to_owned()]);
        if let Some(d) = data {
            a.extend(["/d".to_owned(), d.to_owned()]);
        }
        a
    };
    if register {
        v.push(add(hkcu(&format!("{PROG_ID}\\shell\\open\\command")), None, "REG_SZ", Some(&open_cmd)));
        v.push(add(hkcu(&format!("{PROG_ID}\\DefaultIcon")), None, "REG_SZ", Some(&format!("{exe},0"))));
        v.push(add(hkcu(PROG_ID), None, "REG_SZ", Some("Text document (notepadpve)")));
        v.push(add(hkcu("Applications\\notepadpve.exe\\shell\\open\\command"), None, "REG_SZ", Some(&open_cmd)));
        let cap = format!("HKCU\\{APP_KEY}\\Capabilities");
        v.push(add(cap.clone(), Some("ApplicationName"), "REG_SZ", Some("notepadpve")));
        v.push(add(cap.clone(), Some("ApplicationDescription"), "REG_SZ", Some("Text and Markdown editor")));
        for ext in EXTENSIONS {
            v.push(add(format!("{cap}\\FileAssociations"), Some(ext), "REG_SZ", Some(PROG_ID)));
            v.push(add(hkcu(&format!("{ext}\\OpenWithProgids")), Some(PROG_ID), "REG_NONE", None));
        }
        v.push(add("HKCU\\Software\\RegisteredApplications".into(), Some("notepadpve"), "REG_SZ", Some(&format!("{APP_KEY}\\Capabilities"))));
    } else {
        let del = |key: String, name: Option<&str>| {
            let mut a = vec!["delete".to_owned(), key];
            if let Some(n) = name {
                a.extend(["/v".to_owned(), n.to_owned()]);
            }
            a.push("/f".into());
            a
        };
        v.push(del(hkcu(PROG_ID), None));
        v.push(del(hkcu("Applications\\notepadpve.exe"), None));
        v.push(del(format!("HKCU\\{APP_KEY}"), None));
        v.push(del("HKCU\\Software\\RegisteredApplications".into(), Some("notepadpve")));
        for ext in EXTENSIONS {
            v.push(del(hkcu(&format!("{ext}\\OpenWithProgids")), Some(PROG_ID)));
        }
    }
    v
}

/// Register (or unregister) the file types for the current user. Windows only.
#[cfg(windows)]
pub fn set_file_association(register: bool) -> std::io::Result<()> {
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    for args in registry_commands(&exe, register) {
        let out = std::process::Command::new("reg").args(&args).output()?;
        // Deleting something that is not there is fine when unregistering.
        if register && !out.status.success() {
            return Err(std::io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_owned()));
        }
    }
    if register {
        // Let Explorer pick up the new association, then show the Default apps page.
        let _ = std::process::Command::new("cmd").args(["/c", "start", "", "ms-settings:defaultapps"]).spawn();
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_file_association(_register: bool) -> std::io::Result<()> {
    Err(std::io::Error::other("file associations are set by the app bundle on this platform"))
}

/// Local date and time as "2026-12-10 08:15" for the Insert Date/Time command.
#[cfg(windows)]
pub fn local_stamp() -> String {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }
    extern "system" {
        fn GetLocalTime(t: *mut SystemTime);
    }
    let mut t = SystemTime::default();
    // SAFETY: GetLocalTime only writes the struct we pass, which has the SYSTEMTIME layout.
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute)
}

#[cfg(not(windows))]
pub fn local_stamp() -> String {
    crate::applog::timestamp().chars().take(16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_covers_every_extension_and_quotes_the_path() {
        let cmds = registry_commands("C:\\Program Files\\n p\\notepadpve.exe", true);
        for ext in EXTENSIONS {
            assert!(cmds.iter().any(|c| c.iter().any(|a| a.contains(&format!("{ext}\\OpenWithProgids")))), "{ext}");
        }
        let open = cmds.iter().find(|c| c[1].ends_with("shell\\open\\command") && c[1].contains(PROG_ID)).unwrap();
        assert_eq!(open.last().unwrap(), "\"C:\\Program Files\\n p\\notepadpve.exe\" \"%1\"");
        assert!(cmds.iter().all(|c| c[0] == "add" && c.contains(&"/f".to_owned())));
    }

    #[test]
    fn unregister_removes_prog_id_and_per_extension_links() {
        let cmds = registry_commands("x.exe", false);
        assert!(cmds.iter().all(|c| c[0] == "delete"));
        assert!(cmds.iter().any(|c| c[1].ends_with(PROG_ID)));
        assert_eq!(cmds.iter().filter(|c| c[1].ends_with("OpenWithProgids")).count(), EXTENSIONS.len());
    }
}
