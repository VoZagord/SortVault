use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::config::{AppConfig, ConflictPolicy};
use crate::error::{Result, SorterError};
use crate::safety::{
    is_blocked_source_root, is_excluded_target, is_locked_path, is_protected_system_path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractiveConflictChoice {
    Rename,
    Skip,
    Overwrite,
}

#[derive(Debug, Clone)]
pub struct PlannedMove {
    pub from: PathBuf,
    pub to: PathBuf,
    pub category: String,
    pub renamed_due_to_conflict: bool,
}

#[derive(Debug, Default)]
pub struct SortReport {
    pub dry_run: bool,
    pub moved_by_category: BTreeMap<String, usize>,
    pub skipped_count: usize,
    pub conflict_renamed_count: usize,
    pub errors: Vec<String>,
    pub planned_moves: Vec<PlannedMove>,
}

impl SortReport {
    pub fn total_moved(&self) -> usize {
        self.moved_by_category.values().sum()
    }
}

/// Generates a unique destination path by appending ` (1)`, ` (2)`, etc.
/// before the file extension.
pub fn resolve_unique_path(dest: &Path, virtual_taken: &HashSet<PathBuf>) -> PathBuf {
    if !dest.exists() && !virtual_taken.contains(dest) {
        return dest.to_path_buf();
    }

    let parent = dest.parent().unwrap_or_else(|| Path::new(""));
    let stem = dest
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let ext = dest.extension().and_then(|e| e.to_str());

    let mut counter = 1usize;
    loop {
        let candidate_name = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({counter}).{e}"),
            _ => format!("{stem} ({counter})"),
        };
        let candidate = parent.join(candidate_name);
        if !candidate.exists() && !virtual_taken.contains(&candidate) {
            return candidate;
        }
        counter += 1;
    }
}

/// Moves a file from `src` to `dst`, falling back to copy + remove
/// if `src` and `dst` are on different drives/filesystems.
fn move_file_cross_device(src: &Path, dst: &Path) -> std::io::Result<()> {
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(rename_err) => {
            // Cross-device link (EXDEV on Unix = 18, ERROR_NOT_SAME_DEVICE on Windows = 17)
            let is_cross_device = matches!(rename_err.raw_os_error(), Some(17) | Some(18));
            if is_cross_device || rename_err.kind() == std::io::ErrorKind::CrossesDevices {
                fs::copy(src, dst)?;
                fs::remove_file(src)?;
                Ok(())
            } else {
                Err(rename_err)
            }
        }
    }
}

/// Executes sorting (or dry-run simulation) on `source_root` using `config`.
pub fn run_sort<F>(
    source_root: &Path,
    config: &AppConfig,
    mut on_conflict_ask: F,
) -> Result<SortReport>
where
    F: FnMut(&Path, &Path) -> InteractiveConflictChoice,
{
    if !source_root.exists() || !source_root.is_dir() {
        return Err(SorterError::InvalidPath(format!(
            "Шлях '{}' не існує або не є папкою.",
            source_root.display()
        )));
    }

    if is_blocked_source_root(source_root) {
        return Err(SorterError::SystemPathBlocked(format!(
            "Папка '{}' є критичною системною директорією і не може бути відсортована.",
            source_root.display()
        )));
    }

    let mut excluded_dirs: Vec<PathBuf> = Vec::new();
    if config.use_output_subfolder && !config.base_output_dir_name.trim().is_empty() {
        excluded_dirs.push(source_root.join(config.base_output_dir_name.trim()));
    }
    for cat_name in config.all_category_names() {
        excluded_dirs.push(config.target_dir_for(&cat_name, source_root));
    }
    for custom in config.custom_targets.values() {
        excluded_dirs.push(custom.clone());
    }

    let mut report = SortReport {
        dry_run: config.dry_run,
        ..Default::default()
    };

    let mut walker = WalkDir::new(source_root).follow_links(false);
    if !config.recursive {
        walker = walker.max_depth(1);
    }

    let mut virtual_taken: HashSet<PathBuf> = HashSet::new();

    let iter = walker.into_iter().filter_entry(|entry| {
        if entry.depth() == 0 {
            return true;
        }
        let p = entry.path();
        if is_locked_path(p, &config.locked_paths) {
            return false;
        }
        if entry.file_type().is_dir() {
            if is_protected_system_path(p) {
                return false;
            }
            if is_excluded_target(p, &excluded_dirs) {
                return false;
            }
        }
        true
    });

    for entry_res in iter {
        let entry = match entry_res {
            Ok(e) => e,
            Err(err) => {
                report.errors.push(format!("Помилка доступу: {err}"));
                continue;
            }
        };

        if entry.depth() == 0 || entry.file_type().is_dir() {
            continue;
        }

        let src_path = entry.path();
        if !entry.file_type().is_file() {
            report.skipped_count += 1;
            continue;
        }

        let Some(category) = config.categorize_path(src_path) else {
            report.skipped_count += 1;
            continue;
        };

        let Some(file_name) = src_path.file_name() else {
            report.skipped_count += 1;
            continue;
        };

        let target_dir = config.target_dir_for(&category, source_root);
        let initial_dest = target_dir.join(file_name);

        if src_path == initial_dest {
            report.skipped_count += 1;
            continue;
        }

        let mut renamed_conflict = false;
        let has_conflict = initial_dest.exists() || virtual_taken.contains(&initial_dest);

        let final_dest = if has_conflict {
            match config.conflict_policy {
                ConflictPolicy::RenameWithSuffix => {
                    renamed_conflict = true;
                    resolve_unique_path(&initial_dest, &virtual_taken)
                }
                ConflictPolicy::Skip => {
                    report.skipped_count += 1;
                    continue;
                }
                ConflictPolicy::AskInteractive => {
                    if config.dry_run {
                        renamed_conflict = true;
                        resolve_unique_path(&initial_dest, &virtual_taken)
                    } else {
                        match on_conflict_ask(src_path, &initial_dest) {
                            InteractiveConflictChoice::Rename => {
                                renamed_conflict = true;
                                resolve_unique_path(&initial_dest, &virtual_taken)
                            }
                            InteractiveConflictChoice::Skip => {
                                report.skipped_count += 1;
                                continue;
                            }
                            InteractiveConflictChoice::Overwrite => initial_dest.clone(),
                        }
                    }
                }
            }
        } else {
            initial_dest
        };

        if config.dry_run {
            virtual_taken.insert(final_dest.clone());
            if renamed_conflict {
                report.conflict_renamed_count += 1;
            }
            *report.moved_by_category.entry(category.clone()).or_insert(0) += 1;
            report.planned_moves.push(PlannedMove {
                from: src_path.to_path_buf(),
                to: final_dest,
                category,
                renamed_due_to_conflict: renamed_conflict,
            });
        } else {
            if let Err(err) = fs::create_dir_all(&target_dir) {
                report.errors.push(format!(
                    "Не вдалося створити папку '{}': {err}",
                    target_dir.display()
                ));
                continue;
            }

            if let Err(err) = move_file_cross_device(src_path, &final_dest) {
                report.errors.push(format!(
                    "Не вдалося перемістити '{}' -> '{}': {err}",
                    src_path.display(),
                    final_dest.display()
                ));
                continue;
            }

            if renamed_conflict {
                report.conflict_renamed_count += 1;
            }
            *report.moved_by_category.entry(category).or_insert(0) += 1;
        }
    }

    if !config.dry_run && config.remove_empty_dirs && config.recursive {
        cleanup_empty_dirs(source_root, &excluded_dirs, &config.locked_paths);
    }

    Ok(report)
}

fn cleanup_empty_dirs(
    root: &Path,
    excluded_dirs: &[PathBuf],
    locked_paths: &std::collections::HashSet<PathBuf>,
) {
    let mut dirs: Vec<PathBuf> = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                let p = e.path();
                return !is_protected_system_path(p)
                    && !is_excluded_target(p, excluded_dirs)
                    && !is_locked_path(p, locked_paths);
            }
            false
        })
        .filter_map(|e| e.ok())
        .filter(|e| e.depth() > 0 && e.file_type().is_dir())
        .map(|e| e.into_path())
        .collect();

    // Remove deepest directories first
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in dirs {
        if let Ok(mut entries) = fs::read_dir(&dir) {
            if entries.next().is_none() {
                let _ = fs::remove_dir(&dir);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CATEGORY_DOCUMENTS, CATEGORY_EXECUTABLES, CATEGORY_OTHER, CATEGORY_PHOTO, CATEGORY_VIDEO};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("file_sorter_test_{name}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn categorizes_base_and_optional_extensions() {
        let mut cfg = AppConfig::default();
        assert_eq!(
            cfg.categorize_path(Path::new("movie.MP4")).as_deref(),
            Some(CATEGORY_VIDEO)
        );
        assert_eq!(
            cfg.categorize_path(Path::new("pic.jpeg")).as_deref(),
            Some(CATEGORY_PHOTO)
        );
        assert_eq!(
            cfg.categorize_path(Path::new("setup.exe")).as_deref(),
            Some(CATEGORY_EXECUTABLES)
        );
        // Documents disabled by default -> goes to "Інші"
        assert_eq!(
            cfg.categorize_path(Path::new("report.pdf")).as_deref(),
            Some(CATEGORY_OTHER)
        );

        // Enable documents
        if let Some(doc) = cfg.categories.iter_mut().find(|c| c.name == CATEGORY_DOCUMENTS) {
            doc.enabled = true;
        }
        assert_eq!(
            cfg.categorize_path(Path::new("report.pdf")).as_deref(),
            Some(CATEGORY_DOCUMENTS)
        );
    }

    #[test]
    fn dry_run_does_not_move_files_and_handles_conflicts() {
        let root = temp_dir("dry_run");
        let sub = root.join("sub");
        fs::create_dir_all(&sub).expect("create sub");

        fs::write(root.join("app.exe"), b"a").expect("write");
        fs::write(sub.join("app.exe"), b"b").expect("write");
        fs::write(root.join("photo.png"), b"c").expect("write");

        let mut cfg = AppConfig::default();
        cfg.dry_run = true;
        cfg.recursive = true;

        let report = run_sort(&root, &cfg, |_, _| InteractiveConflictChoice::Skip)
            .expect("dry run succeeds");

        assert!(report.dry_run);
        assert_eq!(report.total_moved(), 3);
        assert_eq!(report.conflict_renamed_count, 1);
        assert!(root.join("app.exe").exists());
        assert!(sub.join("app.exe").exists());
        assert!(!root.join("Sorted_Files").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_sort_moves_files_and_skips_sorted_folder() {
        let root = temp_dir("real_sort");
        let sub = root.join("nested");
        fs::create_dir_all(&sub).expect("create sub");
        let already_sorted = root.join(CATEGORY_VIDEO);
        fs::create_dir_all(&already_sorted).expect("create sorted");
        fs::write(already_sorted.join("existing.mp4"), b"v0").expect("write");

        fs::write(root.join("clip.mp4"), b"v1").expect("write");
        fs::write(sub.join("clip.mp4"), b"v2").expect("write");

        let cfg = AppConfig::default();
        let report = run_sort(&root, &cfg, |_, _| InteractiveConflictChoice::Skip)
            .expect("sort succeeds");

        assert_eq!(report.moved_by_category.get(CATEGORY_VIDEO), Some(&2));
        assert_eq!(report.conflict_renamed_count, 1);
        assert!(already_sorted.join("existing.mp4").exists());
        assert!(already_sorted.join("clip.mp4").exists());
        assert!(already_sorted.join("clip (1).mp4").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn protects_tdata_folder_during_sort() {
        let root = temp_dir("tdata_protect");
        let tdata = root.join("tdata");
        fs::create_dir_all(&tdata).expect("create tdata");
        fs::write(tdata.join("session.json"), b"secret").expect("write");
        fs::write(root.join("photo.jpg"), b"img").expect("write");

        let cfg = AppConfig::default();
        let report = run_sort(&root, &cfg, |_, _| InteractiveConflictChoice::Skip)
            .expect("sort succeeds");

        assert_eq!(report.moved_by_category.get(CATEGORY_PHOTO), Some(&1));
        assert!(tdata.join("session.json").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_locked_files_and_locked_folders() {
        let root = temp_dir("locked_test");
        let locked_dir = root.join("keep_folder");
        fs::create_dir_all(&locked_dir).expect("create locked dir");
        fs::write(locked_dir.join("inside.mp4"), b"v").expect("write");

        let locked_file = root.join("keep_photo.png");
        let free_file = root.join("move_photo.png");
        fs::write(&locked_file, b"p1").expect("write");
        fs::write(&free_file, b"p2").expect("write");

        let mut cfg = AppConfig::default();
        cfg.locked_paths.insert(locked_dir.clone());
        cfg.locked_paths.insert(locked_file.clone());

        let report = run_sort(&root, &cfg, |_, _| InteractiveConflictChoice::Skip)
            .expect("sort succeeds");

        assert_eq!(report.moved_by_category.get(CATEGORY_PHOTO), Some(&1));
        assert!(locked_dir.join("inside.mp4").exists());
        assert!(locked_file.exists());
        assert!(!free_file.exists());
        assert!(root.join(CATEGORY_PHOTO).join("move_photo.png").exists());

        let _ = fs::remove_dir_all(&root);
    }
}

