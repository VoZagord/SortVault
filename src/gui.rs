use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui;

use crate::config::{AppConfig, ConflictPolicy, ThemeMode, CATEGORY_OTHER};
use crate::drives::{detect_drives, is_drive_root};
use crate::i18n::{tr, tr_category, Language};
use crate::safety::{is_blocked_source_root, is_locked_path, is_protected_system_path};
use crate::sorter::{run_sort, InteractiveConflictChoice, SortReport};

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn load_logo_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(LOGO_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

pub fn run_gui() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1140.0, 750.0])
        .with_min_inner_size([880.0, 580.0])
        .with_title("SortVault");

    if let Some((rgba, width, height)) = load_logo_rgba() {
        viewport = viewport.with_icon(std::sync::Arc::new(egui::IconData {
            rgba,
            width,
            height,
        }));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "SortVault",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(FileSorterApp::new(&cc.egui_ctx)))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let font_candidates = [
        ("win_segoe", r"C:\Windows\Fonts\segoeui.ttf"),
        ("win_yahei", r"C:\Windows\Fonts\msyh.ttc"),
        ("win_simsun", r"C:\Windows\Fonts\simsun.ttc"),
        ("win_sym", r"C:\Windows\Fonts\seguisym.ttf"),
        ("linux_dejavu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    ];

    let mut loaded_names: Vec<String> = Vec::new();
    for (name, path) in font_candidates {
        if let Ok(bytes) = fs::read(path) {
            let mut font_data = egui::FontData::from_owned(bytes);
            if name == "win_segoe" || name == "win_yahei" {
                font_data = font_data.tweak(egui::FontTweak {
                    y_offset_factor: -0.07,
                    ..Default::default()
                });
            }
            fonts.font_data.insert(name.to_owned(), font_data);
            loaded_names.push(name.to_owned());
        }
    }

    if !loaded_names.is_empty() {
        let prop = fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default();
        for (idx, name) in loaded_names.iter().enumerate() {
            prop.insert(idx, name.clone());
        }

        let mono = fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default();
        for name in &loaded_names {
            mono.push(name.clone());
        }
        ctx.set_fonts(fonts);
    }
}

fn apply_theme(ctx: &egui::Context, theme: ThemeMode) {
    let mut visuals = match theme {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };

    visuals.window_rounding = egui::Rounding::same(10.0);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(7.0);
    visuals.widgets.inactive.rounding = egui::Rounding::same(7.0);
    visuals.widgets.hovered.rounding = egui::Rounding::same(7.0);
    visuals.widgets.active.rounding = egui::Rounding::same(7.0);

    if theme == ThemeMode::Dark {
        visuals.panel_fill = egui::Color32::from_rgb(20, 23, 30);
        visuals.extreme_bg_color = egui::Color32::from_rgb(14, 16, 22);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(28, 32, 42);
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(52, 60, 78));

        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(38, 44, 58);
        visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(38, 44, 58);
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.15, egui::Color32::from_rgb(92, 106, 134));

        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(50, 58, 76);
        visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(50, 58, 76);
        visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.3, egui::Color32::from_rgb(138, 158, 196));

        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(60, 70, 92);
        visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(60, 70, 92);
        visuals.widgets.active.bg_stroke =
            egui::Stroke::new(1.3, egui::Color32::from_rgb(165, 185, 220));
    } else {
        visuals.panel_fill = egui::Color32::from_rgb(244, 246, 250);
        visuals.extreme_bg_color = egui::Color32::from_rgb(255, 255, 255);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(255, 255, 255);
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 220, 232));

        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 255, 255);
        visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(255, 255, 255);
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.15, egui::Color32::from_rgb(165, 176, 196));

        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(235, 240, 248);
        visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(235, 240, 248);
        visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.3, egui::Color32::from_rgb(95, 128, 185));

        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(220, 228, 242);
        visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(220, 228, 242);
        visuals.widgets.active.bg_stroke =
            egui::Stroke::new(1.3, egui::Color32::from_rgb(70, 105, 170));
    }

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    ctx.set_style(style);
}

struct TreeNode {
    path: PathBuf,
    name: String,
    is_dir: bool,
    size: u64,
    expanded: bool,
    loaded: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    fn new_root(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| path.display().to_string());
        let mut node = Self {
            path,
            name,
            is_dir: true,
            size: 0,
            expanded: true,
            loaded: false,
            children: Vec::new(),
        };
        node.load_children();
        node
    }

    fn load_children(&mut self) {
        if !self.is_dir || self.loaded {
            return;
        }
        self.loaded = true;
        let Ok(entries) = fs::read_dir(&self.path) else {
            return;
        };

        let mut dirs = Vec::new();
        let mut files = Vec::new();

        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let meta = entry.metadata().ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or_else(|| p.is_dir());
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);

            let child = TreeNode {
                path: p,
                name,
                is_dir,
                size,
                expanded: false,
                loaded: false,
                children: Vec::new(),
            };

            if is_dir {
                dirs.push(child);
            } else {
                files.push(child);
            }
        }

        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        dirs.extend(files);
        self.children = dirs;
    }
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

struct FileSorterApp {
    config: AppConfig,
    source_input: String,
    drives: Vec<PathBuf>,
    logo_texture: Option<egui::TextureHandle>,
    tree_root: Option<TreeNode>,
    tree_source_path: Option<PathBuf>,
    last_report: Option<SortReport>,
    status_error: Option<String>,
    confirm_drive_modal: bool,
    pending_dry_run: bool,
}

const MIN_UI_SCALE: f32 = 0.75;
const MAX_UI_SCALE: f32 = 1.50;

impl FileSorterApp {
    fn new(ctx: &egui::Context) -> Self {
        let mut config = AppConfig::load().unwrap_or_default();
        config.ui_scale = config.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
        apply_theme(ctx, config.theme);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ctx.set_zoom_factor(config.ui_scale);
        let drives = detect_drives();
        let logo_texture = load_logo_rgba().map(|(rgba, w, h)| {
            let color_image =
                egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            ctx.load_texture("sortvault_logo", color_image, egui::TextureOptions::LINEAR)
        });
        Self {
            config,
            source_input: String::new(),
            drives,
            logo_texture,
            tree_root: None,
            tree_source_path: None,
            last_report: None,
            status_error: None,
            confirm_drive_modal: false,
            pending_dry_run: false,
        }
    }

    fn save_config(&mut self) {
        if let Err(err) = self.config.save() {
            self.status_error = Some(format!("Config error: {err}"));
        }
    }

    fn set_source_and_refresh_tree(&mut self, path_str: String) {
        self.source_input = path_str;
        self.refresh_tree();
    }

    fn refresh_tree(&mut self) {
        let trimmed = self.source_input.trim().trim_matches('"');
        if trimmed.is_empty() {
            self.tree_root = None;
            self.tree_source_path = None;
            return;
        }
        let path = PathBuf::from(trimmed);
        if path.exists() && path.is_dir() {
            self.tree_source_path = Some(path.clone());
            self.tree_root = Some(TreeNode::new_root(path));
        } else {
            self.tree_root = None;
            self.tree_source_path = None;
        }
    }

    fn trigger_sort(&mut self, dry_run: bool) {
        self.status_error = None;
        let lang = self.config.language;
        let trimmed = self.source_input.trim().trim_matches('"');
        if trimmed.is_empty() {
            self.status_error = Some(tr(lang, "err_empty_path").to_string());
            return;
        }
        let path = PathBuf::from(trimmed);
        if !path.exists() || !path.is_dir() {
            self.status_error = Some(format!("'{}' — invalid folder.", path.display()));
            return;
        }
        if is_blocked_source_root(&path) {
            self.status_error = Some(format!(
                "BLOCKED: '{}' is a protected system directory.",
                path.display()
            ));
            return;
        }

        if is_drive_root(&path) && !dry_run && !self.confirm_drive_modal {
            self.pending_dry_run = dry_run;
            self.confirm_drive_modal = true;
            return;
        }

        self.execute_sort(&path, dry_run);
    }

    fn execute_sort(&mut self, path: &Path, dry_run: bool) {
        let mut effective = self.config.clone();
        effective.dry_run = dry_run;
        if effective.conflict_policy == ConflictPolicy::AskInteractive {
            effective.conflict_policy = ConflictPolicy::RenameWithSuffix;
        }

        match run_sort(path, &effective, |_, _| InteractiveConflictChoice::Rename) {
            Ok(report) => {
                self.last_report = Some(report);
                self.status_error = None;
                if !dry_run {
                    self.refresh_tree();
                }
            }
            Err(err) => {
                self.status_error = Some(err.to_string());
            }
        }
    }
}

fn render_tree_node(
    ui: &mut egui::Ui,
    node: &mut TreeNode,
    depth: usize,
    config: &mut AppConfig,
    config_changed: &mut bool,
    lang: Language,
) {
    let is_sys = is_protected_system_path(&node.path);
    let is_locked = config.locked_paths.contains(&node.path) || is_locked_path(&node.path, &config.locked_paths);

    ui.horizontal(|ui| {
        ui.add_space((depth as f32) * 14.0);

        if node.is_dir {
            if draw_expand_triangle(ui, node.expanded).clicked() {
                node.expanded = !node.expanded;
                if node.expanded {
                    node.load_children();
                }
            }
            let dir_color = if is_sys || is_locked {
                egui::Color32::from_rgb(225, 160, 70)
            } else {
                ui.visuals().strong_text_color()
            };
            ui.label(egui::RichText::new(format!("[DIR] {}", node.name)).color(dir_color));
        } else {
            ui.add_space(20.0);
            let file_color = if is_locked {
                egui::Color32::from_rgb(225, 160, 70)
            } else {
                ui.visuals().text_color()
            };
            ui.label(egui::RichText::new(&node.name).color(file_color));
            ui.label(egui::RichText::new(format_size(node.size)).small().weak());
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if is_sys {
                ui.label(egui::RichText::new("SYS").small().weak());
            } else {
                let directly_locked = config.locked_paths.contains(&node.path);
                let tooltip = if directly_locked {
                    tr(lang, "unlock_tooltip")
                } else {
                    tr(lang, "lock_tooltip")
                };

                if draw_lock_button(ui, directly_locked, tooltip).clicked() {
                    if directly_locked {
                        config.locked_paths.remove(&node.path);
                    } else {
                        config.locked_paths.insert(node.path.clone());
                    }
                    *config_changed = true;
                }
            }
        });
    });

    if node.is_dir && node.expanded {
        for child in &mut node.children {
            render_tree_node(ui, child, depth + 1, config, config_changed, lang);
        }
    }
}

fn draw_expand_triangle(ui: &mut egui::Ui, expanded: bool) -> egui::Response {
    let size = egui::vec2(16.0, 16.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let color = if response.hovered() {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };

        let c = rect.center();
        let points = if expanded {
            vec![
                egui::pos2(c.x - 4.5, c.y - 2.5),
                egui::pos2(c.x + 4.5, c.y - 2.5),
                egui::pos2(c.x, c.y + 3.5),
            ]
        } else {
            vec![
                egui::pos2(c.x - 2.5, c.y - 4.5),
                egui::pos2(c.x + 3.5, c.y),
                egui::pos2(c.x - 2.5, c.y + 4.5),
            ]
        };

        ui.painter()
            .add(egui::Shape::convex_polygon(points, color, egui::Stroke::NONE));
    }

    response
}

fn draw_lock_button(ui: &mut egui::Ui, locked: bool, tooltip: &str) -> egui::Response {
    let size = egui::vec2(24.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if locked {
            if response.hovered() {
                egui::Color32::from_rgb(215, 85, 85)
            } else {
                egui::Color32::from_rgb(190, 68, 68)
            }
        } else if response.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            ui.visuals().widgets.inactive.bg_fill
        };

        ui.painter().rect_filled(rect, 4.0, bg);

        let fg = if locked {
            egui::Color32::WHITE
        } else {
            ui.visuals().text_color()
        };

        let c = rect.center();
        // Padlock body
        let body = egui::Rect::from_center_size(
            egui::pos2(c.x, c.y + 2.5),
            egui::vec2(10.0, 7.5),
        );
        if locked {
            ui.painter().rect_filled(body, 1.5, fg);
        } else {
            ui.painter()
                .rect_stroke(body, 1.5, egui::Stroke::new(1.4_f32, fg));
        }

        // Padlock shackle (closed if locked, shifted/open if unlocked)
        let shackle_x = if locked { c.x } else { c.x + 2.0 };
        let shackle_top = c.y - 5.5;
        let shackle_left = shackle_x - 3.0;
        let shackle_right = shackle_x + 3.0;
        let stroke = egui::Stroke::new(1.5_f32, fg);
        ui.painter().line_segment(
            [
                egui::pos2(shackle_left, c.y - 1.2),
                egui::pos2(shackle_left, shackle_top + 2.0),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(shackle_left, shackle_top + 2.0),
                egui::pos2(shackle_x, shackle_top),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(shackle_x, shackle_top),
                egui::pos2(shackle_right, shackle_top + 2.0),
            ],
            stroke,
        );
        if locked {
            ui.painter().line_segment(
                [
                    egui::pos2(shackle_right, shackle_top + 2.0),
                    egui::pos2(shackle_right, c.y - 1.2),
                ],
                stroke,
            );
        }
    }

    response.on_hover_text(tooltip)
}

impl eframe::App for FileSorterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let lang = self.config.language;

        // Handle Ctrl + (+ / - / 0) zoom shortcuts
        let mut scale_delta = 0.0_f32;
        let mut reset_scale = false;
        ctx.input(|i| {
            if i.modifiers.ctrl {
                if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                    scale_delta = 0.1;
                } else if i.key_pressed(egui::Key::Minus) {
                    scale_delta = -0.1;
                } else if i.key_pressed(egui::Key::Num0) {
                    reset_scale = true;
                }
            }
        });
        if reset_scale || scale_delta != 0.0 {
            let new_scale = if reset_scale {
                1.0
            } else {
                ((self.config.ui_scale + scale_delta) * 10.0).round() / 10.0
            }
            .clamp(MIN_UI_SCALE, MAX_UI_SCALE);

            if (new_scale - self.config.ui_scale).abs() > f32::EPSILON {
                self.config.ui_scale = new_scale;
                ctx.set_zoom_factor(self.config.ui_scale);
                self.save_config();
            }
        }

        if self.confirm_drive_modal {
            egui::Window::new(tr(lang, "drive_modal_title"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(self.source_input.trim());
                    ui.label(tr(lang, "drive_modal_warn"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr(lang, "confirm_yes")).clicked() {
                            self.confirm_drive_modal = false;
                            let path = PathBuf::from(self.source_input.trim().trim_matches('"'));
                            let dry = self.pending_dry_run;
                            self.execute_sort(&path, dry);
                        }
                        if ui.button(tr(lang, "cancel")).clicked() {
                            self.confirm_drive_modal = false;
                        }
                    });
                });
        }

        // Bottom bar with UI scale controls on the right (must be placed before CentralPanel)
        egui::TopBottomPanel::bottom("bottom_scale_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{}",
                        AppConfig::config_file_path().display()
                    ))
                    .small()
                    .weak(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can_zoom_in = self.config.ui_scale < MAX_UI_SCALE - 0.01;
                    let can_zoom_out = self.config.ui_scale > MIN_UI_SCALE + 0.01;

                    if ui.add_enabled(can_zoom_in, egui::Button::new("+").small()).clicked() {
                        self.config.ui_scale = (((self.config.ui_scale + 0.1) * 10.0).round()
                            / 10.0)
                            .clamp(MIN_UI_SCALE, MAX_UI_SCALE);
                        ctx.set_zoom_factor(self.config.ui_scale);
                        self.save_config();
                    }
                    let pct = (self.config.ui_scale * 100.0).round() as i32;
                    if ui
                        .small_button(format!("{pct}%"))
                        .on_hover_text("Ctrl + 0 (75% - 150%)")
                        .clicked()
                    {
                        self.config.ui_scale = 1.0;
                        ctx.set_zoom_factor(1.0);
                        self.save_config();
                    }
                    if ui.add_enabled(can_zoom_out, egui::Button::new("-").small()).clicked() {
                        self.config.ui_scale = (((self.config.ui_scale - 0.1) * 10.0).round()
                            / 10.0)
                            .clamp(MIN_UI_SCALE, MAX_UI_SCALE);
                        ctx.set_zoom_factor(self.config.ui_scale);
                        self.save_config();
                    }
                    ui.label(egui::RichText::new("Ctrl + / -").small().weak());
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // Top Header Bar
            ui.horizontal(|ui| {
                if let Some(tex) = &self.logo_texture {
                    ui.add(
                        egui::Image::new(tex)
                            .fit_to_exact_size(egui::vec2(30.0, 30.0))
                            .rounding(6.0),
                    );
                }
                ui.heading(egui::RichText::new(tr(lang, "app_title")).strong());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Theme toggle
                    let next_theme_label = match self.config.theme {
                        ThemeMode::Dark => tr(lang, "theme_light"),
                        ThemeMode::Light => tr(lang, "theme_dark"),
                    };
                    if ui.button(next_theme_label).clicked() {
                        self.config.theme = match self.config.theme {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                        apply_theme(ctx, self.config.theme);
                        self.save_config();
                    }

                    ui.separator();

                    // Language selector (Zh, En, Ru, Uk — right-to-left order)
                    for l in [Language::Zh, Language::En, Language::Ru, Language::Uk] {
                        let selected = self.config.language == l;
                        let btn = if selected {
                            egui::Button::new(
                                egui::RichText::new(l.short_label())
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(56, 120, 210))
                        } else {
                            egui::Button::new(l.short_label())
                        };
                        if ui.add(btn).clicked() {
                            self.config.language = l;
                            self.save_config();
                        }
                    }
                });
            });

            ui.separator();

            // Main 2-column layout: Left = Source + WinTree | Right = Options + Categories + Actions + Report
            ui.columns(2, |cols| {
                // LEFT COLUMN: Source + Directory Tree
                cols[0].group(|ui| {
                    ui.label(egui::RichText::new(tr(lang, "source_section")).strong());
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "path_label"));
                        let edit_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.source_input)
                                .desired_width(240.0)
                                .hint_text(tr(lang, "path_hint")),
                        );
                        if edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            self.refresh_tree();
                        }
                        if ui.button(tr(lang, "choose_folder")).clicked() {
                            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                self.set_source_and_refresh_tree(folder.display().to_string());
                            }
                        }
                    });

                    if !self.drives.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(tr(lang, "quick_drives"));
                            for drive in self.drives.clone() {
                                let label = drive.display().to_string();
                                if ui.small_button(&label).clicked() {
                                    self.set_source_and_refresh_tree(label);
                                }
                            }
                        });
                    }
                });

                cols[0].add_space(6.0);

                // WinTree Directory Tree with Locks
                cols[0].group(|ui| {
                    ui.set_min_height(480.0);
                    ui.label(egui::RichText::new(tr(lang, "tree_section")).strong());
                    ui.horizontal(|ui| {
                        if ui.small_button(tr(lang, "refresh_tree")).clicked() {
                            self.refresh_tree();
                        }
                        if ui.small_button(tr(lang, "clear_locks")).clicked() {
                            self.config.locked_paths.clear();
                            self.save_config();
                        }
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {}",
                                tr(lang, "locked_count"),
                                self.config.locked_paths.len()
                            ))
                            .small()
                            .weak(),
                        );
                    });
                    ui.separator();

                    let mut tree_config_changed = false;
                    egui::ScrollArea::vertical()
                        .id_salt("dir_tree_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if let Some(root) = &mut self.tree_root {
                                let mut children_to_render = std::mem::take(&mut root.children);
                                for child in &mut children_to_render {
                                    render_tree_node(
                                        ui,
                                        child,
                                        0,
                                        &mut self.config,
                                        &mut tree_config_changed,
                                        lang,
                                    );
                                }
                                root.children = children_to_render;
                            } else {
                                ui.add_space(20.0);
                                ui.label(
                                    egui::RichText::new(tr(lang, "tree_empty_hint"))
                                        .weak(),
                                );
                            }
                        });
                    if tree_config_changed {
                        self.save_config();
                    }
                });

                // RIGHT COLUMN: Options + Categories + Actions + Report
                cols[1].group(|ui| {
                    ui.label(egui::RichText::new(tr(lang, "options_section")).strong());
                    let mut changed = false;

                    if ui
                        .checkbox(&mut self.config.recursive, tr(lang, "recursive_opt"))
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label(egui::RichText::new(tr(lang, "ignore_dirs_hint")).small().weak());

                    ui.add_enabled_ui(self.config.recursive, |ui| {
                        if ui
                            .checkbox(
                                &mut self.config.remove_empty_dirs,
                                tr(lang, "remove_empty_opt"),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    });

                    if ui
                        .checkbox(
                            &mut self.config.use_output_subfolder,
                            tr(lang, "subfolder_opt"),
                        )
                        .changed()
                    {
                        changed = true;
                    }

                    if self.config.use_output_subfolder {
                        ui.horizontal(|ui| {
                            ui.label(tr(lang, "subfolder_name"));
                            if ui
                                .text_edit_singleline(&mut self.config.base_output_dir_name)
                                .changed()
                            {
                                changed = true;
                            }
                        });
                    }

                    if ui
                        .checkbox(&mut self.config.sort_other, tr(lang, "sort_other_opt"))
                        .changed()
                    {
                        changed = true;
                    }

                    let row_h = (ui.text_style_height(&egui::TextStyle::Button)
                        + ui.spacing().button_padding.y * 2.0)
                        .max(ui.spacing().interact_size.y);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), row_h),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.label(tr(lang, "conflicts_label"));
                            let current_label = match self.config.conflict_policy {
                                ConflictPolicy::Skip => tr(lang, "conflict_skip"),
                                _ => tr(lang, "conflict_rename"),
                            };
                            egui::ComboBox::from_id_salt("conflict_combo")
                                .selected_text(current_label)
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_value(
                                            &mut self.config.conflict_policy,
                                            ConflictPolicy::RenameWithSuffix,
                                            tr(lang, "conflict_rename"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut self.config.conflict_policy,
                                            ConflictPolicy::Skip,
                                            tr(lang, "conflict_skip"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                        },
                    );

                    if changed {
                        self.save_config();
                    }
                });

                cols[1].add_space(6.0);

                // Categories
                cols[1].group(|ui| {
                    ui.label(egui::RichText::new(tr(lang, "categories_section")).strong());
                    let mut changed = false;
                    let mut pick_target_for: Option<String> = None;
                    let mut clear_target_for: Option<String> = None;

                    egui::ScrollArea::vertical()
                        .id_salt("categories_scroll")
                        .max_height(175.0)
                        .show(ui, |ui| {
                            for cat in &mut self.config.categories {
                                let display_name = tr_category(lang, &cat.name);
                                ui.horizontal(|ui| {
                                    if cat.is_base {
                                        let mut always_on = true;
                                        ui.add_enabled(
                                            false,
                                            egui::Checkbox::new(&mut always_on, display_name),
                                        );
                                    } else if ui.checkbox(&mut cat.enabled, display_name).changed() {
                                        changed = true;
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if self.config.custom_targets.contains_key(&cat.name) {
                                                if ui.small_button("X").clicked() {
                                                    clear_target_for = Some(cat.name.clone());
                                                }
                                            }
                                            if ui.small_button(tr(lang, "folder_btn")).clicked() {
                                                pick_target_for = Some(cat.name.clone());
                                            }
                                            if let Some(custom) =
                                                self.config.custom_targets.get(&cat.name)
                                            {
                                                ui.label(
                                                    egui::RichText::new(
                                                        custom.display().to_string(),
                                                    )
                                                    .small()
                                                    .weak(),
                                                );
                                            }
                                        },
                                    );
                                });
                            }

                            ui.horizontal(|ui| {
                                ui.label(format!("  {}", tr_category(lang, CATEGORY_OTHER)));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if self.config.custom_targets.contains_key(CATEGORY_OTHER) {
                                            if ui.small_button("X").clicked() {
                                                clear_target_for = Some(CATEGORY_OTHER.to_string());
                                            }
                                        }
                                        if ui.small_button(tr(lang, "folder_btn")).clicked() {
                                            pick_target_for = Some(CATEGORY_OTHER.to_string());
                                        }
                                    },
                                );
                            });
                        });

                    if let Some(cat_name) = pick_target_for {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            self.config.custom_targets.insert(cat_name, folder);
                            changed = true;
                        }
                    }
                    if let Some(cat_name) = clear_target_for {
                        self.config.custom_targets.remove(&cat_name);
                        changed = true;
                    }
                    if changed {
                        self.save_config();
                    }
                });

                cols[1].add_space(6.0);

                // Action buttons
                cols[1].horizontal(|ui| {
                    if ui
                        .add_sized([195.0, 34.0], egui::Button::new(tr(lang, "preview_btn")))
                        .clicked()
                    {
                        self.trigger_sort(true);
                    }

                    let start_btn = egui::Button::new(
                        egui::RichText::new(tr(lang, "start_btn"))
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(33, 138, 82));

                    if ui.add_sized([175.0, 34.0], start_btn).clicked() {
                        self.trigger_sort(false);
                    }

                    if ui.button(tr(lang, "reset_btn")).clicked() {
                        let keep_theme = self.config.theme;
                        let keep_lang = self.config.language;
                        self.config = AppConfig::default();
                        self.config.theme = keep_theme;
                        self.config.language = keep_lang;
                        self.save_config();
                        self.last_report = None;
                        self.status_error = None;
                    }
                });

                if let Some(err) = &self.status_error {
                    cols[1].colored_label(egui::Color32::from_rgb(220, 70, 70), err);
                }

                // Report
                if let Some(report) = &self.last_report {
                    cols[1].add_space(6.0);
                    cols[1].group(|ui| {
                        let title = if report.dry_run {
                            tr(lang, "report_dry")
                        } else {
                            tr(lang, "report_done")
                        };
                        ui.label(egui::RichText::new(title).strong());

                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!(
                                "{} {}",
                                tr(lang, "moved_label"),
                                report.total_moved()
                            ));
                            ui.label("|");
                            ui.label(format!(
                                "{} {}",
                                tr(lang, "skipped_label"),
                                report.skipped_count
                            ));
                            ui.label("|");
                            ui.label(format!(
                                "{} {}",
                                tr(lang, "renamed_label"),
                                report.conflict_renamed_count
                            ));
                            ui.label("|");
                            ui.label(format!(
                                "{} {}",
                                tr(lang, "errors_label"),
                                report.errors.len()
                            ));
                        });

                        egui::ScrollArea::vertical()
                            .id_salt("report_scroll")
                            .max_height(145.0)
                            .show(ui, |ui| {
                                for (cat, count) in &report.moved_by_category {
                                    ui.label(format!(
                                        "• {}: {count}",
                                        tr_category(lang, cat)
                                    ));
                                }

                                if report.dry_run && !report.planned_moves.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(tr(lang, "planned_moves")).strong(),
                                    );
                                    for mv in report.planned_moves.iter().take(200) {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "[{}] {} -> {}",
                                                tr_category(lang, &mv.category),
                                                mv.from.display(),
                                                mv.to.display()
                                            ))
                                            .small(),
                                        );
                                    }
                                }

                                if !report.errors.is_empty() {
                                    for err in &report.errors {
                                        ui.colored_label(
                                            egui::Color32::from_rgb(220, 70, 70),
                                            format!("! {err}"),
                                        );
                                    }
                                }
                            });
                    });
                }
            });
        });
    }
}
