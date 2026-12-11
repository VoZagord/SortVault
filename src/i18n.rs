use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Uk,
    Ru,
    En,
    Zh,
}

impl Default for Language {
    fn default() -> Self {
        Self::Uk
    }
}

impl Language {
    pub fn short_label(&self) -> &'static str {
        match self {
            Language::Uk => "UA",
            Language::Ru => "RU",
            Language::En => "EN",
            Language::Zh => "中文",
        }
    }

    pub fn from_installer_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "ukrainian" | "uk" | "ua" => Some(Self::Uk),
            "russian" | "ru" => Some(Self::Ru),
            "english" | "en" => Some(Self::En),
            "chinese" | "zh" => Some(Self::Zh),
            _ => None,
        }
    }
}

pub fn tr(lang: Language, key: &str) -> &'static str {
    match (lang, key) {
        // Window & header
        (Language::Uk, "app_title") => "SortVault — Розумний сортувальник файлів",
        (Language::Ru, "app_title") => "SortVault — Умный сортировщик файлов",
        (Language::En, "app_title") => "SortVault — Smart File Organizer",
        (Language::Zh, "app_title") => "SortVault — 智能文件整理器",

        (Language::Uk, "theme_dark") => "Темна тема",
        (Language::Ru, "theme_dark") => "Тёмная тема",
        (Language::En, "theme_dark") => "Dark theme",
        (Language::Zh, "theme_dark") => "深色主题",

        (Language::Uk, "theme_light") => "Світла тема",
        (Language::Ru, "theme_light") => "Светлая тема",
        (Language::En, "theme_light") => "Light theme",
        (Language::Zh, "theme_light") => "浅色主题",

        // Sections
        (Language::Uk, "source_section") => "1. Джерело сортування",
        (Language::Ru, "source_section") => "1. Источник сортировки",
        (Language::En, "source_section") => "1. Source Folder",
        (Language::Zh, "source_section") => "1. 选择整理目录",

        (Language::Uk, "path_label") => "Шлях:",
        (Language::Ru, "path_label") => "Путь:",
        (Language::En, "path_label") => "Path:",
        (Language::Zh, "path_label") => "路径:",

        (Language::Uk, "path_hint") => "Наприклад: D:\\Downloads або C:\\",
        (Language::Ru, "path_hint") => "Например: D:\\Downloads или C:\\",
        (Language::En, "path_hint") => "e.g. D:\\Downloads or C:\\",
        (Language::Zh, "path_hint") => "例如: D:\\Downloads 或 C:\\",

        (Language::Uk, "choose_folder") => "Обрати папку...",
        (Language::Ru, "choose_folder") => "Выбрать папку...",
        (Language::En, "choose_folder") => "Browse...",
        (Language::Zh, "choose_folder") => "选择文件夹...",

        (Language::Uk, "quick_drives") => "Диски:",
        (Language::Ru, "quick_drives") => "Диски:",
        (Language::En, "quick_drives") => "Drives:",
        (Language::Zh, "quick_drives") => "磁盘:",

        (Language::Uk, "tree_section") => "Дерево файлів і папок (натисніть замок, щоб не сортувати)",
        (Language::Ru, "tree_section") => "Дерево файлов и папок (нажмите замок, чтобы исключить)",
        (Language::En, "tree_section") => "Folder Tree (click the lock icon to exclude from sorting)",
        (Language::Zh, "tree_section") => "文件目录树（点击锁图标即可跳过整理）",

        (Language::Uk, "refresh_tree") => "Оновити дерево",
        (Language::Ru, "refresh_tree") => "Обновить дерево",
        (Language::En, "refresh_tree") => "Refresh tree",
        (Language::Zh, "refresh_tree") => "刷新目录树",

        (Language::Uk, "clear_locks") => "Зняти всі замки",
        (Language::Ru, "clear_locks") => "Снять все замки",
        (Language::En, "clear_locks") => "Clear all locks",
        (Language::Zh, "clear_locks") => "清除所有锁定",

        (Language::Uk, "locked_count") => "Заблоковано елементів:",
        (Language::Ru, "locked_count") => "Заблокировано элементов:",
        (Language::En, "locked_count") => "Locked items:",
        (Language::Zh, "locked_count") => "已锁定项目:",

        (Language::Uk, "lock_tooltip") => "Заблокувати (не сортувати)",
        (Language::Ru, "lock_tooltip") => "Заблокировать (не сортировать)",
        (Language::En, "lock_tooltip") => "Lock (exclude from sorting)",
        (Language::Zh, "lock_tooltip") => "锁定（跳过整理）",

        (Language::Uk, "unlock_tooltip") => "Розблокувати (дозволити сортування)",
        (Language::Ru, "unlock_tooltip") => "Разблокировать (разрешить сортировку)",
        (Language::En, "unlock_tooltip") => "Unlock (allow sorting)",
        (Language::Zh, "unlock_tooltip") => "解锁（允许整理）",

        (Language::Uk, "tree_empty_hint") => "Оберіть папку або диск вище, щоб переглянути дерево файлів і поставити замки.",
        (Language::Ru, "tree_empty_hint") => "Выберите папку или диск выше, чтобы увидеть дерево файлов и поставить замки.",
        (Language::En, "tree_empty_hint") => "Select a folder or drive above to view the file tree and lock items.",
        (Language::Zh, "tree_empty_hint") => "请在上方选择文件夹或磁盘，以查看目录树并锁定无需整理的项目。",

        // Options
        (Language::Uk, "options_section") => "2. Параметри сортування",
        (Language::Ru, "options_section") => "2. Параметры сортировки",
        (Language::En, "options_section") => "2. Sorting Options",
        (Language::Zh, "options_section") => "2. 整理选项",

        (Language::Uk, "recursive_opt") => "Заходити в існуючі підпапки (рекурсивно)",
        (Language::Ru, "recursive_opt") => "Заходить в существующие подпапки (рекурсивно)",
        (Language::En, "recursive_opt") => "Include existing subfolders (recursive)",
        (Language::Zh, "recursive_opt") => "递归整理现有子文件夹",

        (Language::Uk, "ignore_dirs_hint") => "Якщо вимкнено — існуючі папки не чіпаються, сортуються лише файли в корені.",
        (Language::Ru, "ignore_dirs_hint") => "Если выключено — существующие папки не трогаются, сортируются только файлы в корне.",
        (Language::En, "ignore_dirs_hint") => "When disabled, existing folders stay untouched and only root files are sorted.",
        (Language::Zh, "ignore_dirs_hint") => "关闭后将保留现有子文件夹，仅整理根目录下的文件。",

        (Language::Uk, "remove_empty_opt") => "Видаляти порожні підпапки після сортування",
        (Language::Ru, "remove_empty_opt") => "Удалять пустые подпапки после сортировки",
        (Language::En, "remove_empty_opt") => "Remove empty subfolders after sorting",
        (Language::Zh, "remove_empty_opt") => "整理后删除空子文件夹",

        (Language::Uk, "subfolder_opt") => "Складати в окрему підпапку (інакше — прямо в корені)",
        (Language::Ru, "subfolder_opt") => "Складывать в отдельную подпапку (иначе — прямо в корне)",
        (Language::En, "subfolder_opt") => "Place into a container subfolder (otherwise in root)",
        (Language::Zh, "subfolder_opt") => "放入单独的子文件夹（否则直接放入当前目录）",

        (Language::Uk, "subfolder_name") => "Назва підпапки:",
        (Language::Ru, "subfolder_name") => "Имя подпапки:",
        (Language::En, "subfolder_name") => "Subfolder name:",
        (Language::Zh, "subfolder_name") => "子文件夹名称:",

        (Language::Uk, "sort_other_opt") => "Переміщувати решту файлів у категорію 'Інші'",
        (Language::Ru, "sort_other_opt") => "Перемещать остальные файлы в категорию 'Прочие'",
        (Language::En, "sort_other_opt") => "Move unmatched files into 'Other'",
        (Language::Zh, "sort_other_opt") => "将未匹配的文件移至“其他”分类",

        (Language::Uk, "conflicts_label") => "Конфлікти імен:",
        (Language::Ru, "conflicts_label") => "Конфликты имён:",
        (Language::En, "conflicts_label") => "Name conflicts:",
        (Language::Zh, "conflicts_label") => "文件名冲突:",

        (Language::Uk, "conflict_rename") => "Додавати суфікс (file (1).exe)",
        (Language::Ru, "conflict_rename") => "Добавлять суффикс (file (1).exe)",
        (Language::En, "conflict_rename") => "Add suffix (file (1).exe)",
        (Language::Zh, "conflict_rename") => "添加序号后缀 (file (1).exe)",

        (Language::Uk, "conflict_skip") => "Пропускати існуючі",
        (Language::Ru, "conflict_skip") => "Пропускать существующие",
        (Language::En, "conflict_skip") => "Skip existing files",
        (Language::Zh, "conflict_skip") => "跳过已存在文件",

        // Categories
        (Language::Uk, "categories_section") => "3. Категорії та цільові папки",
        (Language::Ru, "categories_section") => "3. Категории и целевые папки",
        (Language::En, "categories_section") => "3. Categories & Target Folders",
        (Language::Zh, "categories_section") => "3. 分类与目标文件夹",

        (Language::Uk, "folder_btn") => "Папка...",
        (Language::Ru, "folder_btn") => "Папка...",
        (Language::En, "folder_btn") => "Folder...",
        (Language::Zh, "folder_btn") => "目录...",

        // Actions
        (Language::Uk, "preview_btn") => "Попередній перегляд (Dry-run)",
        (Language::Ru, "preview_btn") => "Предпросмотр (Dry-run)",
        (Language::En, "preview_btn") => "Preview (Dry-run)",
        (Language::Zh, "preview_btn") => "预览模式 (Dry-run)",

        (Language::Uk, "start_btn") => "Почати сортування",
        (Language::Ru, "start_btn") => "Начать сортировку",
        (Language::En, "start_btn") => "Start Sorting",
        (Language::Zh, "start_btn") => "开始整理",

        (Language::Uk, "reset_btn") => "Скинути налаштування",
        (Language::Ru, "reset_btn") => "Сбросить настройки",
        (Language::En, "reset_btn") => "Reset",
        (Language::Zh, "reset_btn") => "重置设置",

        // Report
        (Language::Uk, "report_dry") => "Результат попереднього перегляду (Dry-run — файли не переміщено)",
        (Language::Ru, "report_dry") => "Результат предпросмотра (Dry-run — файлы не перемещены)",
        (Language::En, "report_dry") => "Preview Results (Dry-run — no files were moved)",
        (Language::Zh, "report_dry") => "预览结果（模拟运行 — 未实际移动文件）",

        (Language::Uk, "report_done") => "Сортування успішно завершено",
        (Language::Ru, "report_done") => "Сортировка успешно завершена",
        (Language::En, "report_done") => "Sorting Completed Successfully",
        (Language::Zh, "report_done") => "文件整理完成",

        (Language::Uk, "moved_label") => "Переміщено / заплановано:",
        (Language::Ru, "moved_label") => "Перемещено / запланировано:",
        (Language::En, "moved_label") => "Moved / Planned:",
        (Language::Zh, "moved_label") => "已移动 / 计划:",

        (Language::Uk, "skipped_label") => "Пропущено:",
        (Language::Ru, "skipped_label") => "Пропущено:",
        (Language::En, "skipped_label") => "Skipped:",
        (Language::Zh, "skipped_label") => "已跳过:",

        (Language::Uk, "renamed_label") => "Перейменовано:",
        (Language::Ru, "renamed_label") => "Переименовано:",
        (Language::En, "renamed_label") => "Renamed:",
        (Language::Zh, "renamed_label") => "已重命名:",

        (Language::Uk, "errors_label") => "Помилок:",
        (Language::Ru, "errors_label") => "Ошибок:",
        (Language::En, "errors_label") => "Errors:",
        (Language::Zh, "errors_label") => "错误:",

        (Language::Uk, "planned_moves") => "Заплановані переміщення (перші 200):",
        (Language::Ru, "planned_moves") => "Запланированные перемещения (первые 200):",
        (Language::En, "planned_moves") => "Planned moves (first 200):",
        (Language::Zh, "planned_moves") => "计划移动列表（前 200 项）:",

        // Modal
        (Language::Uk, "drive_modal_title") => "Підтвердження сортування диска",
        (Language::Ru, "drive_modal_title") => "Подтверждение сортировки диска",
        (Language::En, "drive_modal_title") => "Confirm Drive Sorting",
        (Language::Zh, "drive_modal_title") => "确认整理整个磁盘",

        (Language::Uk, "drive_modal_warn") => "Системні папки (Windows, Program Files, $RECYCLE.BIN, tdata) будуть пропущені автоматично.",
        (Language::Ru, "drive_modal_warn") => "Системные папки (Windows, Program Files, $RECYCLE.BIN, tdata) будут пропущены автоматически.",
        (Language::En, "drive_modal_warn") => "System folders (Windows, Program Files, $RECYCLE.BIN, tdata) will be skipped automatically.",
        (Language::Zh, "drive_modal_warn") => "系统文件夹（Windows、Program Files、$RECYCLE.BIN、tdata 等）将自动跳过。",

        (Language::Uk, "confirm_yes") => "Так, почати",
        (Language::Ru, "confirm_yes") => "Да, начать",
        (Language::En, "confirm_yes") => "Yes, start",
        (Language::Zh, "confirm_yes") => "确认开始",

        (Language::Uk, "cancel") => "Скасувати",
        (Language::Ru, "cancel") => "Отмена",
        (Language::En, "cancel") => "Cancel",
        (Language::Zh, "cancel") => "取消",

        // Errors
        (Language::Uk, "err_empty_path") => "Оберіть або введіть шлях до папки для сортування.",
        (Language::Ru, "err_empty_path") => "Выберите или введите путь к папке для сортировки.",
        (Language::En, "err_empty_path") => "Please select or enter a folder path to sort.",
        (Language::Zh, "err_empty_path") => "请选择或输入要整理的文件夹路径。",

        _ => "",
    }
}

pub fn tr_category(lang: Language, cat_id: &str) -> &str {
    match (lang, cat_id) {
        (Language::Uk, _) => cat_id,
        (Language::Ru, "Відео") => "Видео",
        (Language::Ru, "Фото") => "Фото",
        (Language::Ru, "Файли запуску") => "Исполняемые файлы",
        (Language::Ru, "Інші") => "Прочие",
        (Language::Ru, "Документи та офіс") => "Документы и офис",
        (Language::Ru, "Архіви та образи") => "Архивы и образы",
        (Language::Ru, "Аудіо") => "Аудио",
        (Language::Ru, "Код та проєкти") => "Код и проекты",
        (Language::Ru, "3D, CAD та дизайн") => "3D, CAD и дизайн",
        (Language::En, "Відео") => "Video",
        (Language::En, "Фото") => "Photos",
        (Language::En, "Файли запуску") => "Executables",
        (Language::En, "Інші") => "Other",
        (Language::En, "Документи та офіс") => "Documents & Office",
        (Language::En, "Архіви та образи") => "Archives & Images",
        (Language::En, "Аудіо") => "Audio",
        (Language::En, "Код та проєкти") => "Code & Projects",
        (Language::En, "3D, CAD та дизайн") => "3D, CAD & Design",
        (Language::Zh, "Відео") => "视频",
        (Language::Zh, "Фото") => "图片",
        (Language::Zh, "Файли запуску") => "可执行文件",
        (Language::Zh, "Інші") => "其他",
        (Language::Zh, "Документи та офіс") => "文档与办公",
        (Language::Zh, "Архіви та образи") => "压缩包与镜像",
        (Language::Zh, "Аудіо") => "音频",
        (Language::Zh, "Код та проєкти") => "代码与项目",
        (Language::Zh, "3D, CAD та дизайн") => "3D、CAD 与设计",
        _ => cat_id,
    }
}
