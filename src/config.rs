use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::i18n::Language;

pub const CATEGORY_VIDEO: &str = "Відео";
pub const CATEGORY_PHOTO: &str = "Фото";
pub const CATEGORY_EXECUTABLES: &str = "Файли запуску";
pub const CATEGORY_OTHER: &str = "Інші";

pub const CATEGORY_DOCUMENTS: &str = "Документи та офіс";
pub const CATEGORY_ARCHIVES: &str = "Архіви та образи";
pub const CATEGORY_AUDIO: &str = "Аудіо";
pub const CATEGORY_CODE: &str = "Код та проєкти";
pub const CATEGORY_CAD_3D: &str = "3D, CAD та дизайн";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Dark
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictPolicy {
    RenameWithSuffix,
    Skip,
    AskInteractive,
}

impl ConflictPolicy {
    pub fn label(&self) -> &'static str {
        match self {
            ConflictPolicy::RenameWithSuffix => "Додавати суфікс (напр. file (1).exe)",
            ConflictPolicy::Skip => "Пропускати існуючі файли",
            ConflictPolicy::AskInteractive => "Запитувати користувача",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryDef {
    pub name: String,
    pub extensions: Vec<String>,
    pub is_base: bool,
    pub enabled: bool,
}

fn default_ui_scale() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default)]
    pub locked_paths: HashSet<PathBuf>,
    #[serde(default)]
    pub use_output_subfolder: bool,
    pub base_output_dir_name: String,
    pub custom_targets: HashMap<String, PathBuf>,
    pub categories: Vec<CategoryDef>,
    pub recursive: bool,
    pub dry_run: bool,
    #[serde(default)]
    pub remove_empty_dirs: bool,
    pub conflict_policy: ConflictPolicy,
    pub sort_other: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            language: Language::Uk,
            ui_scale: 1.0,
            locked_paths: HashSet::new(),
            use_output_subfolder: false,
            base_output_dir_name: "Sorted_Files".to_string(),
            custom_targets: HashMap::new(),
            categories: default_categories(),
            recursive: true,
            dry_run: false,
            remove_empty_dirs: false,
            conflict_policy: ConflictPolicy::RenameWithSuffix,
            sort_other: true,
        }
    }
}

pub fn default_categories() -> Vec<CategoryDef> {
    vec![
        CategoryDef {
            name: CATEGORY_VIDEO.to_string(),
            extensions: vec!["mp4", "mkv", "avi", "mov", "webm", "wmv", "flv"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: true,
            enabled: true,
        },
        CategoryDef {
            name: CATEGORY_PHOTO.to_string(),
            extensions: vec!["jpg", "jpeg", "png", "webp", "gif", "bmp", "heic", "raw"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: true,
            enabled: true,
        },
        CategoryDef {
            name: CATEGORY_EXECUTABLES.to_string(),
            extensions: vec!["exe", "msi", "bat", "cmd", "sh", "appimage", "dmg"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: true,
            enabled: true,
        },
        CategoryDef {
            name: CATEGORY_DOCUMENTS.to_string(),
            extensions: vec![
                "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv", "rtf",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            is_base: false,
            enabled: false,
        },
        CategoryDef {
            name: CATEGORY_ARCHIVES.to_string(),
            extensions: vec!["zip", "rar", "7z", "tar", "gz", "iso", "img"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: false,
            enabled: false,
        },
        CategoryDef {
            name: CATEGORY_AUDIO.to_string(),
            extensions: vec!["mp3", "wav", "flac", "aac", "ogg", "m4a"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: false,
            enabled: false,
        },
        CategoryDef {
            name: CATEGORY_CODE.to_string(),
            extensions: vec![
                "rs", "py", "cpp", "c", "h", "js", "ts", "html", "css", "json", "toml", "sql",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            is_base: false,
            enabled: false,
        },
        CategoryDef {
            name: CATEGORY_CAD_3D.to_string(),
            extensions: vec!["stl", "obj", "fbx", "blend", "psd", "ai", "fig", "dwg", "dxf"]
                .into_iter()
                .map(String::from)
                .collect(),
            is_base: false,
            enabled: false,
        },
    ]
}

impl AppConfig {
    pub fn config_file_path() -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                return PathBuf::from(appdata).join("SortVault").join("config.json");
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
                return PathBuf::from(xdg).join("file-sorter").join("config.json");
            }
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home)
                    .join(".config")
                    .join("file-sorter")
                    .join("config.json");
            }
        }
        PathBuf::from("sorter_config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_file_path();
        let mut cfg = if !path.exists() {
            let cfg = Self::default();
            let _ = cfg.save();
            cfg
        } else {
            let content = fs::read_to_string(&path)?;
            serde_json::from_str(&content)?
        };

        let installer_lang_path = path.with_file_name("installer_lang.txt");
        if let Ok(lang_raw) = fs::read_to_string(&installer_lang_path) {
            if let Some(lang) = Language::from_installer_code(&lang_raw) {
                cfg.language = lang;
                let _ = cfg.save();
            }
            let _ = fs::remove_file(&installer_lang_path);
        }

        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_file_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    /// Resolves the target directory for a given category relative to `source_root`
    /// unless a custom target path is configured for that category.
    pub fn target_dir_for(&self, category_name: &str, source_root: &Path) -> PathBuf {
        if let Some(custom) = self.custom_targets.get(category_name) {
            return custom.clone();
        }
        if self.use_output_subfolder && !self.base_output_dir_name.trim().is_empty() {
            source_root
                .join(self.base_output_dir_name.trim())
                .join(category_name)
        } else {
            source_root.join(category_name)
        }
    }

    /// Returns all active category names (including `"Інші"` if enabled).
    pub fn all_category_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .categories
            .iter()
            .filter(|c| c.enabled)
            .map(|c| c.name.clone())
            .collect();
        if self.sort_other {
            names.push(CATEGORY_OTHER.to_string());
        }
        names
    }

    /// Matches a file's extension against enabled categories.
    /// Returns `None` if no category matches and `sort_other` is false.
    pub fn categorize_path(&self, path: &Path) -> Option<String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());

        if let Some(ext_str) = ext {
            for cat in &self.categories {
                if cat.enabled && cat.extensions.iter().any(|e| e == &ext_str) {
                    return Some(cat.name.clone());
                }
            }
        }

        if self.sort_other {
            Some(CATEGORY_OTHER.to_string())
        } else {
            None
        }
    }
}
