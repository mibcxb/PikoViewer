//! Multi-image comparison mode.

use std::collections::HashSet;
use std::path::PathBuf;
use std::thread;
use std::time::Instant;

use crossbeam_channel::Sender as XSender;
use eframe::egui;
use egui::{Align2, Color32, FontId, Rect, Sense, TextureHandle, TextureOptions, Vec2};

use crate::ImageBrowser;
use crate::archive::ArchiveService;
use crate::decode;
use crate::media::{is_gif, is_media_ext, is_video_ext};
use crate::ui::tokens::dark;

pub(crate) struct CompareState {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) textures: Vec<Option<TextureHandle>>,
    pub(crate) failed: Vec<bool>,
    pub(crate) request_id: u64,
    pub(crate) pending: usize,
    pub(crate) zoom: f32,
    pub(crate) pan: Vec2,
}

pub(crate) struct CompareEvent {
    pub(crate) request_id: u64,
    pub(crate) index: usize,
    pub(crate) image: Result<egui::ColorImage, String>,
}

pub(crate) fn compare_candidates(
    files: &[PathBuf],
    selected: &HashSet<PathBuf>,
    dirs: &HashSet<PathBuf>,
) -> Vec<PathBuf> {
    files
        .iter()
        .filter(|p| {
            selected.contains(*p)
                && is_media_ext(p)
                && !is_video_ext(p)
                && !is_gif(p)
                && !dirs.contains(*p)
                && !crate::paths::is_local_dir(p)
        })
        .cloned()
        .collect()
}

pub(crate) fn compare_grid_layout(count: usize) -> Option<(usize, usize)> {
    match count {
        2 => Some((2, 1)),
        3 | 4 => Some((2, 2)),
        _ => None,
    }
}

pub(crate) fn compare_cell_rects(
    area: Rect,
    cols: usize,
    rows: usize,
    gap: f32,
    count: usize,
) -> Vec<Rect> {
    if cols == 0 || rows == 0 || count == 0 {
        return Vec::new();
    }
    let cell_w = ((area.width() - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(1.0);
    let cell_h = ((area.height() - gap * (rows.saturating_sub(1)) as f32) / rows as f32).max(1.0);
    let mut cells = Vec::with_capacity(count.min(cols * rows));
    for idx in 0..count.min(cols * rows) {
        let col = idx % cols;
        let row = idx / cols;
        let min = egui::pos2(
            area.left() + col as f32 * (cell_w + gap),
            area.top() + row as f32 * (cell_h + gap),
        );
        cells.push(Rect::from_min_size(min, egui::vec2(cell_w, cell_h)));
    }
    cells
}

pub(crate) fn compare_zoom_after_wheel(zoom: f32, scroll: f32) -> f32 {
    if scroll == 0.0 {
        return zoom.clamp(0.05, 64.0);
    }
    (zoom * (scroll * 0.0025).exp()).clamp(0.05, 64.0)
}

pub(crate) fn compare_event_matches_request(current_request: u64, event_request: u64) -> bool {
    current_request == event_request
}

pub(crate) fn compare_event_applicable(
    current_request: u64,
    event_request: u64,
    index: usize,
    count: usize,
) -> bool {
    compare_event_matches_request(current_request, event_request) && index < count
}

pub(crate) fn compare_pan_limit(cells: &[Rect], sizes: &[Option<Vec2>], zoom: f32) -> Vec2 {
    let mut limit = Vec2::new(f32::INFINITY, f32::INFINITY);
    let mut loaded = 0usize;
    for (cell, size) in cells.iter().zip(sizes.iter()) {
        let Some(ts) = size.filter(|ts| ts.x > 0.0 && ts.y > 0.0) else {
            continue;
        };
        let inner = cell.shrink(6.0);
        let fit = (inner.width() / ts.x).min(inner.height() / ts.y).max(0.001);
        let rendered = ts * fit * zoom;
        let max_x = ((rendered.x - inner.width()) / 2.0).max(0.0);
        let max_y = ((rendered.y - inner.height()) / 2.0).max(0.0);
        limit.x = limit.x.min(max_x);
        limit.y = limit.y.min(max_y);
        loaded += 1;
    }
    if loaded == 0 {
        Vec2::ZERO
    } else {
        Vec2::new(limit.x.max(0.0), limit.y.max(0.0))
    }
}

pub(crate) fn compare_clamp_pan(pan: Vec2, limit: Vec2) -> Vec2 {
    Vec2::new(
        pan.x.clamp(-limit.x.max(0.0), limit.x.max(0.0)),
        pan.y.clamp(-limit.y.max(0.0), limit.y.max(0.0)),
    )
}

pub(crate) fn compare_toolbar_two_rows(available_width: f32) -> bool {
    available_width < 520.0
}

fn decode_compare_item_guarded<F>(load: F) -> Result<egui::ColorImage, String>
where
    F: FnOnce() -> Option<egui::ColorImage>,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(load)) {
        Ok(Some(image)) => Ok(image),
        _ => Err(crate::i18n::t("无法加载")),
    }
}

fn dark_button(ui: &mut egui::Ui, text: impl Into<String>, tip: impl Into<String>) -> bool {
    ui.add(
        egui::Button::new(
            egui::RichText::new(text.into())
                .color(dark::TEXT)
                .size(crate::ui::tokens::font_px(12.0)),
        )
        .fill(dark::PANEL_2)
        .stroke(egui::Stroke::new(1.0, dark::BORDER))
        .corner_radius(8),
    )
    .on_hover_text(tip.into())
    .clicked()
}

fn compare_nav_row(ui: &mut egui::Ui, count: usize, close: &mut bool) {
    if dark_button(ui, crate::i18n::t("返回"), crate::i18n::t("返回图库 (Esc)")) {
        *close = true;
    }
    ui.separator();
    ui.label(
        egui::RichText::new(crate::i18n::tf("对比（{} 张）", &[&count.to_string()]))
            .color(dark::TEXT)
            .strong(),
    );
}

fn compare_zoom_row(ui: &mut egui::Ui, zoom: &mut f32, reset: &mut bool) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if dark_button(ui, crate::i18n::t("适应"), crate::i18n::t("适应窗口 (0)")) {
            *reset = true;
        }
        if dark_button(ui, "+", crate::i18n::t("放大 (+)")) {
            *zoom = (*zoom * 1.25).clamp(0.05, 64.0);
        }
        ui.label(
            egui::RichText::new(format!("{:.0}%", *zoom * 100.0))
                .color(dark::TEXT)
                .size(crate::ui::tokens::font_px(12.0)),
        );
        if dark_button(ui, "−", crate::i18n::t("缩小 (-)")) {
            *zoom = (*zoom / 1.25).clamp(0.05, 64.0);
        }
    });
}

impl ImageBrowser {
    pub(crate) fn open_compare_from_selection(&mut self, ctx: &egui::Context) {
        let selected: HashSet<PathBuf> = if self.selection_multi.is_empty() {
            self.selected.iter().cloned().collect()
        } else {
            self.selection_multi.clone()
        };
        let files = self.filtered_files();
        let paths = compare_candidates(&files, &selected, &self.view_dirs);
        if !(2..=4).contains(&paths.len()) {
            self.toast = Some((
                crate::i18n::t("请选择 2–4 张静态图片进行对比"),
                Instant::now(),
            ));
            return;
        }
        self.open_compare(paths, ctx);
    }

    pub(crate) fn open_compare(&mut self, paths: Vec<PathBuf>, ctx: &egui::Context) {
        let request_id = self.next_id();
        while self.compare_rx.try_recv().is_ok() {}
        let n = paths.len();
        self.compare = Some(CompareState {
            paths: paths.clone(),
            textures: vec![None; n],
            failed: vec![false; n],
            request_id,
            pending: n,
            zoom: 1.0,
            pan: Vec2::ZERO,
        });
        let archive = self.archive.clone();
        let tx = self.compare_tx.clone();
        let ctx2 = ctx.clone();
        let spawned = thread::Builder::new()
            .name("compare-load".into())
            .spawn(move || load_compare_entries(paths, request_id, archive, tx, ctx2));
        if spawned.is_err() {
            if let Some(state) = self.compare.as_mut() {
                state.pending = 0;
                state.failed.fill(true);
            }
            self.toast = Some((crate::i18n::t("无法加载"), Instant::now()));
        }
        ctx.request_repaint();
    }

    pub(crate) fn poll_compare_results(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.compare_rx.try_recv() {
            let Some(state) = self.compare.as_mut() else {
                continue;
            };
            if !compare_event_applicable(
                state.request_id,
                ev.request_id,
                ev.index,
                state.textures.len(),
            ) {
                continue;
            }
            state.pending = state.pending.saturating_sub(1);
            match ev.image {
                Ok(ci) => {
                    let tex = ctx.load_texture(
                        format!("compare:{}:{}", state.request_id, ev.index),
                        ci,
                        TextureOptions::LINEAR,
                    );
                    state.textures[ev.index] = Some(tex);
                    state.failed[ev.index] = false;
                }
                Err(_) => {
                    state.failed[ev.index] = true;
                }
            }
            ctx.request_repaint();
        }
    }

    pub(crate) fn close_compare(&mut self) {
        self.compare = None;
    }

    pub(crate) fn handle_compare_keys(&mut self, ctx: &egui::Context) {
        let pressed = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        if pressed(egui::Key::Escape) {
            self.close_compare();
            return;
        }
        let Some(state) = self.compare.as_mut() else {
            return;
        };
        if pressed(egui::Key::Plus) || pressed(egui::Key::Equals) {
            state.zoom = (state.zoom * 1.25).clamp(0.05, 64.0);
        }
        if pressed(egui::Key::Minus) {
            state.zoom = (state.zoom / 1.25).clamp(0.05, 64.0);
        }
        if pressed(egui::Key::Num0) {
            state.zoom = 1.0;
            state.pan = Vec2::ZERO;
        }
    }

    pub(crate) fn compare_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(state) = self.compare.as_ref() else {
            return;
        };
        let count = state.paths.len();
        let mut zoom = state.zoom;
        let mut close = false;
        let mut reset = false;
        egui::Panel::top("compare_bar")
            .frame(
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                if compare_toolbar_two_rows(ui.available_width()) {
                    ui.horizontal(|ui| compare_nav_row(ui, count, &mut close));
                    ui.horizontal(|ui| compare_zoom_row(ui, &mut zoom, &mut reset));
                } else {
                    ui.horizontal(|ui| {
                        compare_nav_row(ui, count, &mut close);
                        compare_zoom_row(ui, &mut zoom, &mut reset);
                    });
                }
            });
        if close {
            self.close_compare();
            return;
        }
        if let Some(state) = self.compare.as_mut() {
            if reset {
                state.zoom = 1.0;
                state.pan = Vec2::ZERO;
            } else {
                state.zoom = zoom;
            }
        }
        let central = egui::CentralPanel::default().frame(
            egui::Frame::default()
                .fill(dark::CANVAS)
                .inner_margin(egui::Margin::same(0)),
        );
        central.show(ui, |ui| {
            let avail = ui.available_rect_before_wrap();
            let resp = ui.allocate_rect(avail, Sense::click_and_drag());
            let Some(state) = self.compare.as_mut() else {
                return;
            };
            let Some((cols, rows)) = compare_grid_layout(state.paths.len()) else {
                return;
            };
            let cells = compare_cell_rects(avail, cols, rows, 8.0, state.paths.len());
            if resp.hovered() {
                let scroll = ctx.input_mut(|i| {
                    let d = i.smooth_scroll_delta.y;
                    i.smooth_scroll_delta = Vec2::ZERO;
                    d
                });
                if scroll != 0.0 {
                    state.zoom = compare_zoom_after_wheel(state.zoom, scroll);
                }
            }
            if resp.double_clicked() {
                state.zoom = 1.0;
                state.pan = Vec2::ZERO;
            }
            if resp.dragged() {
                state.pan += resp.drag_delta();
            }
            let sizes: Vec<Option<Vec2>> = state
                .textures
                .iter()
                .map(|tex| tex.as_ref().map(|t| t.resolution_vec2()))
                .collect();
            let limit = compare_pan_limit(&cells, &sizes, state.zoom);
            state.pan = compare_clamp_pan(state.pan, limit);
            let painter = ui.painter_at(avail);
            for (i, cell) in cells.iter().enumerate() {
                painter.rect_filled(*cell, 8.0, dark::PANEL);
                painter.rect_stroke(
                    *cell,
                    8.0,
                    egui::Stroke::new(1.0, dark::BORDER),
                    egui::StrokeKind::Inside,
                );
                let inner = cell.shrink(6.0);
                if let Some(tex) = &state.textures[i] {
                    let ts = tex.resolution_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let fit = (inner.width() / ts.x).min(inner.height() / ts.y).max(0.001);
                        let size = ts * fit * state.zoom;
                        let max_x = ((size.x - inner.width()) / 2.0).max(0.0);
                        let max_y = ((size.y - inner.height()) / 2.0).max(0.0);
                        let pan = Vec2::new(
                            state.pan.x.clamp(-max_x, max_x),
                            state.pan.y.clamp(-max_y, max_y),
                        );
                        let rect = Rect::from_center_size(inner.center() + pan, size);
                        let cp = painter.with_clip_rect(inner);
                        cp.image(
                            tex.id(),
                            rect,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else if state.failed[i] {
                    painter.text(
                        inner.center(),
                        Align2::CENTER_CENTER,
                        crate::i18n::t("无法加载"),
                        FontId::proportional(crate::ui::tokens::font_px(13.0)),
                        dark::TEXT_2,
                    );
                } else {
                    painter.text(
                        inner.center(),
                        Align2::CENTER_CENTER,
                        "…",
                        FontId::proportional(crate::ui::tokens::font_px(18.0)),
                        dark::TEXT_MUTED,
                    );
                }
                let full_name = state.paths[i]
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let short = crate::elide_text(
                    &full_name,
                    (cell.width() - 20.0).max(30.0),
                    crate::ui::tokens::font_px(12.0),
                );
                painter.text(
                    egui::pos2(cell.left() + 10.0, cell.bottom() - 10.0),
                    Align2::LEFT_BOTTOM,
                    short,
                    FontId::proportional(crate::ui::tokens::font_px(12.0)),
                    dark::TEXT,
                );
            }
            for (i, cell) in cells.iter().enumerate() {
                ui.interact(
                    *cell,
                    ui.scope_id().with(("compare_cell", i)),
                    Sense::hover(),
                )
                .on_hover_text(crate::paths::display_path(&state.paths[i]));
            }
            if state.pending > 0 {
                ctx.request_repaint();
            }
        });
    }
}

fn load_compare_entries(
    paths: Vec<PathBuf>,
    request_id: u64,
    archive: ArchiveService,
    tx: XSender<CompareEvent>,
    ctx: egui::Context,
) {
    for (index, path) in paths.iter().enumerate() {
        let image = decode_compare_item_guarded(|| decode::decode_preview(path, &archive));
        let _ = tx.send(CompareEvent {
            request_id,
            index,
            image,
        });
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn compare_candidates_filter_and_preserve_order() {
        let files = vec![
            PathBuf::from("b.jpg"),
            PathBuf::from("a.png"),
            PathBuf::from("anim.gif"),
            PathBuf::from("clip.mp4"),
            PathBuf::from("c.webp"),
        ];
        let selected = HashSet::from([
            PathBuf::from("a.png"),
            PathBuf::from("b.jpg"),
            PathBuf::from("anim.gif"),
            PathBuf::from("clip.mp4"),
        ]);
        assert_eq!(
            compare_candidates(&files, &selected, &HashSet::new()),
            vec![PathBuf::from("b.jpg"), PathBuf::from("a.png")]
        );
    }

    #[test]
    fn compare_candidates_exclude_remote_and_archive_dirs() {
        let remote_dir = PathBuf::from("smb://host/share/folder.jpg");
        let archive_dir = PathBuf::from("a.zip!/sub.jpg");
        let image = PathBuf::from("smb://host/share/a.jpg");
        let files = vec![remote_dir.clone(), archive_dir.clone(), image.clone()];
        let selected = HashSet::from([remote_dir.clone(), archive_dir.clone(), image.clone()]);
        let dirs = HashSet::from([remote_dir, archive_dir]);
        assert_eq!(compare_candidates(&files, &selected, &dirs), vec![image]);
    }

    #[test]
    fn compare_grid_layout_handles_two_to_four() {
        assert_eq!(compare_grid_layout(2), Some((2, 1)));
        assert_eq!(compare_grid_layout(3), Some((2, 2)));
        assert_eq!(compare_grid_layout(4), Some((2, 2)));
        assert_eq!(compare_grid_layout(1), None);
        assert_eq!(compare_grid_layout(5), None);
    }

    #[test]
    fn compare_cell_rects_fill_area_with_gap() {
        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(810.0, 410.0));
        let cells = compare_cell_rects(area, 2, 2, 10.0, 3);
        assert_eq!(cells.len(), 3);
        assert_eq!(cells[0].width(), 400.0);
        assert_eq!(cells[0].height(), 200.0);
        assert_eq!(cells[1].min.x, 410.0);
        assert_eq!(cells[2].min.y, 210.0);
    }

    #[test]
    fn compare_events_require_matching_request_and_zoom_clamps() {
        assert!(compare_event_matches_request(4, 4));
        assert!(!compare_event_matches_request(4, 3));
        assert!(compare_event_applicable(4, 4, 0, 2));
        assert!(!compare_event_applicable(4, 3, 0, 2));
        assert!(!compare_event_applicable(4, 4, 2, 2));
        assert!(compare_zoom_after_wheel(1.0, 0.0) == 1.0);
        let up = compare_zoom_after_wheel(1.0, 100.0);
        let down = compare_zoom_after_wheel(1.0, -100.0);
        assert!((up - (100.0f32 * 0.0025).exp()).abs() < 0.001);
        assert!((down - (-100.0f32 * 0.0025).exp()).abs() < 0.001);
        assert!(up > 1.0 && down < 1.0);
        assert!(compare_zoom_after_wheel(1.0, 1000.0) <= 64.0);
        assert!(compare_zoom_after_wheel(1.0, -1000.0) >= 0.05);
    }

    #[test]
    fn compare_pan_is_clamped_to_tightest_cell() {
        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(106.0, 106.0));
        let cells = compare_cell_rects(area, 1, 1, 0.0, 1);
        let size = Some(egui::vec2(100.0, 100.0));
        assert_eq!(compare_pan_limit(&cells, &[size], 1.0), egui::Vec2::ZERO);
        let limit = compare_pan_limit(&cells, &[size], 2.0);
        assert!((limit.x - 47.0).abs() < 0.01 && (limit.y - 47.0).abs() < 0.01);
        assert_eq!(
            compare_clamp_pan(egui::vec2(200.0, -200.0), limit),
            egui::vec2(47.0, -47.0)
        );
        assert_eq!(
            compare_clamp_pan(egui::vec2(200.0, -200.0), egui::Vec2::ZERO),
            egui::Vec2::ZERO
        );
    }

    #[test]
    fn compare_item_guard_converts_panic_and_none_to_failure() {
        let img = egui::ColorImage::new([1, 1], vec![egui::Color32::RED]);
        assert!(decode_compare_item_guarded(|| Some(img)).is_ok());
        assert!(decode_compare_item_guarded(|| None).is_err());
        assert!(decode_compare_item_guarded(|| panic!("boom")).is_err());
    }

    #[test]
    fn compare_candidates_exclude_local_directories_named_like_images() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder.jpg");
        std::fs::create_dir(&folder).unwrap();
        let image = dir.path().join("a.jpg");
        std::fs::write(&image, b"x").unwrap();
        let files = vec![folder.clone(), image.clone()];
        let selected = HashSet::from([folder.clone(), image.clone()]);
        let dirs = HashSet::from([folder]);
        assert_eq!(compare_candidates(&files, &selected, &dirs), vec![image]);
    }

    #[test]
    fn compare_toolbar_uses_two_rows_when_narrow() {
        assert!(compare_toolbar_two_rows(360.0));
        assert!(!compare_toolbar_two_rows(800.0));
    }
}
