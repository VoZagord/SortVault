use std::path::{Path, PathBuf};

/// Detects available drives (Windows) or mount points (Unix) for quick selection.
pub fn detect_drives() -> Vec<PathBuf> {
    let mut drives = Vec::new();

    #[cfg(target_os = "windows")]
    {
        for letter in b'A'..=b'Z' {
            let root = format!("{}:\\", letter as char);
            let path = PathBuf::from(&root);
            if path.exists() {
                drives.push(path);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        for base in &["/mnt", "/media", "/Volumes"] {
            let base_path = Path::new(base);
            if let Ok(entries) = std::fs::read_dir(base_path) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        drives.push(p);
                    }
                }
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let home_path = PathBuf::from(home);
            if home_path.is_dir() {
                drives.push(home_path);
            }
        }
    }

    drives
}

/// Checks if a path looks like a drive root (e.g. `C:\` or `/`).
pub fn is_drive_root(path: &Path) -> bool {
    let s = path.to_string_lossy();
    #[cfg(target_os = "windows")]
    {
        let bytes = s.as_bytes();
        bytes.len() >= 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes.len() == 2 || (bytes.len() == 3 && (bytes[2] == b'\\' || bytes[2] == b'/')))
    }
    #[cfg(not(target_os = "windows"))]
    {
        s == "/"
    }
}
