//! Browser UI: toolbar, grid thumbnails, preview, dialogs and file actions.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::ImageBrowser;
use crate::format_epoch;
use crate::media::{is_media_ext, is_video_ext};
use crate::model::{FileMetaInfo, GridSize, SortType};
use crate::paths::{is_archive_entry, is_archive_ext};
use crate::platform;
use crate::thumbnail;
use crate::ui;
use crate::ui::tokens::pal;
use eframe::egui;
use egui::{Align2, Color32, FontId, Key, Sense, Vec2};

#[derive(Default)]
struct TopToolbarActions {
    nav: Option<PathBuf>,
    go_up: bool,
    refresh: bool,
    copy_path: bool,
}

pub(crate) const PREVIEW_META_MAX_HEIGHT: f32 = 112.0;
/// Separator/spacing overhead around the sidebar preview: add_space(4+4+6),
/// separator height, and egui item spacing between the scroll area and preview.
pub(crate) const PREVIEW_CHROME_HEIGHT: f32 = 44.0;
const PREVIEW_META_LINE_GAP: f32 = 4.0;

struct PreviewMetaLine {
    text: String,
    size: f32,
    strong: bool,
    truncate: bool,
}

#[derive(Default)]
struct PreviewMeta {
    lines: Vec<PreviewMetaLine>,
    button: Option<String>,
}

fn stacked_preview_meta_height(heights: &[f32], gap: f32, max_height: f32) -> f32 {
    if heights.is_empty() {
        return 0.0;
    }
    let total = heights.iter().sum::<f32>() + gap * (heights.len() - 1) as f32;
    total.clamp(0.0, max_height.max(0.0))
}

fn breadcrumb_label(p: &Path) -> String {
    if crate::remote::is_remote_path(p) {
        crate::remote::crumb_label(p)
    } else {
        let s = crate::paths::display_path(p);
        if s.ends_with("!/") {
            let name = s.trim_end_matches("!/");
            std::path::Path::new(name)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or(name.to_string())
        } else {
            std::path::Path::new(&s)
                .file_name()
                .and_then(|f| f.to_str())
                .map(|f| f.to_string())
                .unwrap_or(s)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BreadcrumbItem {
    Part(usize),
    Hidden,
}

fn breadcrumb_items(len: usize, width: f32) -> Vec<BreadcrumbItem> {
    if len == 0 {
        return Vec::new();
    }
    if len == 1 {
        return vec![BreadcrumbItem::Part(0)];
    }
    let very_narrow = width < 760.0;
    let compact = width < 1080.0;
    if very_narrow {
        vec![BreadcrumbItem::Hidden, BreadcrumbItem::Part(len - 1)]
    } else if compact {
        if len <= 2 {
            (0..len).map(BreadcrumbItem::Part).collect()
        } else {
            vec![
                BreadcrumbItem::Hidden,
                BreadcrumbItem::Part(len - 2),
                BreadcrumbItem::Part(len - 1),
            ]
        }
    } else if len <= 3 {
        (0..len).map(BreadcrumbItem::Part).collect()
    } else {
        vec![
            BreadcrumbItem::Part(0),
            BreadcrumbItem::Hidden,
            BreadcrumbItem::Part(len - 2),
            BreadcrumbItem::Part(len - 1),
        ]
    }
}

fn centered_state<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let size = ui.available_size();
    let pad = ((size.y - 96.0) / 2.0).max(24.0);
    ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.add_space(pad);
        add(ui)
    })
    .inner
}

fn ellipsize_label(label: &str, max_chars: usize) -> String {
    let count = label.chars().count();
    if count <= max_chars {
        return label.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let keep = max_chars - 1;
    let left = keep / 2;
    let right = keep - left;
    let head: String = label.chars().take(left).collect();
    let tail: String = label
        .chars()
        .rev()
        .take(right)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{head}…{tail}")
}

impl ImageBrowser {
    pub(crate) fn icon_button(
        &self,
        ui: &mut egui::Ui,
        name: &str,
        tip: impl Into<String>,
    ) -> bool {
        let tip = tip.into();
        ui::widgets::icon_button(ui, &self.icons, name, &tip)
    }

    pub(crate) fn select_only(&mut self, p: &Path) {
        self.selected = Some(p.to_path_buf());
        self.selection_multi.clear();
        self.selection_multi.insert(p.to_path_buf());
        self.selection_anchor = Some(p.to_path_buf());
    }

    pub(crate) fn selected_paths(&self) -> Vec<PathBuf> {
        if !self.selection_multi.is_empty() {
            self.selection_multi.iter().cloned().collect()
        } else if let Some(s) = &self.selected {
            vec![s.clone()]
        } else {
            Vec::new()
        }
    }

    pub(crate) fn toggle_select(&mut self, p: &Path) {
        if self.selection_multi.contains(p) {
            self.selection_multi.remove(p);
            if self.selection_multi.is_empty() {
                self.selected = None;
            } else if self.selected.as_deref() == Some(p) {
                self.selected = self.selection_multi.iter().next().cloned();
            }
        } else {
            self.selection_multi.insert(p.to_path_buf());
            self.selected = Some(p.to_path_buf());
        }
        self.selection_anchor = Some(p.to_path_buf());
    }

    pub(crate) fn select_range(&mut self, p: &Path) {
        let files = self.filtered_files();
        if files.is_empty() {
            self.selection_multi.clear();
            self.selected = Some(p.to_path_buf());
            return;
        }
        let anchor = self
            .selection_anchor
            .clone()
            .unwrap_or_else(|| p.to_path_buf());
        let a = files.iter().position(|f| f == &anchor).unwrap_or(0);
        let b = files.iter().position(|f| f == p).unwrap_or(a);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        self.selection_multi.clear();
        for f in &files[lo..=hi.min(files.len().saturating_sub(1))] {
            self.selection_multi.insert(f.clone());
        }
        self.selected = Some(p.to_path_buf());
    }

    pub(crate) fn open_path(&mut self, p: &Path) {
        if self.view_dirs.contains(p) {
            self.navigate(p);
        } else if is_archive_ext(p) {
            if crate::remote::is_remote_path(p) {
                self.toast = Some((crate::i18n::t("暂不支持直接浏览远程压缩包"), Instant::now()));
                return;
            }
            self.enter_archive(p);
        } else if is_media_ext(p) {
            self.open_viewer(p.to_path_buf());
        }
    }

    pub(crate) fn context_menu_for(&mut self, ui: &mut egui::Ui, f: &Path) {
        let virtual_entry = is_archive_entry(f) || crate::remote::is_remote_path(f);
        if ui.button(crate::i18n::t("打开")).clicked() {
            self.open_path(f);
            ui.close();
        }
        if !virtual_entry {
            if ui.button(crate::i18n::t("用默认程序打开")).clicked() {
                if let Err(e) = platform::open_with_default(f) {
                    self.toast = Some((crate::i18n::tf("打开失败：{}", &[&e]), Instant::now()));
                }
                ui.close();
            }
            if ui.button(crate::i18n::t("在资源管理器中显示")).clicked() {
                platform::reveal_in_explorer(f);
                ui.close();
            }
            if ui.button(crate::i18n::t("复制文件")).clicked() {
                let paths = if self.selection_multi.contains(f) {
                    self.selected_paths()
                } else {
                    vec![f.to_path_buf()]
                };
                self.set_file_clipboard(paths, false);
                ui.close();
            }
            if ui.button(crate::i18n::t("剪切文件")).clicked() {
                let paths = if self.selection_multi.contains(f) {
                    self.selected_paths()
                } else {
                    vec![f.to_path_buf()]
                };
                self.set_file_clipboard(paths, true);
                ui.close();
            }
            if self.file_clipboard.is_some()
                && crate::paths::is_local_dir(&self.current_dir)
                && !self.file_op_running
            {
                let ctx = ui.ctx().clone();
                if ui.button(crate::i18n::t("粘贴")).clicked() {
                    self.start_paste(&ctx);
                    ui.close();
                }
            }
            let selected: std::collections::HashSet<PathBuf> = if self.selection_multi.is_empty() {
                self.selected.iter().cloned().collect()
            } else {
                self.selection_multi.clone()
            };
            let has_local = crate::paths::is_local_file(f)
                || !crate::batch_rename::batch_rename_candidates(&self.filtered_files(), &selected)
                    .is_empty();
            if ui
                .add_enabled(has_local, egui::Button::new(crate::i18n::t("批量重命名…")))
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.open_batch_rename_dialog(&ctx);
                ui.close();
            }
            if crate::export::is_exportable_source(f) {
                if ui.button(crate::i18n::t("另存为…")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_export_dialog_for(
                        f.to_path_buf(),
                        crate::ui::export_dialog::ExportDialogMode::SaveAs,
                        crate::decode::oriented_dimensions(f),
                    );
                    ui.close();
                    ctx.request_repaint();
                }
                if ui.button(crate::i18n::t("调整尺寸…")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_export_dialog_for(
                        f.to_path_buf(),
                        crate::ui::export_dialog::ExportDialogMode::Resize,
                        crate::decode::oriented_dimensions(f),
                    );
                    ui.close();
                    ctx.request_repaint();
                }
                if ui.button(crate::i18n::t("导出联系表…")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_contact_sheet_dialog(&ctx);
                    ui.close();
                }
            }
            if crate::paths::is_local_file(f) && !self.settings.external_editors.is_empty() {
                let editors = self.settings.external_editors.clone();
                let mut chosen: Option<usize> = None;
                ui.menu_button(crate::i18n::t("用外部编辑器打开"), |ui| {
                    for (i, editor) in editors.iter().enumerate() {
                        if ui.button(&editor.name).clicked() {
                            chosen = Some(i);
                            ui.close();
                        }
                    }
                });
                if let Some(i) = chosen {
                    if let Some(editor) = self.settings.external_editors.get(i).cloned()
                        && let Err(e) = platform::open_with_editor(f, &editor)
                    {
                        self.toast = Some((
                            crate::i18n::tf("启动外部编辑器失败：{}", &[&e]),
                            Instant::now(),
                        ));
                    }
                    ui.close();
                }
            }
        }
        ui.separator();
        if ui.button(crate::i18n::t("复制路径")).clicked() {
            self.copy_path_feedback(f);
            ui.close();
        }
        if ui.button(crate::i18n::t("复制图片")).clicked() {
            self.start_copy_image(f, ui.ctx());
            ui.close();
        }
        if !virtual_entry {
            ui.separator();
            if ui.button(crate::i18n::t("重命名")).clicked() {
                let name = f
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.rename_target = Some((f.to_path_buf(), name));
                ui.close();
            }
            if ui.button(crate::i18n::t("删除到回收站")).clicked() {
                let paths = if self.selection_multi.contains(f) {
                    self.selected_paths()
                } else {
                    vec![f.to_path_buf()]
                };
                if self.settings.confirm_delete {
                    self.confirm_delete = Some(paths);
                } else {
                    self.apply_delete(&paths);
                }
                ui.close();
            }
            if ui.button(crate::i18n::t("设为桌面背景")).clicked() {
                match platform::set_wallpaper(f) {
                    Ok(()) => self.toast = Some((crate::i18n::t("已设置桌面背景"), Instant::now())),
                    Err(e) => self.toast = Some((e, Instant::now())),
                }
                ui.close();
            }
        }
        ui.separator();
        if ui.button(crate::i18n::t("对比选中图片")).clicked() {
            let ctx = ui.ctx().clone();
            self.open_compare_from_selection(&ctx);
            ui.close();
        }
        if ui.button(crate::i18n::t("信息 / EXIF")).clicked() {
            self.select_only(f);
            self.show_info = true;
            ui.close();
        }
    }

    pub(crate) fn set_file_clipboard(&mut self, paths: Vec<PathBuf>, cut: bool) {
        let paths = crate::file_ops::filter_local_paths(&paths);
        if paths.is_empty() {
            self.toast = Some((crate::i18n::t("仅支持本地文件"), Instant::now()));
            return;
        }
        let n = paths.len();
        self.file_clipboard = Some(crate::file_ops::FileClipboard { paths, cut });
        let msg = if cut {
            crate::i18n::tf("已剪切 {} 项，导航到目标文件夹后粘贴", &[&n.to_string()])
        } else {
            crate::i18n::tf("已复制 {} 项，导航到目标文件夹后粘贴", &[&n.to_string()])
        };
        self.toast = Some((msg, Instant::now()));
    }

    pub(crate) fn start_paste(&mut self, ctx: &egui::Context) {
        if self.file_op_running {
            self.toast = Some((crate::i18n::t("正在执行文件操作，请稍候"), Instant::now()));
            return;
        }
        if !crate::paths::is_local_dir(&self.current_dir) {
            self.toast = Some((crate::i18n::t("仅支持本地文件夹"), Instant::now()));
            return;
        }
        let Some(clip) = self.file_clipboard.clone() else {
            return;
        };
        let plan = crate::file_ops::plan_paste(&clip.paths, &self.current_dir, clip.cut);
        if !plan.conflicts.is_empty() {
            self.pending_paste = Some(plan);
        } else {
            self.spawn_paste(plan, crate::file_ops::PasteConflictPolicy::Skip, ctx);
        }
    }

    pub(crate) fn spawn_paste(
        &mut self,
        plan: crate::file_ops::PastePlan,
        policy: crate::file_ops::PasteConflictPolicy,
        ctx: &egui::Context,
    ) {
        let tx = self.file_op_tx.clone();
        let ctx = ctx.clone();
        let dest = plan.dest.clone();
        let cut = plan.cut;
        self.file_op_running = true;
        let spawned = std::thread::Builder::new()
            .name("file-op".into())
            .spawn(move || {
                let outcome = crate::file_ops::execute_paste(&plan, policy);
                let _ = tx.send(crate::file_ops::FileOpDone { dest, cut, outcome });
                ctx.request_repaint();
            });
        if let Err(e) = spawned {
            self.file_op_running = false;
            self.toast = Some((
                crate::i18n::tf("文件操作失败：{}", &[&e.to_string()]),
                Instant::now(),
            ));
        }
    }

    fn start_copy_image(&mut self, f: &Path, ctx: &egui::Context) {
        let virtual_entry = is_archive_entry(f);
        let archive = self.archive.clone();
        let path = f.to_path_buf();
        let tx = self.copy_tx.clone();
        let ctx = ctx.clone();
        self.toast = Some((crate::i18n::t("正在复制图片…"), Instant::now()));
        if let Err(e) = std::thread::Builder::new()
            .name("copy-image".into())
            .spawn(move || {
                let res = if crate::remote::is_remote_path(&path) {
                    match crate::paths::file_bytes(&path) {
                        Some(bytes) => platform::copy_image_bytes(bytes.as_slice()),
                        None => Err(crate::i18n::t("无法读取远程图片")),
                    }
                } else if virtual_entry {
                    match archive.read_entry_bytes_of_path(&path) {
                        Some(bytes) => platform::copy_image_bytes(&bytes),
                        None => Err(crate::i18n::t("无法读取压缩包内文件")),
                    }
                } else {
                    platform::copy_image(&path)
                };
                let _ = tx.send(res);
                ctx.request_repaint();
            })
        {
            self.toast = Some((
                crate::i18n::tf("复制失败: {}", &[&e.to_string()]),
                Instant::now(),
            ));
        }
    }

    fn copy_path_feedback(&mut self, path: &Path) {
        match platform::copy_text(&crate::paths::display_path(path)) {
            Ok(()) => self.toast = Some((crate::i18n::t("已复制路径"), Instant::now())),
            Err(e) => self.toast = Some((crate::i18n::tf("复制失败: {}", &[&e]), Instant::now())),
        }
    }

    pub(crate) fn apply_rename(&mut self, old: &Path, new_name: &str) {
        match platform::rename_file(old, new_name) {
            Ok(new_path) => {
                self.forget_thumb(old);
                if self.view_image.as_deref() == Some(old) {
                    self.view_image = Some(new_path.clone());
                }
                self.toast = Some((crate::i18n::t("已重命名"), Instant::now()));
                self.refresh_dir();
                self.selected = Some(new_path.clone());
                self.selection_multi.clear();
                self.selection_multi.insert(new_path.clone());
                self.selection_anchor = Some(new_path);
            }
            Err(e) => {
                self.toast = Some((crate::i18n::tf("重命名失败: {}", &[&e]), Instant::now()));
            }
        }
    }

    pub(crate) fn apply_delete(&mut self, paths: &[PathBuf]) {
        // Compute canonical cache keys before the files disappear so stale rows
        // are removed reliably even if canonicalize would fail after deletion.
        let keys: Vec<(PathBuf, String)> = paths
            .iter()
            .map(|p| (p.clone(), thumbnail::path_key(p)))
            .collect();
        match platform::delete_to_trash(paths) {
            Ok(()) => {
                for (path, key) in &keys {
                    self.forget_thumb_key(path, key);
                }
                if let Some(cur) = &self.view_image
                    && paths.contains(cur)
                {
                    self.reset_gif();
                    self.reset_video();
                    self.view_image = None;
                    self.pan = Vec2::ZERO;
                    self.zoom = 1.0;
                    self.rotation = 0;
                    self.flip_h = false;
                    self.flip_v = false;
                }
                self.selection_multi.clear();
                self.selection_anchor = None;
                self.selected = None;
                self.toast = Some((
                    crate::i18n::tf("已删除 {} 项到回收站", &[&paths.len().to_string()]),
                    Instant::now(),
                ));
                self.refresh_dir();
            }
            Err(e) => {
                self.toast = Some((crate::i18n::tf("删除失败: {}", &[&e]), Instant::now()));
            }
        }
    }

    pub(crate) fn show_dialogs(&mut self, ctx: &egui::Context) {
        self.draw_batch_rename_dialog(ctx);
        self.draw_export_dialog(ctx);
        self.draw_contact_sheet_dialog(ctx);
        if let Some((path, mut name)) = self.rename_target.clone() {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new(crate::i18n::t("重命名"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut name).desired_width(260.0));
                    resp.request_focus();
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        apply = true;
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::t("确定")).clicked() {
                            apply = true;
                        }
                        if ui.button(crate::i18n::t("取消")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if apply {
                self.apply_rename(&path, &name);
                self.rename_target = None;
            } else if cancel {
                self.rename_target = None;
            } else {
                self.rename_target = Some((path, name));
            }
        }
        if let Some(paths) = self.confirm_delete.clone() {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new(crate::i18n::t("删除确认"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(crate::i18n::tf(
                        "将 {} 个项目移到回收站？",
                        &[&paths.len().to_string()],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::t("删除")).clicked() {
                            apply = true;
                        }
                        if ui.button(crate::i18n::t("取消")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if apply {
                self.apply_delete(&paths);
                self.confirm_delete = None;
            } else if cancel {
                self.confirm_delete = None;
            }
        }
        if let Some(mut name) = self.new_folder_name.clone() {
            let mut submit = false;
            let mut cancel = false;
            let error = self.new_folder_error.clone();
            egui::Window::new(crate::i18n::t("新建文件夹"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut name)
                            .hint_text(crate::i18n::t("文件夹名称"))
                            .desired_width(260.0),
                    );
                    resp.request_focus();
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        submit = true;
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                    if let Some(err) = &error {
                        ui.label(egui::RichText::new(err).color(crate::ui::tokens::pal().danger));
                    }
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::t("创建")).clicked() {
                            submit = true;
                        }
                        if ui.button(crate::i18n::t("取消")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if submit {
                match crate::file_ops::create_folder(&self.current_dir, &name) {
                    Ok(_) => {
                        self.new_folder_name = None;
                        self.new_folder_error = None;
                        self.refresh_dir();
                        self.toast = Some((crate::i18n::t("已新建文件夹"), Instant::now()));
                    }
                    Err(e) => {
                        self.new_folder_error = Some(e);
                        self.new_folder_name = Some(name);
                    }
                }
            } else if cancel {
                self.new_folder_name = None;
                self.new_folder_error = None;
            } else {
                self.new_folder_name = Some(name);
            }
        }
        if let Some(plan) = self.pending_paste.clone() {
            let conflict_count = plan.conflicts.len();
            let mut action: Option<u8> = None;
            egui::Window::new(crate::i18n::t("粘贴确认"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(crate::i18n::tf(
                        "{} 个同名项目已存在",
                        &[&conflict_count.to_string()],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::t("跳过冲突")).clicked() {
                            action = Some(1);
                        }
                        if ui.button(crate::i18n::t("覆盖")).clicked() {
                            action = Some(2);
                        }
                        if ui.button(crate::i18n::t("取消")).clicked() {
                            action = Some(3);
                        }
                    });
                });
            match action {
                Some(1) => {
                    self.pending_paste = None;
                    self.spawn_paste(plan, crate::file_ops::PasteConflictPolicy::Skip, ctx);
                }
                Some(2) => {
                    self.pending_paste = None;
                    self.spawn_paste(plan, crate::file_ops::PasteConflictPolicy::Overwrite, ctx);
                }
                Some(3) => {
                    self.pending_paste = None;
                }
                _ => {}
            }
        }
        if self.show_help && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_help = false;
        }
        if self.show_about && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_about = false;
        }
        if self.show_help {
            let mut open = true;
            egui::Window::new(crate::i18n::t("快捷键"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .open(&mut open)
                .show(ctx, |ui| {
                    for line in [
                        crate::i18n::t("← / →  上一张 / 下一张"),
                        crate::i18n::t("↑ / ↓  网格移动选择"),
                        crate::i18n::t("Enter  打开选中项"),
                        crate::i18n::t("Esc    退出查看 / 全屏"),
                        crate::i18n::t("F 或 F11  全屏"),
                        crate::i18n::t("+ / -  缩放   0 适应   1 原始像素"),
                        crate::i18n::t("滚轮  光标锚点缩放   拖拽  平移"),
                        crate::i18n::t("设置中可切换滚轮为翻页"),
                        crate::i18n::t("Home / End  第一张 / 最后一张"),
                        crate::i18n::t("PgUp / PgDn  上一张 / 下一张"),
                        crate::i18n::t("Alt+← / Alt+→  上一个 / 下一个文件夹"),
                        crate::i18n::t("A 原始像素   B 适应窗口   L 逆时针旋转"),
                        crate::i18n::t("E 用外部编辑器打开"),
                        crate::i18n::t("适应窗口时按住左键 放大镜"),
                        crate::i18n::t("Ctrl/Cmd+拖拽 选区放大"),
                        crate::i18n::t("S 另存为   X 裁剪"),
                        crate::i18n::t("R 旋转   H 水平翻转   V 垂直翻转"),
                        crate::i18n::t("空格  幻灯片   I 信息"),
                        crate::i18n::t("P 对比选中图片   F2 重命名（多选为批量重命名）"),
                        crate::i18n::t("Ctrl+A 全选   Delete 删除   F2 重命名"),
                        crate::i18n::t("Backspace 上级目录   F5 刷新"),
                        crate::i18n::t("? 快捷键帮助"),
                    ] {
                        ui.label(line);
                    }
                });
            self.show_help = open;
        }
        if self.show_about {
            let mut open = true;
            let mut close_clicked = false;
            let logo_id = self.logo_tex.id();
            egui::Window::new(crate::i18n::t("关于微图 PikoViewer"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    ui.vertical_centered(|ui| {
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(
                            logo_id,
                            Vec2::splat(64.0),
                        )));
                        ui.add_space(2.0);
                        ui.heading(crate::i18n::t("微图 PikoViewer"));
                        let version = crate::version_display();
                        ui.label(crate::i18n::tf("版本 {}", &[&version]));
                    });
                    ui.add_space(4.0);
                    ui.label(crate::i18n::t("基于 Rust + egui/eframe 的极简跨平台图片浏览器。"));
                    ui.separator();
                    ui.label(crate::i18n::t("浏览：树形目录、异步扫描、自然排序、递归搜索、缩略图缓存。"));
                    ui.label(crate::i18n::t("查看：缩放/平移、旋转/翻转、幻灯片、大图分块加载、顶部胶片条。"));
                    ui.label(
                        crate::i18n::t("格式：JPG / PNG / APNG / GIF / BMP / WebP / TIFF / ICO / SVG、zip / 7z / tar / tar.gz / tar.bz2 / tar.xz、FFmpeg 视频与音频。"),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(crate::i18n::t("快捷键与使用说明可在“帮助”中查看。"))
                            .size(crate::ui::tokens::font_px(12.0))
                            .color(pal().text_2),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(
                            crate::i18n::t("Apache-2.0 许可 · 三方组件许可见 THIRD_PARTY_NOTICES.md / THIRD_PARTY_LICENSES.txt"),
                        )
                        .size(crate::ui::tokens::font_px(11.0))
                        .color(pal().text_muted),
                    );
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::t("关闭")).clicked() {
                        close_clicked = true;
                    }
                });
            if close_clicked {
                open = false;
            }
            self.show_about = open;
        }
    }

    pub(crate) fn top_global(&mut self, ui: &mut egui::Ui) {
        let mut actions = TopToolbarActions::default();
        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::default()
                    .fill(pal().surface)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                let total_width = ui.available_width();
                ui.horizontal(|ui| {
                    self.toolbar_navigation(ui, &mut actions, total_width);
                    self.toolbar_controls(ui, total_width);
                });
            });
        if let Some(p) = actions.nav {
            self.navigate(&p);
        }
        if actions.go_up {
            self.go_up();
        }
        if actions.refresh {
            self.refresh_all();
        }
        if actions.copy_path {
            let path = self.current_dir.clone();
            self.copy_path_feedback(&path);
        }
    }

    fn toolbar_navigation(
        &mut self,
        ui: &mut egui::Ui,
        actions: &mut TopToolbarActions,
        total_width: f32,
    ) {
        if self.icon_button(ui, "ic_folder_upward", crate::i18n::t("上一级 (Backspace)")) {
            actions.go_up = true;
        }
        if self.icon_button(ui, "ic_refresh", crate::i18n::t("刷新 (F5)")) {
            actions.refresh = true;
        }
        ui.separator();
        let parts = self.path_components();
        let items = breadcrumb_items(parts.len(), total_width);
        let visible: Vec<usize> = items
            .iter()
            .filter_map(|item| match item {
                BreadcrumbItem::Part(i) => Some(*i),
                BreadcrumbItem::Hidden => None,
            })
            .collect();
        let max_chars = if total_width < 760.0 {
            12
        } else if total_width < 1080.0 {
            18
        } else {
            24
        };
        for (pos, item) in items.into_iter().enumerate() {
            if pos > 0 {
                ui.label(
                    egui::RichText::new("/")
                        .color(pal().text_muted)
                        .size(crate::ui::tokens::font_px(13.0)),
                );
            }
            match item {
                BreadcrumbItem::Part(i) => {
                    let p = &parts[i];
                    let is_sel = self.current_dir == *p;
                    let label = ellipsize_label(&breadcrumb_label(p), max_chars);
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(label)
                                    .size(crate::ui::tokens::font_px(13.0))
                                    .color(if is_sel {
                                        pal().accent_text
                                    } else {
                                        pal().text_2
                                    }),
                            )
                            .frame(false),
                        )
                        .on_hover_text(crate::paths::display_path(p))
                        .clicked()
                    {
                        actions.nav = Some(p.clone());
                    }
                }
                BreadcrumbItem::Hidden => {
                    let hidden: Vec<usize> =
                        (0..parts.len()).filter(|i| !visible.contains(i)).collect();
                    let resp = ui.menu_button("…", |ui| {
                        for &i in &hidden {
                            let p = &parts[i];
                            let label = ellipsize_label(&breadcrumb_label(p), 28);
                            if ui
                                .button(label)
                                .on_hover_text(crate::paths::display_path(p))
                                .clicked()
                            {
                                actions.nav = Some(p.clone());
                                ui.close();
                            }
                        }
                    });
                    resp.response
                        .on_hover_text(crate::paths::display_path(&self.current_dir));
                }
            }
        }
        if self.icon_button(ui, "ic_copy", crate::i18n::t("复制路径")) {
            actions.copy_path = true;
        }
    }

    fn toolbar_controls(&mut self, ui: &mut egui::Ui, total_width: f32) {
        let compact = total_width < 1080.0;
        let search_width = if total_width < 760.0 {
            95.0
        } else if compact {
            125.0
        } else {
            170.0
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if self.icon_button(ui, "ic_settings", crate::i18n::t("设置")) {
                self.show_settings = true;
            }
            if self.icon_button(ui, "ic_help", crate::i18n::t("帮助 / 快捷键 (?)")) {
                self.show_help = true;
            }
            if self.icon_button(ui, "ic_about", crate::i18n::t("关于微图 PikoViewer")) {
                self.show_about = true;
            }
            ui.separator();
            self.grid_size_menu(ui);
            self.sort_menu(ui);
            if compact {
                self.toolbar_overflow_menu(ui, true);
            } else {
                self.toolbar_view_options(ui);
                self.toolbar_overflow_menu(ui, false);
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text(crate::i18n::t("搜索文件名"))
                    .desired_width(search_width),
            );
            if let Some(t) = self.icons.texture("ic_search") {
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(t.tex.id(), Vec2::splat(15.0)))
                        .tint(pal().text_muted),
                );
            }
        });
    }

    fn toolbar_view_options(&mut self, ui: &mut egui::Ui) {
        if ui
            .checkbox(
                &mut self.settings.recursive_search,
                crate::i18n::t("子目录"),
            )
            .changed()
        {
            self.settings_dirty = true;
            ui.ctx().request_repaint();
        }
        if ui
            .checkbox(&mut self.settings.preview_bar, crate::i18n::t("预览"))
            .changed()
        {
            self.settings_dirty = true;
        }
    }

    fn toolbar_overflow_menu(&mut self, ui: &mut egui::Ui, compact: bool) {
        let resp = ui.menu_button("…", |ui| {
            if compact {
                self.toolbar_view_options(ui);
                ui.separator();
            }
            let is_local = crate::paths::is_local_dir(&self.current_dir);
            let is_fav = crate::config::is_favorite(&self.settings.favorites, &self.current_dir);
            let label = if is_fav {
                crate::i18n::t("取消收藏当前文件夹")
            } else {
                crate::i18n::t("收藏当前文件夹")
            };
            if ui.add_enabled(is_local, egui::Button::new(label)).clicked() {
                let added =
                    crate::config::toggle_favorite(&mut self.settings.favorites, &self.current_dir);
                self.settings_dirty = true;
                self.toast = Some((
                    if added {
                        crate::i18n::t("已收藏当前文件夹")
                    } else {
                        crate::i18n::t("已取消收藏当前文件夹")
                    },
                    Instant::now(),
                ));
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(is_local, egui::Button::new(crate::i18n::t("新建文件夹…")))
                .clicked()
            {
                self.new_folder_name = Some(String::new());
                self.new_folder_error = None;
                ui.close();
            }
            let can_paste = is_local && self.file_clipboard.is_some() && !self.file_op_running;
            if ui
                .add_enabled(can_paste, egui::Button::new(crate::i18n::t("粘贴")))
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.start_paste(&ctx);
                ui.close();
            }
            let selected: std::collections::HashSet<PathBuf> = if self.selection_multi.is_empty() {
                self.selected.iter().cloned().collect()
            } else {
                self.selection_multi.clone()
            };
            let has_local =
                !crate::batch_rename::batch_rename_candidates(&self.filtered_files(), &selected)
                    .is_empty();
            if ui
                .add_enabled(has_local, egui::Button::new(crate::i18n::t("批量重命名…")))
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.open_batch_rename_dialog(&ctx);
                ui.close();
            }
            if ui.button(crate::i18n::t("对比选中图片")).clicked() {
                let ctx = ui.ctx().clone();
                self.open_compare_from_selection(&ctx);
                ui.close();
            }
            if ui.button(crate::i18n::t("导出联系表…")).clicked() {
                let ctx = ui.ctx().clone();
                self.open_contact_sheet_dialog(&ctx);
                ui.close();
            }
        });
        resp.response.on_hover_text(crate::i18n::t("更多选项"));
    }

    fn grid_size_menu(&mut self, ui: &mut egui::Ui) {
        let mut size_atoms = egui::Atoms::new(crate::i18n::t("尺寸"));
        if let Some(t) = self.icons.texture("ic_grid") {
            size_atoms.push_left(
                egui::Image::new(egui::load::SizedTexture::new(t.tex.id(), Vec2::splat(15.0)))
                    .tint(pal().text_2),
            );
        }
        ui.menu_button(size_atoms, |ui| {
            for (label, gs) in [
                (crate::i18n::t("小"), GridSize::Small),
                (crate::i18n::t("中"), GridSize::Middle),
                (crate::i18n::t("大"), GridSize::Large),
            ] {
                if ui.selectable_label(self.grid_size == gs, label).clicked() {
                    self.grid_size = gs;
                    self.settings.grid_size = gs;
                    self.settings_dirty = true;
                    ui.close();
                }
            }
        });
    }

    fn sort_menu(&mut self, ui: &mut egui::Ui) {
        let mut sort_atoms = egui::Atoms::new(crate::i18n::t("排序"));
        if let Some(t) = self.icons.texture("ic_sort") {
            sort_atoms.push_left(
                egui::Image::new(egui::load::SizedTexture::new(t.tex.id(), Vec2::splat(15.0)))
                    .tint(pal().text_2),
            );
        }
        ui.menu_button(sort_atoms, |ui| {
            for (label, t) in [
                (crate::i18n::t("名称"), SortType::FileName),
                (crate::i18n::t("大小"), SortType::FileLength),
                (crate::i18n::t("类型"), SortType::FileType),
                (crate::i18n::t("创建时间"), SortType::CreateTime),
                (crate::i18n::t("修改时间"), SortType::LastModified),
            ] {
                if ui.selectable_label(self.sort_type == t, label).clicked() {
                    self.sort_type = t;
                    self.settings.sort_type = t;
                    self.settings_dirty = true;
                    self.sort_files();
                    ui.close();
                }
            }
            ui.separator();
            if ui
                .checkbox(&mut self.settings.sort_desc, crate::i18n::t("降序"))
                .changed()
            {
                self.settings_dirty = true;
                self.sort_files();
            }
        });
    }

    pub(crate) fn path_components(&self) -> Vec<PathBuf> {
        crate::paths::path_components(&self.current_dir)
    }

    pub(crate) fn paint_badge(&self, ui: &egui::Ui, bottom_right: egui::Pos2, text: &str) {
        if text.is_empty() {
            return;
        }
        let w = text.chars().count() as f32 * 6.0 + 8.0;
        let h = 15.0;
        let rect = egui::Rect::from_min_max(
            bottom_right - Vec2::new(w + 3.0, h + 3.0),
            bottom_right - Vec2::new(3.0, 3.0),
        );
        ui.painter()
            .rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(crate::ui::tokens::font_px(9.0)),
            Color32::WHITE,
        );
    }

    pub(crate) fn paint_play_icon(&self, ui: &egui::Ui, center: egui::Pos2, r: f32) {
        ui.painter()
            .circle_filled(center, r, Color32::from_rgba_unmultiplied(0, 0, 0, 130));
        let tri = [
            center + egui::vec2(-r * 0.35, -r * 0.55),
            center + egui::vec2(-r * 0.35, r * 0.55),
            center + egui::vec2(r * 0.65, 0.0),
        ];
        ui.painter().add(egui::Shape::convex_polygon(
            tri.to_vec(),
            Color32::WHITE,
            egui::Stroke::NONE,
        ));
    }

    pub(crate) fn grid_cell(&mut self, ui: &mut egui::Ui, f: &PathBuf, tw: f32, img_h: f32) {
        let selected = self.selection_multi.contains(f) || self.selected.as_ref() == Some(f);
        let is_dir = self.view_dirs.contains(f);
        let tex = if is_dir {
            None
        } else {
            self.thumbs.get(f).map(|(t, _, _)| t.clone())
        };
        let cell_w = tw + 20.0;
        let cell_h = img_h + 44.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(cell_w, cell_h), Sense::click());
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 10.0, pal().selection_bg);
            painter.rect_stroke(
                rect,
                10.0,
                egui::Stroke::new(2.0, pal().accent),
                egui::StrokeKind::Inside,
            );
        } else if resp.hovered() {
            painter.rect_filled(rect, 10.0, pal().hover);
        }
        let img_rect =
            egui::Rect::from_min_size(rect.min + egui::vec2(10.0, 8.0), Vec2::new(tw, img_h));
        painter.rect_filled(img_rect, 8.0, pal().surface_2);
        let ext = f
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_uppercase();
        let short_ext: String = ext.chars().take(4).collect();
        if is_dir {
            if let Some(icon) = self.icons.texture("ic_folder") {
                let tex_id = icon.tex.id();
                let ts = icon.size;
                if ts.y > 0.0 {
                    let scale = 40.0 / ts.y;
                    let disp = ts * scale;
                    let r = egui::Rect::from_center_size(img_rect.center(), disp);
                    painter.image(
                        tex_id,
                        r,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        pal().text_muted,
                    );
                }
            }
        } else if is_archive_ext(f) {
            let box_rect = egui::Rect::from_center_size(img_rect.center(), Vec2::new(48.0, 42.0));
            painter.rect_filled(box_rect, 8.0, pal().border);
            painter.text(
                box_rect.center(),
                Align2::CENTER_CENTER,
                if short_ext.is_empty() {
                    "ZIP"
                } else {
                    &short_ext
                },
                FontId::proportional(crate::ui::tokens::font_px(13.0)),
                pal().text_2,
            );
        } else if !is_media_ext(f) {
            let box_rect = egui::Rect::from_center_size(img_rect.center(), Vec2::new(48.0, 42.0));
            painter.rect_filled(box_rect, 8.0, pal().border);
            painter.text(
                box_rect.center(),
                Align2::CENTER_CENTER,
                crate::i18n::t("不支持"),
                FontId::proportional(crate::ui::tokens::font_px(11.0)),
                pal().text_2,
            );
        } else if let Some(t) = &tex {
            let ts = t.resolution_vec2();
            if ts.x > 0.0 && ts.y > 0.0 {
                let scale = (img_rect.width() / ts.x)
                    .min(img_rect.height() / ts.y)
                    .min(1.0);
                let disp = ts * scale;
                let r = egui::Rect::from_center_size(img_rect.center(), disp);
                painter.image(
                    t.id(),
                    r,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        } else if self.thumb_failed.contains_key(f) {
            painter.text(
                img_rect.center(),
                Align2::CENTER_CENTER,
                crate::i18n::t("无法预览"),
                FontId::proportional(crate::ui::tokens::font_px(11.0)),
                pal().danger,
            );
        } else {
            painter.text(
                img_rect.center(),
                Align2::CENTER_CENTER,
                "…",
                FontId::proportional(crate::ui::tokens::font_px(18.0)),
                pal().text_muted,
            );
        }
        if !is_dir && !is_archive_ext(f) && !short_ext.is_empty() {
            self.paint_badge(
                ui,
                img_rect.right_bottom() - egui::vec2(0.0, 2.0),
                &short_ext,
            );
        }
        if is_video_ext(f) {
            self.paint_play_icon(ui, img_rect.center(), 16.0);
        }
        let fname = f
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let short = if fname.chars().count() > 18 {
            format!("{}…", fname.chars().take(17).collect::<String>())
        } else {
            fname
        };
        painter.text(
            egui::pos2(rect.center().x, rect.bottom() - 8.0),
            Align2::CENTER_BOTTOM,
            short,
            FontId::proportional(crate::ui::tokens::font_px(12.0)),
            if selected {
                pal().accent_text
            } else {
                pal().text
            },
        );

        if resp.double_clicked() {
            self.select_only(f);
            self.open_path(f);
        } else if resp.clicked() {
            let (shift, ctrl) =
                ui.input(|i| (i.modifiers.shift, i.modifiers.ctrl || i.modifiers.command));
            if shift {
                self.select_range(f);
            } else if ctrl {
                self.toggle_select(f);
            } else {
                self.select_only(f);
            }
        }
        if resp.secondary_clicked() && !self.selection_multi.contains(f) {
            self.select_only(f);
        }
        resp.context_menu(|ui| {
            self.context_menu_for(ui, f);
        });
    }

    pub(crate) fn thumbnail_grid(&mut self, ui: &mut egui::Ui) {
        if self.scanning {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label(
                    egui::RichText::new(crate::i18n::t("正在读取…"))
                        .size(crate::ui::tokens::font_px(13.0))
                        .color(pal().text_2),
                );
            });
            return;
        }
        let files = self.filtered_files();
        if files.is_empty() {
            if let Some(err) = self.scan_error.clone() {
                let mut retry = false;
                centered_state(ui, |ui| {
                    ui.label(
                        egui::RichText::new(err)
                            .size(crate::ui::tokens::font_px(15.0))
                            .color(pal().danger),
                    );
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::t("重试")).clicked() {
                        retry = true;
                    }
                });
                if retry {
                    self.refresh_dir();
                }
                return;
            }
            let filter_empty = self.filter.trim().is_empty();
            let hidden_unsupported = self.hidden_unsupported;
            let can_go_up = self.current_dir.parent().is_some()
                || crate::paths::is_archive_entry(&self.current_dir)
                || crate::remote::is_remote_path(&self.current_dir);
            let mut clear_filter = false;
            let mut enable_unsupported = false;
            let mut refresh = false;
            let mut go_up = false;
            centered_state(ui, |ui| {
                let msg = if filter_empty {
                    crate::i18n::t("这个文件夹里没有图片")
                } else {
                    crate::i18n::t("没有匹配的文件")
                };
                ui.label(
                    egui::RichText::new(msg)
                        .size(crate::ui::tokens::font_px(15.0))
                        .color(pal().text_2),
                );
                if !filter_empty && hidden_unsupported > 0 {
                    ui.label(
                        egui::RichText::new(crate::i18n::tf(
                            "另有 {} 个文件未显示（点击显示）",
                            &[&hidden_unsupported.to_string()],
                        ))
                        .size(crate::ui::tokens::font_px(12.0))
                        .color(pal().text_muted),
                    );
                }
                ui.add_space(10.0);
                if filter_empty {
                    if hidden_unsupported > 0
                        && ui
                            .button(crate::i18n::tf(
                                "显示不支持的文件（{}）",
                                &[&hidden_unsupported.to_string()],
                            ))
                            .clicked()
                    {
                        enable_unsupported = true;
                    }
                } else if ui.button(crate::i18n::t("清除搜索")).clicked() {
                    clear_filter = true;
                }
                if can_go_up && ui.button(crate::i18n::t("返回上一级")).clicked() {
                    go_up = true;
                }
                if ui.button(crate::i18n::t("刷新")).clicked() {
                    refresh = true;
                }
            });
            if clear_filter {
                self.filter.clear();
                ui.ctx().request_repaint();
            }
            if enable_unsupported {
                self.settings.show_unsupported = true;
                self.settings_dirty = true;
                self.refresh_dir();
            }
            if refresh {
                self.refresh_dir();
            }
            if go_up {
                self.go_up();
            }
            return;
        }
        let tw = self.grid_size.width();
        let img_h = tw * 0.75;
        let cell_w = tw + 20.0;
        let cols = ((ui.available_width() / cell_w) as usize).max(1);
        let row_h = img_h + 48.0;
        let total_rows = files.len().div_ceil(cols);
        egui::Frame::default()
            .inner_margin(egui::Margin::symmetric(14, 14))
            .show(ui, |ui| {
                egui::ScrollArea::both()
                    .id_salt("thumbs_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, total_rows, |ui, range| {
                        let start = range.start * cols;
                        let end = (range.end * cols).min(files.len());
                        if start < end {
                            let vis: Vec<PathBuf> = files[start..end]
                                .iter()
                                .filter(|f| !self.view_dirs.contains(*f))
                                .cloned()
                                .collect();
                            self.request_thumbs(&vis, ui.ctx());
                        }
                        for row in range {
                            let row_start = row * cols;
                            ui.horizontal(|ui| {
                                for c in 0..cols {
                                    let i = row_start + c;
                                    if i >= files.len() {
                                        break;
                                    }
                                    self.grid_cell(ui, &files[i], tw, img_h);
                                }
                            });
                        }
                    });
            });
    }

    fn preview_meta_content(
        &self,
        sel: Option<&Path>,
        meta_info: Option<&FileMetaInfo>,
    ) -> PreviewMeta {
        let mut meta = PreviewMeta::default();
        if let Some(sel) = sel {
            let fname = sel
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            meta.lines.push(PreviewMetaLine {
                text: fname,
                size: 14.0,
                strong: true,
                truncate: true,
            });
            let mut parts: Vec<String> = Vec::new();
            let dims = if is_video_ext(sel) {
                self.video
                    .as_ref()
                    .filter(|v| v.path == *sel && v.width > 0)
                    .map(|v| format!("{} × {}", v.width, v.height))
            } else {
                meta_info
                    .and_then(|m| m.dims)
                    .map(|(w, h)| format!("{} × {}", w, h))
            };
            if let Some(d) = dims {
                parts.push(d);
            }
            if let Some(sz) = meta_info.and_then(|m| m.size) {
                parts.push(format!("{:.1} KB", sz as f64 / 1024.0));
            }
            if let Some(secs) = meta_info.and_then(|m| m.modified_secs) {
                parts.push(format_epoch(secs));
            }
            let ext = sel
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_uppercase();
            if !ext.is_empty() {
                parts.push(ext);
            }
            if !parts.is_empty() {
                meta.lines.push(PreviewMetaLine {
                    text: parts.join("  ·  "),
                    size: 12.0,
                    strong: false,
                    truncate: false,
                });
            }
            if let Some(exif) = meta_info.and_then(|m| m.exif.as_deref()) {
                meta.lines.push(PreviewMetaLine {
                    text: exif.to_string(),
                    size: 11.5,
                    strong: false,
                    truncate: false,
                });
            }
            if let Some(hint) = meta_info.and_then(|m| m.hint.as_deref()) {
                meta.lines.push(PreviewMetaLine {
                    text: hint.to_string(),
                    size: 11.5,
                    strong: false,
                    truncate: false,
                });
            }
        } else if self.hidden_unsupported > 0 {
            meta.button = Some(crate::i18n::tf(
                "显示不支持的文件（{}）",
                &[&self.hidden_unsupported.to_string()],
            ));
        } else {
            meta.lines.push(PreviewMetaLine {
                text: crate::i18n::t("单击缩略图查看预览与信息，双击进入查看器。"),
                size: 12.0,
                strong: false,
                truncate: false,
            });
        }
        meta
    }

    pub(crate) fn preview_meta_height(&mut self, ui: &egui::Ui, width: f32) -> f32 {
        let sel = self.selected.clone();
        let meta_info = sel.as_ref().map(|s| self.file_meta(s, ui.ctx()));
        let meta = self.preview_meta_content(sel.as_deref(), meta_info.as_ref());
        if let Some(button) = &meta.button {
            let galley = ui.painter().layout(
                button.clone(),
                FontId::proportional(crate::ui::tokens::font_px(13.0)),
                pal().text,
                f32::INFINITY,
            );
            let height = galley.size().y + ui.spacing().button_padding.y * 2.0;
            return height
                .max(ui.spacing().interact_size.y)
                .min(PREVIEW_META_MAX_HEIGHT);
        }
        let heights: Vec<f32> = meta
            .lines
            .iter()
            .map(|line| {
                let wrap_width = if line.truncate {
                    f32::INFINITY
                } else {
                    width.max(1.0)
                };
                let color = if line.strong {
                    pal().text
                } else {
                    pal().text_2
                };
                ui.painter()
                    .layout(
                        line.text.clone(),
                        FontId::proportional(crate::ui::tokens::font_px(line.size)),
                        color,
                        wrap_width,
                    )
                    .size()
                    .y
            })
            .collect();
        stacked_preview_meta_height(&heights, PREVIEW_META_LINE_GAP, PREVIEW_META_MAX_HEIGHT)
    }

    pub(crate) fn preview_under_tree(&mut self, ui: &mut egui::Ui, img_h: f32, meta_h: f32) {
        let sel = self.selected.clone();
        let meta_info = sel.as_ref().map(|s| self.file_meta(s, ui.ctx()));
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, img_h), Sense::click());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 8.0, pal().surface_2);
        if let Some(sel) = &sel {
            let is_dir = self.view_dirs.contains(sel);
            let is_archive = is_archive_ext(sel);
            if is_dir || is_archive {
                let icon_name = if is_dir { "ic_folder" } else { "ic_file_image" };
                if let Some(icon) = self.icons.texture(icon_name) {
                    let ts = icon.size;
                    if ts.y > 0.0 {
                        let scale = 46.0 / ts.y;
                        let r = egui::Rect::from_center_size(rect.center(), ts * scale);
                        painter.image(
                            icon.tex.id(),
                            r,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            if is_dir {
                                pal().accent
                            } else {
                                pal().text_muted
                            },
                        );
                    }
                }
            } else {
                let tex_opt = if is_video_ext(sel) {
                    self.thumbs.get(sel).map(|(t, _, _)| t.clone())
                } else {
                    self.previews
                        .get(sel)
                        .cloned()
                        .or_else(|| self.thumbs.get(sel).map(|(t, _, _)| t.clone()))
                };
                if let Some(t) = tex_opt {
                    let inner = rect.shrink(6.0);
                    let ts = t.resolution_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let scale = (inner.width() / ts.x).min(inner.height() / ts.y).min(1.0);
                        let r = egui::Rect::from_center_size(inner.center(), ts * scale);
                        painter.image(
                            t.id(),
                            r,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else if !is_media_ext(sel) {
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        crate::i18n::t("不支持预览此文件"),
                        FontId::proportional(crate::ui::tokens::font_px(12.0)),
                        pal().text_muted,
                    );
                } else {
                    let stamp = self.thumb_stamp_cached(sel, Instant::now());
                    let failed = match self.preview_failed.get(sel).copied() {
                        Some(old) if old == stamp => true,
                        Some(_) => {
                            self.preview_failed.remove(sel);
                            false
                        }
                        None => false,
                    };
                    let video_thumb_failed =
                        is_video_ext(sel) && self.thumb_failed.contains_key(sel);
                    if !is_video_ext(sel) && !failed && !self.preview_pending.contains_key(sel) {
                        let id = self.next_id();
                        self.preview_pending.insert(sel.clone(), id);
                        let _ = self.prev_tx.send((sel.clone(), id));
                        ui.ctx().request_repaint();
                    }
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        if failed || video_thumb_failed {
                            crate::i18n::t("无法预览")
                        } else {
                            crate::i18n::t("正在加载…")
                        },
                        FontId::proportional(crate::ui::tokens::font_px(12.0)),
                        pal().text_muted,
                    );
                }
                if is_video_ext(sel) {
                    self.paint_play_icon(ui, rect.center(), 18.0);
                }
            }
            if resp.clicked() {
                self.open_path(sel);
            }
        } else {
            if let Some(icon) = self.icons.texture("ic_image") {
                let size = 32.0;
                let icon_rect = egui::Rect::from_center_size(
                    rect.center() - Vec2::new(0.0, 16.0),
                    Vec2::splat(size),
                );
                painter.image(
                    icon.tex.id(),
                    icon_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    pal().border_strong,
                );
            }
            painter.text(
                rect.center() + Vec2::new(0.0, 18.0),
                Align2::CENTER_CENTER,
                crate::i18n::t("选择一张图片查看预览"),
                FontId::proportional(crate::ui::tokens::font_px(12.0)),
                pal().text_muted,
            );
        }
        let meta_content = self.preview_meta_content(sel.as_deref(), meta_info.as_ref());
        let mut enable_unsupported = false;
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("preview_meta_scroll")
            .max_height(meta_h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = PREVIEW_META_LINE_GAP;
                if let Some(button) = &meta_content.button {
                    if ui.button(button.clone()).clicked() {
                        enable_unsupported = true;
                    }
                } else {
                    for line in &meta_content.lines {
                        let mut text = egui::RichText::new(line.text.clone())
                            .size(crate::ui::tokens::font_px(line.size))
                            .color(if line.strong {
                                pal().text
                            } else {
                                pal().text_2
                            });
                        if line.strong {
                            text = text.strong();
                        }
                        if line.truncate {
                            ui.add(egui::Label::new(text).truncate());
                        } else {
                            ui.label(text);
                        }
                    }
                }
            });
        if enable_unsupported {
            self.settings.show_unsupported = true;
            self.settings_dirty = true;
            self.refresh_dir();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumb_labels_handle_archive_paths() {
        let archive = Path::new("/pics/a.zip");
        let root = crate::paths::archive_root_dir(archive);
        assert_eq!(breadcrumb_label(&root), "a.zip");
        let entry = crate::paths::archive_entry_path(archive, "sub", "b.png");
        assert_eq!(breadcrumb_label(&entry), "b.png");
        assert_eq!(breadcrumb_label(Path::new("/pics/a.jpg")), "a.jpg");
    }

    #[test]
    fn breadcrumb_compacts_long_paths_for_window_width() {
        assert_eq!(
            breadcrumb_items(2, 1280.0),
            vec![BreadcrumbItem::Part(0), BreadcrumbItem::Part(1)]
        );
        assert_eq!(
            breadcrumb_items(5, 1280.0),
            vec![
                BreadcrumbItem::Part(0),
                BreadcrumbItem::Hidden,
                BreadcrumbItem::Part(3),
                BreadcrumbItem::Part(4),
            ]
        );
        assert_eq!(
            breadcrumb_items(5, 900.0),
            vec![
                BreadcrumbItem::Hidden,
                BreadcrumbItem::Part(3),
                BreadcrumbItem::Part(4),
            ]
        );
        assert_eq!(
            breadcrumb_items(5, 640.0),
            vec![BreadcrumbItem::Hidden, BreadcrumbItem::Part(4)]
        );
    }

    #[test]
    fn ellipsize_label_preserves_ends() {
        assert_eq!(ellipsize_label("short", 10), "short");
        let label = ellipsize_label("very_long_archive_name.tar.gz", 16);
        assert!(label.chars().count() <= 16);
        assert!(label.starts_with("very"));
        assert!(label.ends_with(".tar.gz"));
    }

    #[test]
    fn preview_meta_height_adapts_and_clamps() {
        assert_eq!(stacked_preview_meta_height(&[], 4.0, 112.0), 0.0);
        assert_eq!(stacked_preview_meta_height(&[18.0], 4.0, 112.0), 18.0);
        assert_eq!(stacked_preview_meta_height(&[18.0, 36.0], 4.0, 112.0), 58.0);
        assert_eq!(
            stacked_preview_meta_height(&[60.0, 60.0], 4.0, 112.0),
            112.0
        );
    }
}
