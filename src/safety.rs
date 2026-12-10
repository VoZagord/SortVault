use std::path::{Component, Path, PathBuf};

/// System directory names (case-insensitive on Windows) that must never be
/// traversed or modified during sorting.
const PROTECTED_WINDOWS_DIRS: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "system volume information",
    "$recycle.bin",
    "recovery",
    "boot",
    "msocache",
    "perflogs",
    "appdata",
];

/// Critical Unix system root directories.
const PROTECTED_UNIX_PREFIXES: &[&str] = &[
    "/proc", "/sys", "/dev", "/etc", "/usr", "/bin", "/sbin", "/lib", "/lib64", "/boot", "/var",
    "/run",
];

/// Returns `true` if `path` is a protected system or critical directory.
pub fn is_protected_system_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy();
    let normalized = path_str.replace('\\', "/").to_ascii_lowercase();

    // Check Unix critical prefixes
    for prefix in PROTECTED_UNIX_PREFIXES {
        if normalized == *prefix || normalized.starts_with(&format!("{prefix}/")) {
            return true;
        }
    }

    // Check Windows drive-level system folders (e.g. C:\Windows, C:\Program Files, etc.)
    // Also protect any directory component matching critical hidden OS folders like
    // System Volume Information or $RECYCLE.BIN anywhere on a drive.
    let mut components = path.components().peekable();
    let has_prefix_or_root = matches!(
        components.peek(),
        Some(Component::Prefix(_)) | Some(Component::RootDir)
    );

    let mut depth_after_root = 0usize;
    for comp in components {
        match comp {
            Component::Prefix(_) | Component::RootDir | Component::CurDir | Component::ParentDir => {}
            Component::Normal(os_str) => {
                depth_after_root += 1;
                let name = os_str.to_string_lossy().to_ascii_lowercase();

                if name == "system volume information"
                    || name == "$recycle.bin"
                    || name == "tdata"
                    || name == ".git"
                    || name == "node_modules"
                {
                    return true;
                }

                if has_prefix_or_root && depth_after_root == 1 {
                    if PROTECTED_WINDOWS_DIRS.contains(&name.as_str()) {
                        return true;
                    }
                }
            }
        }
    }

    false
}

/// Checks if the user explicitly selected a critical system folder as the source root.
/// Note: Selecting a whole drive like `C:\` is allowed (with a warning), because
/// individual system folders on `C:\` are skipped during traversal. Selecting `C:\Windows`
/// directly is blocked.
pub fn is_blocked_source_root(path: &Path) -> bool {
    if is_protected_system_path(path) {
        return true;
    }
    let normalized = path.to_string_lossy().replace('\\', "/");
    normalized == "/"
}

/// Checks if `path` is inside (or equal to) any excluded target directory
/// or the default `Sorted_Files` output folder.
pub fn is_excluded_target(path: &Path, excluded_dirs: &[PathBuf]) -> bool {
    let norm_path = normalize_for_compare(path);
    for ex in excluded_dirs {
        let norm_ex = normalize_for_compare(ex);
        if norm_path == norm_ex || norm_path.starts_with(&norm_ex) {
            return true;
        }
    }
    false
}

/// Checks if `path` (or any of its ancestors) is explicitly locked by the user.
pub fn is_locked_path(path: &Path, locked_paths: &std::collections::HashSet<PathBuf>) -> bool {
    if locked_paths.is_empty() {
        return false;
    }
    let norm_path = normalize_for_compare(path);
    for locked in locked_paths {
        let norm_locked = normalize_for_compare(locked);
        if norm_path == norm_locked || norm_path.starts_with(&norm_locked) {
            return true;
        }
    }
    false
}

fn normalize_for_compare(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(target_os = "windows")]
    {
        let s = canonical.to_string_lossy();
        let trimmed = s.strip_prefix(r"\\?\").unwrap_or(&s);
        PathBuf::from(trimmed.to_ascii_lowercase())
    }
    #[cfg(not(target_os = "windows"))]
    {
        canonical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_protected_paths() {
        assert!(is_protected_system_path(Path::new(r"C:\Windows")));
        assert!(is_protected_system_path(Path::new(r"C:\Windows\System32")));
        assert!(is_protected_system_path(Path::new(r"C:\Program Files")));
        assert!(is_protected_system_path(Path::new(r"D:\$RECYCLE.BIN")));
        assert!(is_protected_system_path(Path::new(
            r"E:\System Volume Information"
        )));
        assert!(is_protected_system_path(Path::new("/proc/1")));
        assert!(is_protected_system_path(Path::new("/etc/passwd")));
        assert!(!is_protected_system_path(Path::new(r"C:\Users\Test\Downloads")));
    }

    #[test]
    fn blocks_critical_roots_but_allows_drive_root() {
        assert!(is_blocked_source_root(Path::new(r"C:\Windows")));
        assert!(is_blocked_source_root(Path::new("/")));
        assert!(!is_blocked_source_root(Path::new(r"D:\")));
    }
}

