//! Viewer UI: single image (tiled overview + detail tiles), GIF and video.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::ImageBrowser;
use crate::decode::Histogram;
use crate::export::{CropRect, ExportFormat, TransformSpec};
use crate::media::video::{VideoCmd, VideoEvent, VideoUiState, format_ts};
use crate::media::{is_gif, is_media_ext, is_video_ext};
use crate::model::Work;
use crate::tile::{TileEvent, ViewerImage, tile_bounds, tile_count, tile_offset};
use crate::ui::export_dialog::ExportDialog;
use crate::ui::tokens::dark;
use eframe::egui;
use egui::{Align2, Color32, FontId, Sense, TextureOptions, Vec2};

const STRIP_HEIGHT: f32 = 108.0;
const WHEEL_NAV_STEP: f32 = 50.0;
const MAGNIFIER_SIZE: f32 = 160.0;
const MAGNIFIER_SCALE: f32 = 2.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CropAspect {
    #[default]
    Free,
    Square,
    Ratio4x3,
    Ratio3x2,
    Ratio16x9,
}

impl CropAspect {
    fn ratio(self) -> Option<f32> {
        match self {
            Self::Free => None,
            Self::Square => Some(1.0),
            Self::Ratio4x3 => Some(4.0 / 3.0),
            Self::Ratio3x2 => Some(3.0 / 2.0),
            Self::Ratio16x9 => Some(16.0 / 9.0),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CropModeState {
    pub(crate) aspect: CropAspect,
    pub(crate) rect: Option<CropRect>,
    pub(crate) drag_start: Option<egui::Pos2>,
    pub(crate) drag_current: Option<egui::Pos2>,
}

fn screen_rect_to_crop_rect(
    sel: egui::Rect,
    image_rect: egui::Rect,
    display_w: u32,
    display_h: u32,
) -> Option<CropRect> {
    if display_w == 0 || display_h == 0 || image_rect.width() <= 0.0 || image_rect.height() <= 0.0 {
        return None;
    }
    let x0 = sel.min.x.max(image_rect.min.x).min(image_rect.max.x);
    let x1 = sel.max.x.max(image_rect.min.x).min(image_rect.max.x);
    let y0 = sel.min.y.max(image_rect.min.y).min(image_rect.max.y);
    let y1 = sel.max.y.max(image_rect.min.y).min(image_rect.max.y);
    if x1 - x0 < 1.0 || y1 - y0 < 1.0 {
        return None;
    }
    let fx0 = ((x0 - image_rect.min.x) / image_rect.width()) * display_w as f32;
    let fx1 = ((x1 - image_rect.min.x) / image_rect.width()) * display_w as f32;
    let fy0 = ((y0 - image_rect.min.y) / image_rect.height()) * display_h as f32;
    let fy1 = ((y1 - image_rect.min.y) / image_rect.height()) * display_h as f32;
    let px0 = (fx0.floor() as i64).clamp(0, display_w as i64) as u32;
    let px1 = (fx1.ceil() as i64).clamp(0, display_w as i64) as u32;
    let py0 = (fy0.floor() as i64).clamp(0, display_h as i64) as u32;
    let py1 = (fy1.ceil() as i64).clamp(0, display_h as i64) as u32;
    if px1 <= px0 || py1 <= py0 {
        return None;
    }
    Some(CropRect {
        x: px0,
        y: py0,
        w: px1 - px0,
        h: py1 - py0,
    })
}

fn crop_rect_to_screen(
    rect: CropRect,
    image_rect: egui::Rect,
    display_w: u32,
    display_h: u32,
) -> egui::Rect {
    let sx = image_rect.width() / display_w.max(1) as f32;
    let sy = image_rect.height() / display_h.max(1) as f32;
    egui::Rect::from_min_size(
        egui::pos2(
            image_rect.min.x + rect.x as f32 * sx,
            image_rect.min.y + rect.y as f32 * sy,
        ),
        egui::vec2(rect.w as f32 * sx, rect.h as f32 * sy),
    )
}

fn apply_crop_aspect(
    rect: CropRect,
    aspect: CropAspect,
    display_w: u32,
    display_h: u32,
) -> CropRect {
    let Some(ratio) = aspect.ratio() else {
        return rect;
    };
    if display_w == 0 || display_h == 0 {
        return rect;
    }
    let mut w = rect.w.max(1) as f32;
    let mut h = rect.h.max(1) as f32;
    if w / h > ratio {
        h = w / ratio;
    } else {
        w = h * ratio;
    }
    let max_w = display_w as f32;
    let max_h = display_h as f32;
    if w > max_w || h > max_h {
        let scale = (max_w / w).min(max_h / h);
        w *= scale;
        h *= scale;
    }
    let mut wi = w.round().max(1.0) as u32;
    let mut hi = h.round().max(1.0) as u32;
    if wi > display_w {
        wi = display_w;
        hi = ((wi as f32) / ratio).round().max(1.0) as u32;
    }
    if hi > display_h {
        hi = display_h;
        wi = ((hi as f32) * ratio).round().max(1.0) as u32;
    }
    wi = wi.clamp(1, display_w);
    hi = hi.clamp(1, display_h);
    let cx = rect.x as f32 + rect.w as f32 / 2.0;
    let cy = rect.y as f32 + rect.h as f32 / 2.0;
    let x = (cx - wi as f32 / 2.0)
        .round()
        .clamp(0.0, (display_w - wi) as f32) as u32;
    let y = (cy - hi as f32 / 2.0)
        .round()
        .clamp(0.0, (display_h - hi) as f32) as u32;
    CropRect { x, y, w: wi, h: hi }
}

#[derive(Clone, Copy, Debug)]
struct ViewerGeometry {
    fit_scale: f32,
    scale: f32,
    display_w: f32,
    display_h: f32,
    image_rect: egui::Rect,
}

fn displayed_dims(w: usize, h: usize, rotation: u16) -> (f32, f32) {
    if rotation % 2 == 1 {
        (h as f32, w as f32)
    } else {
        (w as f32, h as f32)
    }
}

fn viewer_geometry(
    avail: egui::Rect,
    src_w: usize,
    src_h: usize,
    rotation: u16,
    zoom: f32,
    pan: Vec2,
    pad: f32,
) -> ViewerGeometry {
    let (display_w, display_h) = displayed_dims(src_w, src_h, rotation);
    let fit_scale = ((avail.width() - pad * 2.0) / display_w)
        .min((avail.height() - pad * 2.0) / display_h)
        .clamp(0.001, 1.0);
    let scale = (fit_scale * zoom).max(0.001);
    let size = Vec2::new(display_w * scale, display_h * scale);
    let max_x = ((size.x - avail.width()) / 2.0).max(0.0);
    let max_y = ((size.y - avail.height()) / 2.0).max(0.0);
    let clamped_pan = Vec2::new(pan.x.clamp(-max_x, max_x), pan.y.clamp(-max_y, max_y));
    let image_rect = egui::Rect::from_center_size(avail.center() + clamped_pan, size);
    ViewerGeometry {
        fit_scale,
        scale,
        display_w,
        display_h,
        image_rect,
    }
}

fn clamp_point(point: egui::Pos2, rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(
        point.x.clamp(rect.min.x, rect.max.x),
        point.y.clamp(rect.min.y, rect.max.y),
    )
}

fn region_zoom_target(
    old_zoom: f32,
    old_pan: Vec2,
    avail: egui::Rect,
    image_rect: egui::Rect,
    display_dims: (f32, f32),
    selection: egui::Rect,
) -> Option<(f32, Vec2)> {
    let x0 = selection.min.x.max(image_rect.min.x).min(image_rect.max.x);
    let x1 = selection.max.x.max(image_rect.min.x).min(image_rect.max.x);
    let y0 = selection.min.y.max(image_rect.min.y).min(image_rect.max.y);
    let y1 = selection.max.y.max(image_rect.min.y).min(image_rect.max.y);
    let sel = egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
    if sel.width() < 4.0 || sel.height() < 4.0 {
        return None;
    }
    let raw = (avail.width() / sel.width()).min(avail.height() / sel.height());
    let new_zoom = (old_zoom * raw).clamp(0.05, 64.0);
    let factor = new_zoom / old_zoom;
    let image_center = avail.center() + old_pan;
    let mut new_pan = (image_center - sel.center()) * factor;
    let current_scale = image_rect.width() / display_dims.0.max(1.0);
    let new_size = Vec2::new(
        display_dims.0 * current_scale * factor,
        display_dims.1 * current_scale * factor,
    );
    let max_x = ((new_size.x - avail.width()) / 2.0).max(0.0);
    let max_y = ((new_size.y - avail.height()) / 2.0).max(0.0);
    new_pan.x = new_pan.x.clamp(-max_x, max_x);
    new_pan.y = new_pan.y.clamp(-max_y, max_y);
    Some((new_zoom, new_pan))
}

fn magnifier_image_center(
    pointer: egui::Pos2,
    image_center: egui::Pos2,
    main_scale: f32,
    target_scale: f32,
) -> egui::Pos2 {
    let scale = main_scale.max(0.0001);
    image_center + (pointer - image_center) * (1.0 - target_scale / scale)
}

fn magnifier_should_show(
    ctrl: bool,
    fits: bool,
    primary_down: bool,
    pointer_in_canvas: bool,
) -> bool {
    !ctrl && fits && primary_down && pointer_in_canvas
}

fn crop_allows_transform_controls(crop_mode: bool) -> bool {
    !crop_mode
}

fn drag_start_point(
    press_origin: Option<egui::Pos2>,
    interact_pos: Option<egui::Pos2>,
) -> Option<egui::Pos2> {
    press_origin.or(interact_pos)
}

fn viewer_pan_allowed(
    dragged: bool,
    region_active: bool,
    region_suppressed: bool,
    magnifier_active: bool,
    ctrl: bool,
) -> bool {
    dragged && !region_active && !region_suppressed && !magnifier_active && !ctrl
}

fn region_zoom_commit_allowed(ctrl: bool, region_active: bool, drag_stopped: bool) -> bool {
    ctrl && region_active && drag_stopped
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CropEntryError {
    Unsupported,
    Loading,
}

fn crop_entry_error(exportable: bool, loaded: bool) -> Option<CropEntryError> {
    if !exportable {
        Some(CropEntryError::Unsupported)
    } else if !loaded {
        Some(CropEntryError::Loading)
    } else {
        None
    }
}

fn crop_from_screen_selection(
    sel: egui::Rect,
    image_rect: egui::Rect,
    display_w: u32,
    display_h: u32,
    aspect: CropAspect,
) -> Option<CropRect> {
    let crop = screen_rect_to_crop_rect(sel, image_rect, display_w, display_h)?;
    Some(apply_crop_aspect(crop, aspect, display_w, display_h))
}

fn clamp_loupe_center(pointer: egui::Pos2, avail: egui::Rect, size: f32) -> egui::Pos2 {
    let radius = size * 0.5;
    let min_x = avail.left() + radius;
    let max_x = (avail.right() - radius).max(min_x);
    let min_y = avail.top() + radius;
    let max_y = (avail.bottom() - radius).max(min_y);
    egui::pos2(pointer.x.clamp(min_x, max_x), pointer.y.clamp(min_y, max_y))
}

pub(crate) fn wheel_navigate_steps(accum: f32) -> (isize, f32) {
    let steps = (accum / WHEEL_NAV_STEP).trunc() as isize;
    (steps, accum - steps as f32 * WHEEL_NAV_STEP)
}

#[derive(Debug, PartialEq)]
enum CanvasWheelAction {
    Zoom(f32),
    Navigate(isize),
}

fn canvas_wheel_action(
    mode: crate::model::WheelMode,
    zoom_modifier: bool,
    scroll: f32,
    accum: &mut f32,
) -> CanvasWheelAction {
    if mode == crate::model::WheelMode::Navigate && !zoom_modifier {
        *accum += scroll;
        let (steps, remainder) = wheel_navigate_steps(*accum);
        *accum = remainder;
        CanvasWheelAction::Navigate(steps)
    } else {
        CanvasWheelAction::Zoom((scroll * 0.0025).exp())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ViewerToolbarLayout {
    compact: bool,
    show_dimensions: bool,
    max_filename_width: f32,
}

fn viewer_toolbar_layout(available_width: f32) -> ViewerToolbarLayout {
    let compact = available_width < 900.0;
    let show_dimensions = available_width >= 620.0;
    let max_filename_width = if compact {
        (available_width - 460.0 - if show_dimensions { 70.0 } else { 0.0 }).clamp(56.0, 200.0)
    } else {
        (available_width - 820.0).clamp(80.0, 280.0)
    };
    ViewerToolbarLayout {
        compact,
        show_dimensions,
        max_filename_width,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct VideoControlsLayout {
    play_w: f32,
    time_w: f32,
    mute_w: f32,
    volume_w: f32,
    timeline_w: f32,
}

fn video_controls_layout(row_width: f32, scale: f32, gap: f32) -> VideoControlsLayout {
    let play_w = 56.0 * scale;
    let time_w = 84.0 * scale;
    let mute_w = 62.0 * scale;
    let volume_w = 68.0 * scale;
    let fixed = play_w + time_w + mute_w + volume_w + gap * 4.0;
    let timeline_w = (row_width - fixed).max(40.0);
    VideoControlsLayout {
        play_w,
        time_w,
        mute_w,
        volume_w,
        timeline_w,
    }
}

fn histogram_widget(ui: &mut egui::Ui, hist: &Histogram) {
    let width = ui.available_width().clamp(80.0, 260.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 88.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, dark::PANEL_2);
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0, dark::BORDER),
        egui::StrokeKind::Inside,
    );
    let max_val = hist.max();
    if max_val == 0 {
        return;
    }
    let inner = rect.shrink(4.0);
    let w = inner.width().max(1.0);
    let h = inner.height().max(1.0);
    let max_f = max_val as f32;
    let draw_channel = |data: &[u32; 256], color: Color32, width: f32| {
        let mut prev = None;
        for (i, &count) in data.iter().enumerate() {
            let x = inner.left() + (i as f32 / 255.0) * w;
            let y = inner.bottom() - (count as f32 / max_f) * h;
            let p = egui::pos2(x, y);
            if let Some(prev) = prev {
                painter.line_segment([prev, p], egui::Stroke::new(width, color));
            }
            prev = Some(p);
        }
    };
    draw_channel(
        &hist.r,
        Color32::from_rgba_unmultiplied(255, 96, 96, 200),
        1.2,
    );
    draw_channel(
        &hist.g,
        Color32::from_rgba_unmultiplied(96, 220, 128, 200),
        1.2,
    );
    draw_channel(
        &hist.b,
        Color32::from_rgba_unmultiplied(110, 156, 255, 200),
        1.2,
    );
    draw_channel(
        &hist.luma,
        Color32::from_rgba_unmultiplied(255, 255, 255, 150),
        1.0,
    );
}

fn fullscreen_caption_lines(
    path: &Path,
    index: usize,
    total: usize,
    meta: &crate::model::FileMetaInfo,
) -> Vec<String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| crate::paths::display_path(path));
    let mut summary = vec![format!("{} / {}", index + 1, total)];
    if let Some((w, h)) = meta.dims {
        summary.push(format!("{} × {} px", w, h));
    }
    if let Some(size) = meta.size {
        summary.push(format!("{:.1} KB", size as f64 / 1024.0));
    }
    let mut lines = vec![name, summary.join("  ·  ")];
    if let Some(exif) = &meta.exif
        && !exif.trim().is_empty()
    {
        lines.push(exif.clone());
    }
    lines
}

fn apply_dark_visuals(ui: &mut egui::Ui) {
    let v = ui.visuals_mut();
    *v = egui::Visuals::dark();
    v.window_fill = dark::PANEL;
    v.panel_fill = dark::PANEL;
    v.faint_bg_color = dark::PANEL_2;
    v.extreme_bg_color = dark::CANVAS;
    v.selection.bg_fill = dark::SELECTION_BG;
    v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = dark::ACCENT_TEXT;
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, dark::TEXT_2);
    v.widgets.inactive.weak_bg_fill = dark::PANEL_2;
    v.widgets.inactive.bg_fill = dark::PANEL_2;
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, dark::TEXT);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, dark::BORDER);
    v.widgets.hovered.weak_bg_fill = dark::HOVER;
    v.widgets.hovered.bg_fill = dark::HOVER;
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, Color32::WHITE);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, dark::BORDER_STRONG);
    v.widgets.active.weak_bg_fill = dark::SELECTION_BG;
    v.widgets.active.bg_fill = dark::SELECTION_BG;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, Color32::WHITE);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, dark::ACCENT);
    v.widgets.open.weak_bg_fill = dark::PANEL_2;
    v.widgets.open.bg_fill = dark::PANEL_2;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0, dark::TEXT);
    v.widgets.open.bg_stroke = egui::Stroke::new(1.0, dark::BORDER_STRONG);
}

struct SingleViewTiles<'a> {
    path: &'a Path,
    doc_request_id: u64,
    avail: egui::Rect,
    center: egui::Pos2,
    scale: f32,
    rot_swap: bool,
    angle: f32,
    width: usize,
    height: usize,
    cached: &'a [((u32, u32), egui::TextureHandle)],
    pending: &'a HashSet<(u32, u32)>,
}

impl ImageBrowser {
    pub(crate) fn reset_gif(&mut self) {
        self.gif = None;
        self.gif_path = None;
        self.gif_pending.clear();
        self.gif_failed.clear();
    }

    pub(crate) fn poll_tiler(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.tile_rx.try_recv() {
            match ev {
                TileEvent::Opened {
                    path,
                    request_id,
                    width,
                    height,
                    tiled,
                    overview_scale,
                    overview,
                    histogram,
                } => {
                    let current = self.full_pending.get(&path) == Some(&request_id);
                    if current {
                        self.full_pending.remove(&path);
                    }
                    if !current || self.view_image.as_deref() != Some(path.as_path()) {
                        continue;
                    }
                    let tex = ctx.load_texture(
                        format!("overview:{}", path.to_string_lossy()),
                        overview,
                        TextureOptions::LINEAR,
                    );
                    self.full_failed.remove(&path);
                    self.full = Some(ViewerImage {
                        path,
                        request_id,
                        width,
                        height,
                        overview: tex,
                        overview_scale,
                        tiled,
                        histogram: *histogram,
                        tiles: HashMap::new(),
                        tile_order: VecDeque::new(),
                        tile_pending: HashSet::new(),
                    });
                    ctx.request_repaint();
                }
                TileEvent::Failed { path, request_id } => {
                    let current = self.full_pending.get(&path) == Some(&request_id);
                    if current {
                        self.full_pending.remove(&path);
                    }
                    if !current || self.view_image.as_deref() != Some(path.as_path()) {
                        continue;
                    }
                    self.full = None;
                    self.full_failed.insert(path, Instant::now());
                    self.toast = Some((crate::i18n::t("无法解码这张图片"), Instant::now()));
                    ctx.request_repaint();
                }
                TileEvent::Tile {
                    path,
                    request_id,
                    col,
                    row,
                    img,
                } => {
                    let Some(doc) = self.full.as_mut() else {
                        continue;
                    };
                    if doc.path != path || doc.request_id != request_id {
                        continue;
                    }
                    match img {
                        Ok(ci) => doc.insert_tile(ctx, col, row, ci),
                        Err(_) => {
                            doc.tile_pending.remove(&(col, row));
                        }
                    }
                    ctx.request_repaint();
                }
            }
        }
        if self.full_pending.values().next().is_some()
            || self
                .full
                .as_ref()
                .map(|d| !d.tile_pending.is_empty())
                .unwrap_or(false)
        {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    pub(crate) fn poll_video(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.video_ev_rx.try_recv() {
            match ev {
                VideoEvent::Opened {
                    seq,
                    w,
                    h,
                    duration_ms,
                    fps,
                } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.width = w;
                        v.height = h;
                        v.duration_ms = duration_ms;
                        v.fps = fps;
                        v.playing = false;
                        v.pos_ms = 0.0;
                    }
                    self.video_open_pending = None;
                    ctx.request_repaint();
                }
                VideoEvent::Frame { seq, img, pos_ms } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        let dims = [img.width(), img.height()];
                        let name = format!("video-frame:{}", v.path.display());
                        match &mut v.tex {
                            Some(tex) if tex.resolution() == dims => {
                                tex.set(img, TextureOptions::LINEAR);
                            }
                            slot => {
                                *slot = Some(ctx.load_texture(name, img, TextureOptions::LINEAR));
                            }
                        }
                        v.pos_ms = pos_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::End { seq } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.playing = false;
                        v.pos_ms = v.duration_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::Error { seq, msg } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.failed = Some(msg);
                        v.playing = false;
                    }
                    ctx.request_repaint();
                }
            }
        }
        if let Some(v) = &mut self.video
            && (v.duration_ms > 0.0 || v.failed.is_some())
        {
            self.video_open_pending = None;
        }
    }

    pub(crate) fn reset_video(&mut self) {
        let _ = self.video_cmd_tx.send(VideoCmd::Close);
        self.video = None;
        self.video_open_pending = None;
        self.video_seq = 0;
    }

    fn apply_zoom_factor(&mut self, anchor: egui::Pos2, avail: egui::Rect, factor: f32) {
        let old_zoom = self.zoom;
        let new_zoom = (old_zoom * factor).clamp(0.05, 64.0);
        if (new_zoom - old_zoom).abs() > f32::EPSILON {
            let center = avail.center() + self.pan;
            let rel = anchor - center;
            let ratio = new_zoom / old_zoom;
            self.pan += rel * (1.0 - ratio);
            self.zoom = new_zoom;
        }
    }

    pub(crate) fn canvas_pan_zoom(
        &mut self,
        ui: &egui::Ui,
        resp: &egui::Response,
        avail: egui::Rect,
    ) {
        if resp.hovered() {
            let ctx = ui.ctx();
            let zoom_modifier = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            let scroll = ctx.input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                d
            });
            if scroll != 0.0 {
                let anchor = ctx
                    .input(|i| i.pointer.hover_pos())
                    .unwrap_or(avail.center());
                match canvas_wheel_action(
                    self.settings.wheel_mode,
                    zoom_modifier,
                    scroll,
                    &mut self.wheel_nav_accum,
                ) {
                    CanvasWheelAction::Navigate(steps) => {
                        if steps != 0 {
                            self.next_image(-steps);
                        }
                    }
                    CanvasWheelAction::Zoom(factor) => {
                        self.apply_zoom_factor(anchor, avail, factor);
                    }
                }
            }
        }
        if resp.dragged() {
            self.pan += resp.drag_delta();
        }
        if resp.double_clicked() {
            if (self.zoom - 1.0).abs() < 0.01 && self.pan.length_sq() < 1.0 {
                self.zoom = 1.0 / self.last_fit.max(0.001);
            } else {
                self.zoom = 1.0;
            }
            self.pan = Vec2::ZERO;
        }
    }

    pub(crate) fn draw_canvas_tex(
        &mut self,
        ui: &mut egui::Ui,
        avail: egui::Rect,
        tex: egui::TextureId,
        w: usize,
        h: usize,
    ) {
        let w = w.max(1) as f32;
        let h = h.max(1) as f32;
        let rot_swap = self.rotation % 2 == 1;
        let (ew, eh) = if rot_swap { (h, w) } else { (w, h) };
        let pad = 8.0;
        let base = ((avail.width() - pad * 2.0) / ew)
            .min((avail.height() - pad * 2.0) / eh)
            .clamp(0.001, 1.0);
        self.last_fit = base;
        let scale = (base * self.zoom).max(0.001);
        let rw = ew * scale;
        let rh = eh * scale;
        let max_x = ((rw - avail.width()) / 2.0).max(0.0);
        let max_y = ((rh - avail.height()) / 2.0).max(0.0);
        self.pan.x = self.pan.x.clamp(-max_x, max_x);
        self.pan.y = self.pan.y.clamp(-max_y, max_y);
        let center = avail.center() + self.pan;
        let size = Vec2::new(w * scale, h * scale);
        let img_rect = egui::Rect::from_center_size(center, size);
        let uv = if self.flip_h || self.flip_v {
            egui::Rect::from_min_max(
                egui::pos2(
                    if self.flip_h { 1.0 } else { 0.0 },
                    if self.flip_v { 1.0 } else { 0.0 },
                ),
                egui::pos2(
                    if self.flip_h { 0.0 } else { 1.0 },
                    if self.flip_v { 0.0 } else { 1.0 },
                ),
            )
        } else {
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
        };
        let angle = self.rotation as f32 * std::f32::consts::FRAC_PI_2;
        ui.scope_builder(egui::UiBuilder::new().max_rect(avail), |ui| {
            egui::Image::new(egui::load::SizedTexture::new(tex, size))
                .uv(uv)
                .rotate(angle, Vec2::splat(0.5))
                .paint_at(ui, img_rect);
        });
    }

    pub(crate) fn play_gif(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, dark::CANVAS);
        if self.gif_failed.contains(path) {
            let mut retry = false;
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::t("无法解码 GIF")).color(dark::TEXT_2),
                    );
                    ui.add_space(8.0);
                    if Self::dark_button(ui, crate::i18n::t("重试"), crate::i18n::t("重新解码"))
                        .clicked()
                    {
                        retry = true;
                    }
                });
            });
            if retry {
                self.gif_failed.remove(path);
                self.gif_pending.remove(path);
                ui.ctx().request_repaint();
            }
            return;
        }
        if self.gif_path.as_deref() != Some(path) || self.gif.is_none() {
            if !self.gif_pending.contains_key(path) {
                let id = self.next_id();
                self.gif_pending.insert(path.to_path_buf(), id);
                dbg_info!("request gif decode {:?}", path);
                let _ = self.work_tx.send(Work::Gif {
                    path: path.to_path_buf(),
                    request_id: id,
                });
                ui.ctx().request_repaint();
            }
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new(crate::i18n::t("正在解码 GIF…")).color(dark::TEXT_2));
            });
            return;
        }
        let (tex_id, next_delay, _n, frame_size) = {
            let anim = self.gif.as_mut().unwrap();
            let now = Instant::now();
            let dt = now.duration_since(anim.last_tick);
            anim.last_tick = now;
            anim.since_start += dt;
            let n = anim.frames.len();
            let mut guard = 0;
            while guard < n {
                let delay = anim.frames[anim.idx].0;
                if anim.since_start >= delay {
                    anim.since_start -= delay;
                    anim.idx = (anim.idx + 1) % n;
                    guard += 1;
                } else {
                    break;
                }
            }
            let next = anim.frames[anim.idx].0;
            let idx = anim.idx;
            let id = if let Some(tex) = &mut anim.tex {
                if anim.drawn_idx != Some(idx) {
                    tex.set(anim.frames[idx].1.clone(), TextureOptions::LINEAR);
                    anim.drawn_idx = Some(idx);
                }
                tex.id()
            } else {
                let ci = anim.frames[idx].1.clone();
                let tex = ui
                    .ctx()
                    .load_texture("gif-frame", ci, TextureOptions::LINEAR);
                let id = tex.id();
                anim.tex = Some(tex);
                anim.drawn_idx = Some(idx);
                id
            };
            let frame_size = anim
                .tex
                .as_ref()
                .map(|t| t.resolution_vec2())
                .unwrap_or(Vec2::new(1.0, 1.0));
            (id, next, n, frame_size)
        };
        ui.ctx().request_repaint_after(
            next_delay.clamp(Duration::from_millis(30), Duration::from_secs(1)),
        );
        let (w, h) = (frame_size.x as usize, frame_size.y as usize);
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        ui.painter_at(avail).rect_filled(avail, 0.0, dark::CANVAS);
        self.canvas_pan_zoom(ui, &resp, avail);
        self.draw_canvas_tex(ui, avail, tex_id, w, h);
    }

    pub(crate) fn play_video(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, dark::CANVAS);
        let need_open = self
            .video
            .as_ref()
            .map(|v| v.path != path || (v.width == 0 && v.tex.is_none()))
            .unwrap_or(true);
        if need_open {
            if self.video_open_pending.as_deref() != Some(path) {
                dbg_info!("request video open {:?}", path);
                let seq = self.next_id();
                self.video_seq = seq;
                let _ = self.video_cmd_tx.send(VideoCmd::Open {
                    path: path.to_path_buf(),
                    seq,
                });
                let volume = self.settings.video_volume.clamp(0.0, 1.0);
                let muted = self.settings.video_muted;
                self.video = Some(VideoUiState {
                    path: path.to_path_buf(),
                    width: 0,
                    height: 0,
                    duration_ms: 0.0,
                    fps: 30.0,
                    playing: false,
                    pos_ms: 0.0,
                    volume,
                    muted,
                    tex: None,
                    failed: None,
                });
                let _ = self.video_cmd_tx.send(VideoCmd::SetVolume(volume));
                let _ = self.video_cmd_tx.send(VideoCmd::SetMuted(muted));
                self.video_open_pending = Some(path.to_path_buf());
                self.video_scrub = None;
                ui.ctx().request_repaint();
            }
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new(crate::i18n::t("正在打开视频…")).color(dark::TEXT_2));
            });
            return;
        }

        if let Some(err) = self.video.as_ref().and_then(|v| v.failed.clone()) {
            let mut retry = false;
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tf("无法打开视频：{}", &[&err]))
                            .color(dark::TEXT_2),
                    );
                    ui.add_space(8.0);
                    if Self::dark_button(ui, crate::i18n::t("重试"), crate::i18n::t("重新打开视频"))
                        .clicked()
                    {
                        retry = true;
                    }
                });
            });
            if retry {
                self.reset_video();
                ui.ctx().request_repaint();
            }
            return;
        }

        let (tex_id, frame_w, frame_h) = match self.video.as_ref() {
            Some(v) if v.tex.is_some() => {
                let tex = v.tex.as_ref().unwrap();
                let (w, h) = if v.width > 0 && v.height > 0 {
                    (v.width as usize, v.height as usize)
                } else {
                    let r = tex.resolution();
                    (r[0], r[1])
                };
                (tex.id(), w, h)
            }
            _ => {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::t("正在打开视频…")).color(dark::TEXT_2),
                    );
                });
                return;
            }
        };
        {
            egui::Panel::bottom("video_controls")
                .show_separator_line(false)
                .frame(
                    egui::Frame::default()
                        .fill(dark::PANEL)
                        .inner_margin(egui::Margin::symmetric(10, 6)),
                )
                .show(ui, |ui| {
                    let (pos, dur, playing, muted, mut volume) = {
                        let v = self.video.as_ref().unwrap();
                        (
                            v.pos_ms,
                            v.duration_ms.max(1.0),
                            v.playing,
                            v.muted,
                            v.volume,
                        )
                    };
                    let mut slider_val = self.video_scrub.unwrap_or(pos);
                    let metrics = video_controls_layout(
                        ui.available_width(),
                        crate::ui::tokens::font_scale(),
                        ui.spacing().item_spacing.x,
                    );
                    let time = format!("{} / {}", format_ts(pos), format_ts(dur));
                    ui.scope(|ui| {
                        apply_dark_visuals(ui);
                        ui.horizontal(|ui| {
                            if Self::dark_button_sized(
                                ui,
                                if playing {
                                    crate::i18n::t("暂停")
                                } else {
                                    crate::i18n::t("播放")
                                },
                                crate::i18n::t("播放 / 暂停"),
                                false,
                                Vec2::new(metrics.play_w, 28.0),
                            )
                            .clicked()
                            {
                                let v = self.video.as_mut().unwrap();
                                v.playing = !v.playing;
                                let _ = self.video_cmd_tx.send(if v.playing {
                                    VideoCmd::Play
                                } else {
                                    VideoCmd::Pause
                                });
                                ui.ctx().request_repaint();
                            }
                            ui.allocate_ui_with_layout(
                                Vec2::new(metrics.time_w, 28.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(time)
                                                .size(crate::ui::tokens::font_px(11.5))
                                                .color(dark::TEXT_2),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(metrics.timeline_w, 28.0),
                                Sense::hover(),
                            );
                            let resp = ui
                                .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                                    apply_dark_visuals(ui);
                                    ui.spacing_mut().slider_width = metrics.timeline_w;
                                    ui.add(
                                        egui::Slider::new(&mut slider_val, 0.0..=dur)
                                            .show_value(false)
                                            .custom_formatter(|x, _| format_ts(x))
                                            .custom_parser(|s| s.parse().ok()),
                                    )
                                })
                                .inner;
                            if resp.dragged() {
                                self.video_scrub = Some(slider_val);
                            } else if resp.drag_stopped() {
                                self.video_scrub = None;
                                let _ = self.video_cmd_tx.send(VideoCmd::Seek(slider_val));
                                if let Some(v) = &mut self.video {
                                    v.pos_ms = slider_val;
                                }
                                ui.ctx().request_repaint();
                            }
                            if Self::dark_button_sized(
                                ui,
                                if muted {
                                    crate::i18n::t("取消静音")
                                } else {
                                    crate::i18n::t("静音")
                                },
                                crate::i18n::t("静音"),
                                muted,
                                Vec2::new(metrics.mute_w, 28.0),
                            )
                            .clicked()
                            {
                                let new_muted = {
                                    let v = self.video.as_mut().unwrap();
                                    v.muted = !v.muted;
                                    v.muted
                                };
                                let _ = self.video_cmd_tx.send(VideoCmd::SetMuted(new_muted));
                                self.settings.video_muted = new_muted;
                                self.settings_dirty = true;
                            }
                            let (vol_rect, _) = ui.allocate_exact_size(
                                Vec2::new(metrics.volume_w, 28.0),
                                Sense::hover(),
                            );
                            let vol_resp = ui
                                .scope_builder(egui::UiBuilder::new().max_rect(vol_rect), |ui| {
                                    apply_dark_visuals(ui);
                                    ui.spacing_mut().slider_width = metrics.volume_w;
                                    ui.add(
                                        egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false),
                                    )
                                })
                                .inner
                                .on_hover_text(crate::i18n::t("音量"));
                            if vol_resp.changed() {
                                if let Some(v) = &mut self.video {
                                    v.volume = volume;
                                }
                                let _ = self.video_cmd_tx.send(VideoCmd::SetVolume(volume));
                                self.settings.video_volume = volume;
                                self.settings_dirty = true;
                            }
                        });
                    });
                });

            let avail = ui.available_rect_before_wrap();
            let resp = ui.allocate_rect(avail, Sense::click_and_drag());
            ui.painter_at(avail).rect_filled(avail, 0.0, dark::CANVAS);
            self.canvas_pan_zoom(ui, &resp, avail);
            self.draw_canvas_tex(ui, avail, tex_id, frame_w, frame_h);
        }
    }

    pub(crate) fn media_files(&self) -> Vec<PathBuf> {
        self.view_files
            .iter()
            .filter(|f| !self.view_dirs.contains(*f) && is_media_ext(f))
            .cloned()
            .collect()
    }

    pub(crate) fn viewer_index(&self, path: &Path) -> (usize, usize) {
        let media = self.media_files();
        let idx = media.iter().position(|p| p == path).unwrap_or(0);
        (idx, media.len())
    }

    pub(crate) fn close_viewer(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            self.fullscreen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        self.reset_gif();
        self.reset_video();
        self.full = None;
        self.full_pending.clear();
        self.tile_tx.close();
        self.view_image = None;
        self.slideshow_last = None;
        self.slideshow_bag.clear();
        self.slideshow_fade_start = None;
        self.magnifier_pos = None;
        self.region_drag = None;
        self.region_pan_suppressed = false;
        self.crop_mode = None;
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
    }

    pub(crate) fn draw_slideshow_fade(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(start) = self.slideshow_fade_start else {
            return;
        };
        let elapsed = start.elapsed().as_millis() as u64;
        let alpha = crate::model::fade_overlay_alpha(elapsed);
        if alpha == 0 || elapsed >= crate::model::SLIDE_FADE_MS {
            self.slideshow_fade_start = None;
            return;
        }
        let rect = ui.max_rect();
        let canvas = dark::CANVAS;
        ui.painter().rect_filled(
            rect,
            0.0,
            Color32::from_rgba_unmultiplied(canvas.r(), canvas.g(), canvas.b(), alpha),
        );
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    pub(crate) fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.fullscreen = !self.fullscreen;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
    }

    pub(crate) fn dark_button_sized(
        ui: &mut egui::Ui,
        text: impl Into<String>,
        tip: impl Into<String>,
        active: bool,
        min_size: Vec2,
    ) -> egui::Response {
        let text = text.into();
        let tip = tip.into();
        let resp = ui
            .scope(|ui| {
                apply_dark_visuals(ui);
                let mut button = egui::Button::new(
                    egui::RichText::new(text)
                        .color(if active { Color32::WHITE } else { dark::TEXT })
                        .size(crate::ui::tokens::font_px(12.0)),
                )
                .min_size(min_size)
                .corner_radius(8);
                if active {
                    button = button
                        .fill(dark::SELECTION_BG)
                        .stroke(egui::Stroke::new(1.0, dark::ACCENT));
                }
                ui.add(button)
            })
            .inner;
        if resp.has_focus() {
            ui.painter().rect_stroke(
                resp.rect.expand(1.5),
                9.0,
                egui::Stroke::new(1.5, dark::ACCENT_TEXT),
                egui::StrokeKind::Outside,
            );
        }
        resp.on_hover_text(tip)
    }

    pub(crate) fn dark_button(
        ui: &mut egui::Ui,
        text: impl Into<String>,
        tip: impl Into<String>,
    ) -> egui::Response {
        Self::dark_button_sized(ui, text, tip, false, Vec2::new(0.0, 28.0))
    }

    pub(crate) fn dark_toggle_button(
        ui: &mut egui::Ui,
        text: impl Into<String>,
        tip: impl Into<String>,
        active: bool,
    ) -> egui::Response {
        Self::dark_button_sized(ui, text, tip, active, Vec2::new(0.0, 28.0))
    }

    fn viewer_export_actions(&mut self, ui: &mut egui::Ui) {
        if ui.button(crate::i18n::t("另存为… (S)")).clicked() {
            let ctx = ui.ctx().clone();
            self.open_export_save_dialog(&ctx);
            ui.close();
        }
        if ui.button(crate::i18n::t("调整尺寸…")).clicked() {
            let ctx = ui.ctx().clone();
            self.open_export_resize_dialog(&ctx);
            ui.close();
        }
        if ui.button(crate::i18n::t("裁剪… (X)")).clicked() {
            let ctx = ui.ctx().clone();
            self.enter_crop_mode(&ctx);
            ui.close();
        }
    }

    pub(crate) fn enter_crop_mode(&mut self, _ctx: &egui::Context) {
        let Some(path) = self.view_image.clone() else {
            return;
        };
        let exportable = crate::export::is_exportable_source(&path);
        let loaded = self.full.as_ref().is_some_and(|doc| doc.path == path);
        match crop_entry_error(exportable, loaded) {
            Some(CropEntryError::Unsupported) => {
                self.toast = Some((crate::i18n::t("仅支持本地静态图片"), Instant::now()));
                return;
            }
            Some(CropEntryError::Loading) => {
                self.toast = Some((crate::i18n::t("图片仍在加载，请稍候"), Instant::now()));
                return;
            }
            None => {}
        }
        self.magnifier_pos = None;
        self.region_drag = None;
        self.region_pan_suppressed = false;
        self.crop_mode = Some(CropModeState::default());
    }

    pub(crate) fn open_export_from_crop(&mut self, _ctx: &egui::Context) {
        let Some(rect) = self.crop_mode.as_ref().and_then(|mode| mode.rect) else {
            self.toast = Some((crate::i18n::t("请先选择裁剪区域"), Instant::now()));
            return;
        };
        let Some(path) = self.view_image.clone() else {
            return;
        };
        let dims = self
            .full
            .as_ref()
            .filter(|d| d.path == path)
            .map(|d| (d.width as u32, d.height as u32));
        let format = ExportFormat::from_path(&path).unwrap_or(ExportFormat::Png);
        let transform = TransformSpec {
            rotation: self.rotation % 4,
            flip_h: self.flip_h,
            flip_v: self.flip_v,
        };
        let mut dialog = ExportDialog::new_save_as(path, transform, format, dims);
        dialog.set_crop(Some(rect));
        self.export_dialog = Some(dialog);
        self.crop_mode = None;
    }

    fn viewer_secondary_actions(&mut self, ui: &mut egui::Ui, slideshow: bool) {
        if !crop_allows_transform_controls(self.crop_mode.is_some()) {
            return;
        }
        self.viewer_export_actions(ui);
        ui.separator();
        if ui
            .button(crate::i18n::t("旋转"))
            .on_hover_text(crate::i18n::t("顺时针旋转 (R)"))
            .clicked()
        {
            self.rotation = (self.rotation + 1) % 4;
            ui.close();
        }
        if ui
            .button(crate::i18n::t("翻转"))
            .on_hover_text(crate::i18n::t("水平翻转 (H)"))
            .clicked()
        {
            self.flip_h = !self.flip_h;
            ui.close();
        }
        if ui
            .button(if slideshow {
                crate::i18n::t("暂停")
            } else {
                crate::i18n::t("幻灯片")
            })
            .on_hover_text(crate::i18n::t("幻灯片 (空格)"))
            .clicked()
        {
            self.toggle_slideshow();
            ui.close();
        }
        if ui
            .selectable_label(self.show_info, crate::i18n::t("信息"))
            .on_hover_text(crate::i18n::t("EXIF / 文件信息 (I)"))
            .clicked()
        {
            self.show_info = !self.show_info;
            ui.close();
        }
    }

    pub(crate) fn viewer_controls(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.view_image.clone() else {
            return;
        };
        let ctx = ui.ctx().clone();
        let (w, h) = if let Some(doc) = &self.full
            && doc.path == path
        {
            (doc.width, doc.height)
        } else if is_video_ext(&path) {
            self.video
                .as_ref()
                .map(|v| (v.width as usize, v.height as usize))
                .unwrap_or((0, 0))
        } else if is_gif(&path) {
            self.gif
                .as_ref()
                .and_then(|g| g.tex.as_ref())
                .map(|t| {
                    let r = t.resolution();
                    (r[0], r[1])
                })
                .unwrap_or((0, 0))
        } else {
            (0, 0)
        };
        let (idx, total) = self.viewer_index(&path);
        let fname = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let slideshow = self.slideshow_last.is_some();
        let zoom_pct = self.last_fit * self.zoom;
        let gif_frames = if is_gif(&path) {
            self.gif.as_ref().map(|g| g.frames.len()).filter(|n| *n > 0)
        } else {
            None
        };
        let font_scale = crate::ui::tokens::font_scale();
        let layout = viewer_toolbar_layout(ui.available_width() / font_scale);
        let filename_width = layout.max_filename_width * font_scale;
        ui.scope(|ui| {
            apply_dark_visuals(ui);
            ui.horizontal(|ui| {
                if Self::dark_button(ui, crate::i18n::t("返回"), crate::i18n::t("返回图库 (Esc)"))
                    .clicked()
                {
                    self.close_viewer(&ctx);
                }
                ui.separator();
                if Self::dark_button(ui, "<", crate::i18n::t("上一张 (←)")).clicked() {
                    self.next_image(-1);
                }
                if Self::dark_button(ui, ">", crate::i18n::t("下一张 (→)")).clicked() {
                    self.next_image(1);
                }
                let shown =
                    crate::elide_text(&fname, filename_width, crate::ui::tokens::font_px(14.0));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(shown)
                            .color(dark::TEXT)
                            .size(crate::ui::tokens::font_px(14.0))
                            .strong(),
                    )
                    .truncate(),
                )
                .on_hover_text(fname.clone());
                ui.label(
                    egui::RichText::new(format!("{} / {}", idx + 1, total))
                        .color(dark::TEXT_2)
                        .size(crate::ui::tokens::font_px(12.0)),
                );
                if layout.show_dimensions {
                    if w > 0 && h > 0 {
                        ui.label(
                            egui::RichText::new(format!("{} × {}", w, h))
                                .color(dark::TEXT_2)
                                .size(crate::ui::tokens::font_px(12.0)),
                        );
                    }
                    if let Some(n) = gif_frames {
                        ui.label(
                            egui::RichText::new(crate::i18n::tf("GIF {} 帧", &[&n.to_string()]))
                                .color(dark::TEXT_2)
                                .size(crate::ui::tokens::font_px(12.0)),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if layout.compact {
                        if self.crop_mode.is_none() {
                            let menu_resp = ui
                                .scope(|ui| {
                                    apply_dark_visuals(ui);
                                    ui.menu_button(
                                        egui::RichText::new(crate::i18n::t("更多…"))
                                            .color(dark::TEXT)
                                            .size(crate::ui::tokens::font_px(12.0)),
                                        |ui| {
                                            self.viewer_secondary_actions(ui, slideshow);
                                        },
                                    )
                                    .response
                                })
                                .inner;
                            menu_resp.on_hover_text(crate::i18n::t("更多选项"));
                        }
                        if Self::dark_button(ui, "1:1", crate::i18n::t("原始像素 (1)")).clicked()
                        {
                            self.zoom = 1.0 / self.last_fit.max(0.001);
                            self.pan = Vec2::ZERO;
                        }
                        if Self::dark_button(
                            ui,
                            crate::i18n::t("适应"),
                            crate::i18n::t("适应窗口 (0)"),
                        )
                        .clicked()
                        {
                            self.zoom = 1.0;
                            self.pan = Vec2::ZERO;
                        }
                        if Self::dark_button(ui, "+", crate::i18n::t("放大 (+)")).clicked() {
                            self.zoom *= 1.25;
                        }
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", zoom_pct * 100.0))
                                .color(dark::TEXT)
                                .size(crate::ui::tokens::font_px(12.0)),
                        );
                        if Self::dark_button(ui, "−", crate::i18n::t("缩小 (-)")).clicked() {
                            self.zoom /= 1.25;
                        }
                        ui.separator();
                    } else {
                        if Self::dark_toggle_button(
                            ui,
                            crate::i18n::t("信息"),
                            crate::i18n::t("EXIF / 文件信息 (I)"),
                            self.show_info,
                        )
                        .clicked()
                        {
                            self.show_info = !self.show_info;
                        }
                        if self.crop_mode.is_none() {
                            ui.menu_button(crate::i18n::t("导出"), |ui| {
                                self.viewer_export_actions(ui);
                            });
                            if Self::dark_toggle_button(
                                ui,
                                if slideshow {
                                    crate::i18n::t("暂停")
                                } else {
                                    crate::i18n::t("幻灯片")
                                },
                                crate::i18n::t("幻灯片 (空格)"),
                                slideshow,
                            )
                            .clicked()
                            {
                                self.toggle_slideshow();
                            }
                            if Self::dark_button(
                                ui,
                                crate::i18n::t("翻转"),
                                crate::i18n::t("水平翻转 (H)"),
                            )
                            .clicked()
                            {
                                self.flip_h = !self.flip_h;
                            }
                            if Self::dark_button(
                                ui,
                                crate::i18n::t("旋转"),
                                crate::i18n::t("顺时针旋转 (R)"),
                            )
                            .clicked()
                            {
                                self.rotation = (self.rotation + 1) % 4;
                            }
                        }
                        if Self::dark_button(ui, "1:1", crate::i18n::t("原始像素 (1)")).clicked()
                        {
                            self.zoom = 1.0 / self.last_fit.max(0.001);
                            self.pan = Vec2::ZERO;
                        }
                        if Self::dark_button(
                            ui,
                            crate::i18n::t("适应"),
                            crate::i18n::t("适应窗口 (0)"),
                        )
                        .clicked()
                        {
                            self.zoom = 1.0;
                            self.pan = Vec2::ZERO;
                        }
                        if Self::dark_button(ui, "+", crate::i18n::t("放大 (+)")).clicked() {
                            self.zoom *= 1.25;
                        }
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", zoom_pct * 100.0))
                                .color(dark::TEXT)
                                .size(crate::ui::tokens::font_px(12.0)),
                        );
                        if Self::dark_button(ui, "−", crate::i18n::t("缩小 (-)")).clicked() {
                            self.zoom /= 1.25;
                        }
                        ui.separator();
                    }
                });
            });
        });
    }

    pub(crate) fn viewer_info(&mut self, ctx: &egui::Context, path: &Path) {
        let meta_info = self.file_meta(path, ctx);
        let meta = meta_info.dims;
        let size = meta_info.size;
        let exif_text = meta_info.exif;
        let extra_hint = meta_info.hint;
        let histogram = self
            .full
            .as_ref()
            .filter(|doc| doc.path == path)
            .map(|doc| doc.histogram.clone());
        let top = if self.settings.filmstrip {
            STRIP_HEIGHT + 16.0
        } else {
            16.0
        };
        let max_w = (ctx.content_rect().width() - 40.0).min(320.0);
        egui::Area::new(egui::Id::unique("viewer_info"))
            .anchor(Align2::LEFT_TOP, egui::vec2(20.0, top))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(max_w);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            egui::RichText::new(
                                path.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string(),
                            )
                            .color(dark::TEXT)
                            .strong(),
                        );
                        let mut summary: Vec<String> = Vec::new();
                        if let Some((w, h)) = meta {
                            summary.push(format!("{} × {} px", w, h));
                        }
                        if let Some(sz) = size {
                            summary.push(format!("{:.1} KB", sz as f64 / 1024.0));
                        }
                        if !summary.is_empty() {
                            ui.label(
                                egui::RichText::new(summary.join("  ·  "))
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(12.0)),
                            );
                        }
                        if let Some(exif) = exif_text {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(exif)
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(12.0)),
                            );
                        }
                        if let Some(hint) = extra_hint {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(hint)
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(12.0)),
                            );
                        }
                        if let Some(hist) = &histogram {
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(crate::i18n::t("直方图"))
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(11.0)),
                            );
                            histogram_widget(ui, hist);
                        }
                    });
            });
    }

    pub(crate) fn single_view(&mut self, ui: &mut egui::Ui, path: &Path) {
        let ctx = ui.ctx().clone();
        let show_caption =
            self.fullscreen && self.settings.fullscreen_info_overlay && !self.show_info;
        if is_video_ext(path) {
            self.play_video(ui, path);
            if show_caption {
                self.viewer_fullscreen_caption(&ctx, path);
            }
            if self.show_info {
                self.viewer_info(&ctx, path);
            }
            return;
        }
        if is_gif(path) {
            self.play_gif(ui, path);
            if show_caption {
                self.viewer_fullscreen_caption(&ctx, path);
            }
            if self.show_info {
                self.viewer_info(&ctx, path);
            }
            return;
        }
        self.ensure_full_requested(ui, path);

        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        let painter = ui.painter_at(avail);
        painter.rect_filled(avail, 0.0, dark::CANVAS);
        let geom = self.full.as_ref().filter(|d| d.path == path).map(|d| {
            viewer_geometry(
                avail,
                d.width,
                d.height,
                self.rotation,
                self.zoom,
                self.pan,
                24.0,
            )
        });
        if let Some(g) = geom {
            self.last_fit = g.fit_scale;
        }
        if self.crop_mode.is_some() {
            if let Some(geom) = geom {
                self.handle_crop_pointer(&ctx, &resp, avail, geom);
            }
        } else {
            self.handle_single_view_pointer(&ctx, &resp, avail, geom);
        }
        self.draw_single_view(ui, &ctx, &painter, avail, path);
        if let Some(geom) = geom {
            if self.crop_mode.is_some() {
                self.draw_crop_overlay(&painter, geom);
            } else {
                self.draw_region_zoom_overlay(&painter, geom);
                self.draw_magnifier(ui, &painter, geom, avail, path);
            }
        }
        if self.crop_mode.is_some()
            && let Some(geom) = geom
        {
            self.viewer_crop_controls(ui, &ctx, geom);
        }
        if show_caption {
            self.viewer_fullscreen_caption(&ctx, path);
        }
        if self.show_info {
            self.viewer_info(&ctx, path);
        }
    }

    pub(crate) fn viewer_fullscreen_caption(&mut self, ctx: &egui::Context, path: &Path) {
        let meta = self.file_meta(path, ctx);
        let (idx, total) = self.viewer_index(path);
        let lines = fullscreen_caption_lines(path, idx, total, &meta);
        let max_w = (ctx.content_rect().width() - 40.0).clamp(200.0, 460.0);
        let fname = crate::elide_text(&lines[0], max_w - 20.0, crate::ui::tokens::font_px(13.0));
        let panel = dark::PANEL;
        egui::Area::new(egui::Id::unique("viewer_fullscreen_caption"))
            .anchor(Align2::LEFT_BOTTOM, egui::vec2(20.0, -66.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(Color32::from_rgba_unmultiplied(
                        panel.r(),
                        panel.g(),
                        panel.b(),
                        215,
                    ))
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_max_width(max_w);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            egui::RichText::new(fname)
                                .color(dark::TEXT)
                                .strong()
                                .size(crate::ui::tokens::font_px(13.0)),
                        );
                        if let Some(summary) = lines.get(1) {
                            ui.label(
                                egui::RichText::new(summary)
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(12.0)),
                            );
                        }
                        if let Some(exif) = lines.get(2) {
                            ui.label(
                                egui::RichText::new(exif)
                                    .color(dark::TEXT_2)
                                    .size(crate::ui::tokens::font_px(11.0)),
                            );
                        }
                    });
            });
    }

    fn ensure_full_requested(&mut self, ui: &mut egui::Ui, path: &Path) {
        let needs_full = self.full.as_ref().map(|d| d.path != path).unwrap_or(true);
        if needs_full
            && !self.full_pending.contains_key(path)
            && !self.full_failed.contains_key(path)
        {
            let id = self.next_id();
            self.full_pending.insert(path.to_path_buf(), id);
            self.tile_tx.open(path, id);
            ui.ctx().request_repaint();
        }
    }

    fn handle_single_view_pointer(
        &mut self,
        ctx: &egui::Context,
        resp: &egui::Response,
        avail: egui::Rect,
        geom: Option<ViewerGeometry>,
    ) {
        if resp.hovered() {
            let zoom_modifier = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            let scroll = ctx.input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                d
            });
            if scroll != 0.0 {
                self.magnifier_pos = None;
                self.region_pan_suppressed = self.region_drag.is_some();
                self.region_drag = None;
                let anchor = ctx
                    .input(|i| i.pointer.hover_pos())
                    .unwrap_or(avail.center());
                match canvas_wheel_action(
                    self.settings.wheel_mode,
                    zoom_modifier,
                    scroll,
                    &mut self.wheel_nav_accum,
                ) {
                    CanvasWheelAction::Navigate(steps) => {
                        if steps != 0 {
                            self.next_image(-steps);
                        }
                    }
                    CanvasWheelAction::Zoom(factor) => {
                        dbg_info!("viewer wheel scroll={:.3} zoom={:.4}", scroll, self.zoom);
                        self.apply_zoom_factor(anchor, avail, factor);
                    }
                }
            }
        }
        let ctrl = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let press_origin = ctx.input(|i| i.pointer.press_origin());
        if let Some(geom) = geom {
            if resp.drag_started()
                && ctrl
                && let Some(p) = drag_start_point(press_origin, pointer)
            {
                let p = clamp_point(p, geom.image_rect);
                self.region_drag = Some((p, p));
                self.region_pan_suppressed = false;
                self.magnifier_pos = None;
            }
            if resp.dragged()
                && let Some((start, _)) = self.region_drag
                && let Some(p) = pointer
            {
                let p = clamp_point(p, geom.image_rect);
                self.region_drag = Some((start, p));
            }
            let had_region = self.region_drag.is_some();
            if !ctrl && had_region {
                self.region_drag = None;
                self.region_pan_suppressed = true;
            }
            if resp.drag_stopped() {
                if region_zoom_commit_allowed(ctrl, had_region, true)
                    && let Some((start, end)) = self.region_drag.take()
                {
                    let selection = egui::Rect::from_two_pos(start, end);
                    if let Some((zoom, pan)) = region_zoom_target(
                        self.zoom,
                        self.pan,
                        avail,
                        geom.image_rect,
                        (geom.display_w, geom.display_h),
                        selection,
                    ) {
                        self.zoom = zoom;
                        self.pan = pan;
                        self.wheel_nav_accum = 0.0;
                        self.magnifier_pos = None;
                    }
                }
                self.region_pan_suppressed = false;
            }
            let fits = geom.image_rect.left() >= avail.left() - 0.5
                && geom.image_rect.right() <= avail.right() + 0.5
                && geom.image_rect.top() >= avail.top() - 0.5
                && geom.image_rect.bottom() <= avail.bottom() + 0.5;
            let primary_down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
            let pressed_on_canvas = resp.is_pointer_button_down_on();
            let pointer_in_canvas = pointer.is_some_and(|p| avail.contains(p));
            if magnifier_should_show(
                ctrl,
                fits,
                primary_down && pressed_on_canvas,
                pointer_in_canvas,
            ) {
                self.magnifier_pos = pointer;
            } else {
                self.magnifier_pos = None;
            }
        } else {
            self.region_drag = None;
            self.region_pan_suppressed = false;
            self.magnifier_pos = None;
        }
        if viewer_pan_allowed(
            resp.dragged(),
            self.region_drag.is_some(),
            self.region_pan_suppressed,
            self.magnifier_pos.is_some(),
            ctrl,
        ) {
            self.pan += resp.drag_delta();
        }
        if resp.double_clicked() {
            dbg_info!("viewer double click zoom={:.4}", self.zoom);
            if (self.zoom - 1.0).abs() < 0.01 && self.pan.length_sq() < 1.0 {
                self.zoom = 1.0 / self.last_fit.max(0.001);
            } else {
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
            }
            self.pan = Vec2::ZERO;
            self.magnifier_pos = None;
            self.region_drag = None;
            self.region_pan_suppressed = false;
        }
    }

    fn handle_crop_pointer(
        &mut self,
        ctx: &egui::Context,
        resp: &egui::Response,
        avail: egui::Rect,
        geom: ViewerGeometry,
    ) {
        if resp.hovered() {
            let zoom_modifier = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            let scroll = ctx.input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                d
            });
            if scroll != 0.0 {
                let anchor = ctx
                    .input(|i| i.pointer.hover_pos())
                    .unwrap_or(avail.center());
                match canvas_wheel_action(
                    self.settings.wheel_mode,
                    zoom_modifier,
                    scroll,
                    &mut self.wheel_nav_accum,
                ) {
                    CanvasWheelAction::Navigate(_) => {}
                    CanvasWheelAction::Zoom(factor) => {
                        self.apply_zoom_factor(anchor, avail, factor);
                    }
                }
            }
        }
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let press_origin = ctx.input(|i| i.pointer.press_origin());
        let Some(mode) = self.crop_mode.as_mut() else {
            return;
        };
        let dw = geom.display_w.round().max(1.0) as u32;
        let dh = geom.display_h.round().max(1.0) as u32;
        if resp.drag_started()
            && let Some(p) = drag_start_point(press_origin, pointer)
        {
            let p = clamp_point(p, geom.image_rect);
            mode.drag_start = Some(p);
            mode.drag_current = Some(p);
        }
        if resp.dragged()
            && mode.drag_start.is_some()
            && let Some(p) = pointer
        {
            mode.drag_current = Some(clamp_point(p, geom.image_rect));
        }
        if resp.drag_stopped()
            && let (Some(start), Some(end)) = (mode.drag_start.take(), mode.drag_current.take())
        {
            let screen = egui::Rect::from_two_pos(start, end);
            if let Some(crop) =
                crop_from_screen_selection(screen, geom.image_rect, dw, dh, mode.aspect)
            {
                mode.rect = Some(crop);
            }
        }
    }

    fn draw_crop_overlay(&self, painter: &egui::Painter, geom: ViewerGeometry) {
        let Some(mode) = self.crop_mode.as_ref() else {
            return;
        };
        let dw = geom.display_w.round().max(1.0) as u32;
        let dh = geom.display_h.round().max(1.0) as u32;
        let image = geom.image_rect;
        let (sel, crop) = if let (Some(start), Some(end)) = (mode.drag_start, mode.drag_current) {
            let raw = egui::Rect::from_two_pos(clamp_point(start, image), clamp_point(end, image));
            let Some(crop) = crop_from_screen_selection(raw, image, dw, dh, mode.aspect) else {
                return;
            };
            (crop_rect_to_screen(crop, image, dw, dh), crop)
        } else if let Some(rect) = mode.rect {
            (crop_rect_to_screen(rect, image, dw, dh), rect)
        } else {
            return;
        };
        let x0 = sel.min.x.clamp(image.min.x, image.max.x);
        let x1 = sel.max.x.clamp(image.min.x, image.max.x);
        let y0 = sel.min.y.clamp(image.min.y, image.max.y);
        let y1 = sel.max.y.clamp(image.min.y, image.max.y);
        if x1 - x0 < 1.0 || y1 - y0 < 1.0 {
            return;
        }
        let sel = egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
        let shade = Color32::from_black_alpha(120);
        painter.rect_filled(
            egui::Rect::from_min_max(image.min, egui::pos2(image.max.x, y0)),
            0.0,
            shade,
        );
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(image.min.x, y1), image.max),
            0.0,
            shade,
        );
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(image.min.x, y0), egui::pos2(x0, y1)),
            0.0,
            shade,
        );
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(x1, y0), egui::pos2(image.max.x, y1)),
            0.0,
            shade,
        );
        painter.rect_stroke(
            sel,
            0.0,
            egui::Stroke::new(2.0, dark::ACCENT_TEXT),
            egui::StrokeKind::Inside,
        );
        let label = crate::i18n::tf("{} × {} px", &[&crop.w.to_string(), &crop.h.to_string()]);
        let pos = egui::pos2(sel.min.x + 6.0, sel.min.y + 6.0);
        let bg = egui::Rect::from_min_size(
            pos - egui::vec2(4.0, 2.0),
            egui::vec2(label.chars().count() as f32 * 7.0 + 12.0, 20.0),
        );
        painter.rect_filled(bg, 4.0, Color32::from_black_alpha(160));
        painter.text(
            pos,
            Align2::LEFT_TOP,
            label,
            FontId::proportional(crate::ui::tokens::font_px(12.0)),
            dark::TEXT,
        );
    }

    fn viewer_crop_controls(
        &mut self,
        _ui: &mut egui::Ui,
        ctx: &egui::Context,
        geom: ViewerGeometry,
    ) {
        let Some(mode) = self.crop_mode.as_ref() else {
            return;
        };
        let mut aspect = mode.aspect;
        let rect = mode.rect;
        let mut apply_aspect = false;
        let mut open_export = false;
        let mut cancel = false;
        let dw = geom.display_w.round().max(1.0) as u32;
        let dh = geom.display_h.round().max(1.0) as u32;
        let filmstrip = self.settings.filmstrip;
        egui::Area::new(egui::Id::unique("viewer_crop_bar"))
            .anchor(
                Align2::CENTER_TOP,
                egui::vec2(0.0, if filmstrip { STRIP_HEIGHT + 14.0 } else { 18.0 }),
            )
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                apply_dark_visuals(ui);
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (label, a) in [
                                (crate::i18n::t("自由"), CropAspect::Free),
                                ("1:1".to_string(), CropAspect::Square),
                                ("4:3".to_string(), CropAspect::Ratio4x3),
                                ("3:2".to_string(), CropAspect::Ratio3x2),
                                ("16:9".to_string(), CropAspect::Ratio16x9),
                            ] {
                                if ui.selectable_label(aspect == a, label).clicked() {
                                    aspect = a;
                                    apply_aspect = true;
                                }
                            }
                            ui.separator();
                            if ui
                                .add_enabled(
                                    rect.is_some(),
                                    egui::Button::new(crate::i18n::t("裁剪并保存…")),
                                )
                                .clicked()
                            {
                                open_export = true;
                            }
                            if ui.button(crate::i18n::t("取消 (Esc)")).clicked() {
                                cancel = true;
                            }
                        });
                    });
            });
        if let Some(mode) = self.crop_mode.as_mut()
            && (aspect != mode.aspect || apply_aspect)
        {
            mode.aspect = aspect;
            if let Some(r) = mode.rect {
                mode.rect = Some(apply_crop_aspect(r, aspect, dw, dh));
            }
        }
        if cancel {
            self.crop_mode = None;
        }
        if open_export {
            self.open_export_from_crop(ctx);
        }
    }

    fn draw_region_zoom_overlay(&self, painter: &egui::Painter, geom: ViewerGeometry) {
        let Some((start, end)) = self.region_drag else {
            return;
        };
        let rect = egui::Rect::from_two_pos(
            clamp_point(start, geom.image_rect),
            clamp_point(end, geom.image_rect),
        );
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }
        painter.rect_filled(
            rect,
            0.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
        );
        painter.rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(2.0, dark::ACCENT_TEXT),
            egui::StrokeKind::Inside,
        );
    }

    fn draw_magnifier(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        geom: ViewerGeometry,
        avail: egui::Rect,
        path: &Path,
    ) {
        let Some(pointer) = self.magnifier_pos else {
            return;
        };
        let fits = geom.image_rect.left() >= avail.left() - 0.5
            && geom.image_rect.right() <= avail.right() + 0.5
            && geom.image_rect.top() >= avail.top() - 0.5
            && geom.image_rect.bottom() <= avail.bottom() + 0.5;
        if !fits {
            return;
        }
        let Some(doc) = self.full.as_ref().filter(|d| d.path == path) else {
            return;
        };
        let tex = doc.overview.clone();
        let (w, h) = (doc.width, doc.height);
        let loupe_center = clamp_loupe_center(pointer, avail, MAGNIFIER_SIZE);
        let rect = egui::Rect::from_center_size(loupe_center, Vec2::splat(MAGNIFIER_SIZE));
        let image_center = magnifier_image_center(
            pointer,
            geom.image_rect.center(),
            geom.scale,
            MAGNIFIER_SCALE,
        );
        let uv = if self.flip_h || self.flip_v {
            egui::Rect::from_min_max(
                egui::pos2(
                    if self.flip_h { 1.0 } else { 0.0 },
                    if self.flip_v { 1.0 } else { 0.0 },
                ),
                egui::pos2(
                    if self.flip_h { 0.0 } else { 1.0 },
                    if self.flip_v { 0.0 } else { 1.0 },
                ),
            )
        } else {
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
        };
        let angle = self.rotation as f32 * std::f32::consts::FRAC_PI_2;
        let image_size = Vec2::new(w as f32 * MAGNIFIER_SCALE, h as f32 * MAGNIFIER_SCALE);
        let image_rect = egui::Rect::from_center_size(image_center, image_size);
        painter.rect_filled(rect.expand(2.0), 16.0, Color32::from_black_alpha(140));
        painter.rect_filled(rect, 12.0, dark::PANEL);
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.set_clip_rect(rect);
            egui::Image::new(egui::load::SizedTexture::new(tex.id(), image_size))
                .uv(uv)
                .rotate(angle, Vec2::splat(0.5))
                .paint_at(ui, image_rect);
        });
        painter.rect_stroke(
            rect,
            12.0,
            egui::Stroke::new(2.0, dark::ACCENT_TEXT),
            egui::StrokeKind::Inside,
        );
    }

    fn draw_single_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        painter: &egui::Painter,
        avail: egui::Rect,
        path: &Path,
    ) {
        if self.full.as_ref().is_some_and(|d| d.path == path) {
            self.draw_full_image(ui, ctx, avail, path);
        } else if self.full_failed.contains_key(path) {
            self.draw_failed_image(ui, ctx, painter, avail, path);
        } else {
            painter.text(
                avail.center(),
                Align2::CENTER_CENTER,
                crate::i18n::t("\u{6b63}\u{5728}\u{52a0}\u{8f7d}\u{2026}"),
                FontId::proportional(crate::ui::tokens::font_px(15.0)),
                dark::TEXT_2,
            );
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    fn draw_full_image(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        avail: egui::Rect,
        path: &Path,
    ) {
        let loaded = self.full.as_ref().filter(|d| d.path == path).map(|d| {
            (
                d.request_id,
                d.overview.clone(),
                d.width,
                d.height,
                d.overview_scale,
                d.tiled,
                d.tiles
                    .iter()
                    .map(|(k, v)| (*k, v.clone()))
                    .collect::<Vec<_>>(),
                d.tile_pending.clone(),
            )
        });
        let Some((
            doc_request_id,
            overview_tex,
            w,
            h,
            overview_scale,
            tiled,
            cached_tiles,
            tile_pending,
        )) = loaded
        else {
            return;
        };
        let rot_swap = self.rotation % 2 == 1;
        let (ew, eh) = if rot_swap {
            (h as f32, w as f32)
        } else {
            (w as f32, h as f32)
        };
        let pad = 24.0;
        let base = ((avail.width() - pad * 2.0) / ew)
            .min((avail.height() - pad * 2.0) / eh)
            .clamp(0.001, 1.0);
        self.last_fit = base;
        let scale = (base * self.zoom).max(0.001);
        let rw = ew * scale;
        let rh = eh * scale;
        let max_x = ((rw - avail.width()) / 2.0).max(0.0);
        let max_y = ((rh - avail.height()) / 2.0).max(0.0);
        self.pan.x = self.pan.x.clamp(-max_x, max_x);
        self.pan.y = self.pan.y.clamp(-max_y, max_y);
        let center = avail.center() + self.pan;
        let size = Vec2::new(w as f32 * scale, h as f32 * scale);
        let img_rect = egui::Rect::from_center_size(center, size);
        let uv = if self.flip_h || self.flip_v {
            egui::Rect::from_min_max(
                egui::pos2(
                    if self.flip_h { 1.0 } else { 0.0 },
                    if self.flip_v { 1.0 } else { 0.0 },
                ),
                egui::pos2(
                    if self.flip_h { 0.0 } else { 1.0 },
                    if self.flip_v { 0.0 } else { 1.0 },
                ),
            )
        } else {
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
        };
        let angle = self.rotation as f32 * std::f32::consts::FRAC_PI_2;
        egui::Image::new(egui::load::SizedTexture::new(overview_tex.id(), size))
            .uv(uv)
            .rotate(angle, Vec2::splat(0.5))
            .paint_at(ui, img_rect);

        if tiled && scale > overview_scale * 1.15 {
            let view = SingleViewTiles {
                path,
                doc_request_id,
                avail,
                center,
                scale,
                rot_swap,
                angle,
                width: w,
                height: h,
                cached: &cached_tiles,
                pending: &tile_pending,
            };
            self.draw_image_tiles(ui, ctx, &view);
        }
    }

    fn draw_image_tiles(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        view: &SingleViewTiles<'_>,
    ) {
        let (cols, rows) = tile_count(view.width, view.height);
        let mut to_request: Vec<((u32, u32), f32)> = Vec::new();
        let hit_rect = view.avail.expand(32.0);
        for row in 0..rows {
            for col in 0..cols {
                let key = (col, row);
                let (x0, y0, x1, y1) = tile_bounds(col, row, view.width, view.height);
                let tw = (x1 - x0) as f32 * view.scale;
                let th = (y1 - y0) as f32 * view.scale;
                let ox = ((x0 + x1) as f32 * 0.5 - view.width as f32 * 0.5) * view.scale;
                let oy = ((y0 + y1) as f32 * 0.5 - view.height as f32 * 0.5) * view.scale;
                let (rx, ry) = tile_offset(ox, oy, self.flip_h, self.flip_v, self.rotation);
                let tile_center = view.center + Vec2::new(rx, ry);
                // Culling uses the rotated on-screen extents; painting uses the
                // unrotated tile rect because egui rotates the texture in-place.
                let (half_w, half_h) = if view.rot_swap {
                    (th * 0.5, tw * 0.5)
                } else {
                    (tw * 0.5, th * 0.5)
                };
                let cull_rect = egui::Rect::from_min_max(
                    tile_center - Vec2::new(half_w, half_h),
                    tile_center + Vec2::new(half_w, half_h),
                );
                if !cull_rect.intersects(hit_rect) {
                    continue;
                }
                let tile_rect = egui::Rect::from_center_size(tile_center, Vec2::new(tw, th));
                if let Some((_, tile_tex)) = view.cached.iter().find(|(k, _)| *k == key) {
                    // The tile texture already contains only this crop; apply
                    // flips in tile-local UV space (full 0..1, reversed if flipped).
                    let tile_uv = egui::Rect::from_min_max(
                        egui::pos2(
                            if self.flip_h { 1.0 } else { 0.0 },
                            if self.flip_v { 1.0 } else { 0.0 },
                        ),
                        egui::pos2(
                            if self.flip_h { 0.0 } else { 1.0 },
                            if self.flip_v { 0.0 } else { 1.0 },
                        ),
                    );
                    egui::Image::new(egui::load::SizedTexture::new(
                        tile_tex.id(),
                        Vec2::new(tw, th),
                    ))
                    .uv(tile_uv)
                    .rotate(view.angle, Vec2::splat(0.5))
                    .paint_at(ui, tile_rect);
                } else if !view.pending.contains(&key) {
                    let dist = (tile_center - view.avail.center()).length_sq();
                    to_request.push((key, dist));
                }
            }
        }
        const MAX_TILE_PENDING: usize = 6;
        to_request.sort_by(|a, b| a.1.total_cmp(&b.1));
        let free_slots = MAX_TILE_PENDING.saturating_sub(view.pending.len());
        let request: Vec<(u32, u32)> = to_request
            .into_iter()
            .take(free_slots)
            .map(|(k, _)| k)
            .collect();
        if !request.is_empty() {
            if let Some(doc) = self.full.as_mut() {
                for (col, row) in request {
                    doc.tile_pending.insert((col, row));
                    self.tile_tx
                        .request_tile(view.path, view.doc_request_id, col, row);
                }
            }
            ctx.request_repaint();
        }
    }

    fn draw_failed_image(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        painter: &egui::Painter,
        avail: egui::Rect,
        path: &Path,
    ) {
        painter.text(
            avail.center() - Vec2::new(0.0, 18.0),
            Align2::CENTER_CENTER,
            crate::i18n::t("\u{65e0}\u{6cd5}\u{89e3}\u{7801}\u{8fd9}\u{5f20}\u{56fe}\u{7247}"),
            FontId::proportional(crate::ui::tokens::font_px(15.0)),
            dark::TEXT_2,
        );
        let btn_rect = egui::Rect::from_center_size(
            avail.center() + Vec2::new(0.0, 14.0),
            Vec2::new(76.0, 28.0),
        );
        let btn = ui.put(
            btn_rect,
            egui::Button::new(
                egui::RichText::new(crate::i18n::t("\u{91cd}\u{8bd5}"))
                    .color(dark::TEXT)
                    .size(crate::ui::tokens::font_px(12.0)),
            )
            .fill(dark::PANEL_2)
            .stroke(egui::Stroke::new(1.0, dark::BORDER))
            .corner_radius(8),
        );
        if btn.clicked() {
            self.full_failed.remove(path);
            self.full = None;
            let id = self.next_id();
            self.full_pending.insert(path.to_path_buf(), id);
            self.tile_tx.open(path, id);
            ctx.request_repaint();
        }
    }

    pub(crate) fn detail_strip(&mut self, ui: &mut egui::Ui) {
        let files = self.media_files();
        egui::Panel::top("strip")
            .exact_size(STRIP_HEIGHT)
            .show_separator_line(false)
            .frame(egui::Frame::default().fill(dark::PANEL))
            .show(ui, |ui| {
                // The filmstrip only scrolls horizontally; let the vertical mouse
                // wheel scroll it too instead of requiring Shift or a trackpad swipe.
                ui.style_mut().always_scroll_the_only_direction = true;
                ui.add_space(6.0);
                let cell_w = 108.0;
                let cell_h = 96.0;
                let cur_idx = self
                    .view_image
                    .as_ref()
                    .and_then(|p| files.iter().position(|f| f == p))
                    .unwrap_or(0);
                let viewport_w = ui.available_width();
                let mut area = egui::ScrollArea::horizontal()
                    .id_salt("strip_scroll")
                    .auto_shrink([false, true]);
                if self.strip_last_image.as_ref() != self.view_image.as_ref() {
                    let off = (cur_idx as f32 * cell_w - viewport_w / 2.0 + cell_w / 2.0).max(0.0);
                    area = area.horizontal_scroll_offset(off);
                    self.strip_last_image = self.view_image.clone();
                }
                area.show_viewport(ui, |ui, viewport| {
                    if files.is_empty() {
                        return;
                    }
                    let total_w = files.len() as f32 * cell_w;
                    let (full_rect, _) =
                        ui.allocate_exact_size(Vec2::new(total_w, cell_h), Sense::hover());
                    let start = ((viewport.min.x / cell_w).floor() as isize).max(0) as usize;
                    let end = (((viewport.max.x / cell_w).ceil() as usize) + 1).min(files.len());
                    let vis: Vec<PathBuf> = files[start..end].to_vec();
                    self.request_thumbs(&vis, ui.ctx());
                    for (i, f) in files.iter().enumerate().take(end).skip(start) {
                        let rect = egui::Rect::from_min_size(
                            full_rect.min + egui::vec2(i as f32 * cell_w, 0.0),
                            Vec2::new(cell_w - 6.0, cell_h),
                        );
                        let is_cur = self.view_image.as_ref() == Some(f);
                        let fname = f
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        let resp = ui
                            .interact(rect, ui.scope_id().with(("strip_item", i)), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(fname.clone());
                        let painter = ui.painter();
                        let fill = if resp.hovered() && !is_cur {
                            dark::HOVER
                        } else {
                            dark::PANEL_2
                        };
                        painter.rect_filled(rect, 6.0, fill);
                        let img_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(4.0, 4.0),
                            Vec2::new(rect.width() - 8.0, 68.0),
                        );
                        if let Some((t, _, _)) = self.thumbs.get(f).cloned() {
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
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                        } else if self.thumb_failed.contains_key(f) {
                            painter.text(
                                img_rect.center(),
                                Align2::CENTER_CENTER,
                                crate::i18n::t("失败"),
                                FontId::proportional(crate::ui::tokens::font_px(11.0)),
                                dark::TEXT_MUTED,
                            );
                        }
                        let short = crate::elide_text(
                            &fname,
                            rect.width() - 2.0,
                            crate::ui::tokens::font_px(10.0),
                        );
                        painter.text(
                            egui::pos2(rect.center().x, rect.bottom() - 5.0),
                            Align2::CENTER_BOTTOM,
                            short,
                            FontId::proportional(crate::ui::tokens::font_px(10.0)),
                            if is_cur { dark::TEXT } else { dark::TEXT_2 },
                        );
                        if is_cur {
                            painter.rect_stroke(
                                rect,
                                6.0,
                                egui::Stroke::new(2.0, dark::ACCENT),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if resp.clicked() {
                            self.open_viewer_manual(f.clone());
                        }
                    }
                });
                ui.add_space(6.0);
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_toolbar_layout_collapses_secondary_and_dims_when_narrow() {
        let wide = viewer_toolbar_layout(1200.0);
        assert!(!wide.compact);
        assert!(wide.show_dimensions);
        assert!(wide.max_filename_width >= 200.0 && wide.max_filename_width <= 280.0);

        assert!(viewer_toolbar_layout(880.0).compact);
        assert!(!viewer_toolbar_layout(900.0).compact);

        let mid = viewer_toolbar_layout(700.0);
        assert!(mid.compact);
        assert!(mid.show_dimensions);
        assert!(mid.max_filename_width >= 56.0 && mid.max_filename_width <= 200.0);

        let narrow = viewer_toolbar_layout(560.0);
        assert!(narrow.compact);
        assert!(!narrow.show_dimensions);
        assert!(narrow.max_filename_width >= 56.0 && narrow.max_filename_width <= 200.0);
    }

    #[test]
    fn horizontal_strip_scrolls_with_vertical_mouse_wheel() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 120.0));
        let run = |events: Vec<egui::Event>| -> egui::Vec2 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut offset = egui::Vec2::ZERO;
            let mut out = ctx.run_ui(input, |ui| {
                ui.style_mut().always_scroll_the_only_direction = true;
                let out = egui::ScrollArea::horizontal()
                    .id_salt("strip_wheel_test")
                    .show(ui, |ui| {
                        ui.allocate_exact_size(egui::vec2(1000.0, 60.0), egui::Sense::hover());
                    });
                offset = out.state.clamped_offset();
            });
            out.textures_delta.clear();
            offset
        };
        let _ = run(vec![egui::Event::PointerMoved(egui::pos2(100.0, 40.0))]);
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -80.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        let mut max_x = 0.0_f32;
        for _ in 0..30 {
            let off = run(vec![wheel.clone()]);
            max_x = max_x.max(off.x);
        }
        assert!(
            max_x > 1.0,
            "vertical wheel should scroll the horizontal strip, got offset {max_x}"
        );
    }

    #[test]
    fn wheel_navigate_steps_thresholds() {
        assert_eq!(wheel_navigate_steps(49.0), (0, 49.0));
        assert_eq!(wheel_navigate_steps(50.0), (1, 0.0));
        assert_eq!(wheel_navigate_steps(120.0), (2, 20.0));
        assert_eq!(wheel_navigate_steps(-60.0), (-1, -10.0));
    }

    #[test]
    fn canvas_wheel_action_handles_zoom_and_navigate_modes() {
        let mut accum = 0.0;
        assert!(matches!(
            canvas_wheel_action(crate::model::WheelMode::Navigate, false, 20.0, &mut accum),
            CanvasWheelAction::Navigate(0)
        ));
        assert!(matches!(
            canvas_wheel_action(crate::model::WheelMode::Navigate, false, 30.0, &mut accum),
            CanvasWheelAction::Navigate(1)
        ));
        assert!(matches!(
            canvas_wheel_action(crate::model::WheelMode::Zoom, false, 30.0, &mut accum),
            CanvasWheelAction::Zoom(_)
        ));
        assert!(matches!(
            canvas_wheel_action(crate::model::WheelMode::Navigate, true, 30.0, &mut accum),
            CanvasWheelAction::Zoom(_)
        ));
    }

    #[test]
    fn fullscreen_caption_lines_include_available_metadata() {
        let meta = crate::model::FileMetaInfo {
            dims: Some((1920, 1080)),
            size: Some(2048),
            exif: Some("Canon EOS\n拍摄时间: 2026:01:02 03:04:05".into()),
            ..Default::default()
        };
        let lines = fullscreen_caption_lines(Path::new("/tmp/a/photo.jpg"), 0, 3, &meta);
        assert_eq!(lines[0], "photo.jpg");
        assert!(lines[1].contains("1 / 3"));
        assert!(lines[1].contains("1920 × 1080 px"));
        assert!(lines[1].contains("2.0 KB"));
        assert_eq!(lines[2], "Canon EOS\n拍摄时间: 2026:01:02 03:04:05");
    }

    #[test]
    fn fullscreen_caption_lines_omit_missing_metadata() {
        let lines = fullscreen_caption_lines(Path::new("photo.png"), 0, 1, &Default::default());
        assert_eq!(lines, vec!["photo.png".to_string(), "1 / 1".to_string()]);
    }

    #[test]
    fn drag_start_prefers_press_origin() {
        let press = egui::pos2(10.0, 10.0);
        let current = egui::pos2(40.0, 40.0);
        assert_eq!(drag_start_point(Some(press), Some(current)), Some(press));
        assert_eq!(drag_start_point(None, Some(current)), Some(current));
        assert_eq!(drag_start_point(None, None), None);
    }

    #[test]
    fn region_drag_blocks_pan_and_requires_control_to_commit() {
        assert!(!viewer_pan_allowed(true, true, false, false, false));
        assert!(!viewer_pan_allowed(true, false, true, false, false));
        assert!(!viewer_pan_allowed(true, false, false, true, false));
        assert!(!viewer_pan_allowed(true, false, false, false, true));
        assert!(viewer_pan_allowed(true, false, false, false, false));
        assert!(!viewer_pan_allowed(false, false, false, false, false));
        assert!(region_zoom_commit_allowed(true, true, true));
        assert!(!region_zoom_commit_allowed(false, true, true));
        assert!(!region_zoom_commit_allowed(true, false, true));
        assert!(!region_zoom_commit_allowed(true, true, false));
    }

    #[test]
    fn crop_entry_distinguishes_loading_from_unsupported() {
        assert_eq!(crop_entry_error(true, true), None);
        assert_eq!(crop_entry_error(true, false), Some(CropEntryError::Loading));
        assert_eq!(
            crop_entry_error(false, false),
            Some(CropEntryError::Unsupported)
        );
    }

    #[test]
    fn crop_drag_preview_applies_aspect_before_release() {
        let image_rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 400.0));
        let sel = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(300.0, 100.0));
        let crop =
            crop_from_screen_selection(sel, image_rect, 2000, 1000, CropAspect::Square).unwrap();
        assert_eq!(crop.w, crop.h);
        let preview = crop_rect_to_screen(crop, image_rect, 2000, 1000);
        assert!(preview.left() >= image_rect.left() && preview.right() <= image_rect.right());
        assert!(preview.top() >= image_rect.top() && preview.bottom() <= image_rect.bottom());
    }

    #[test]
    fn viewer_geometry_rotations_and_crop_matrix() {
        let avail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        for rotation in 0..4u16 {
            let g = viewer_geometry(avail, 4000, 2000, rotation, 1.0, Vec2::ZERO, 24.0);
            let expected = if rotation % 2 == 1 {
                (2000.0, 4000.0)
            } else {
                (4000.0, 2000.0)
            };
            assert_eq!((g.display_w, g.display_h), expected);
            let dw = g.display_w.round() as u32;
            let dh = g.display_h.round() as u32;
            let sel = egui::Rect::from_center_size(
                g.image_rect.center(),
                egui::vec2(g.image_rect.width() * 0.25, g.image_rect.height() * 0.25),
            );
            let crop = screen_rect_to_crop_rect(sel, g.image_rect, dw, dh).unwrap();
            let back = crop_rect_to_screen(crop, g.image_rect, dw, dh);
            assert!((back.width() - sel.width()).abs() < 2.0);
            assert!((back.height() - sel.height()).abs() < 2.0);
            let adjusted = apply_crop_aspect(crop, CropAspect::Square, dw, dh);
            assert_eq!(adjusted.w, adjusted.h);
            assert!(adjusted.x + adjusted.w <= dw && adjusted.y + adjusted.h <= dh);
        }
    }

    #[test]
    fn viewer_geometry_matches_layout() {
        let avail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        let g = viewer_geometry(avail, 4000, 2000, 0, 1.0, Vec2::ZERO, 24.0);
        assert!((g.fit_scale - 0.238).abs() < 0.01);
        assert_eq!(g.display_w, 4000.0);
        assert_eq!(g.image_rect.center(), avail.center());
        let rot = viewer_geometry(avail, 4000, 2000, 1, 1.0, Vec2::ZERO, 24.0);
        assert_eq!(rot.display_w, 2000.0);
        assert_eq!(rot.display_h, 4000.0);
        assert!((rot.image_rect.width() - 2000.0 * rot.scale).abs() < 0.01);
        assert!((rot.image_rect.height() - 4000.0 * rot.scale).abs() < 0.01);
        assert_eq!(rot.image_rect.center(), avail.center());
        assert_eq!(displayed_dims(4000, 2000, 3), (2000.0, 4000.0));
    }

    #[test]
    fn region_zoom_target_centers_and_clamps() {
        let avail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let image_rect = egui::Rect::from_center_size(avail.center(), egui::vec2(800.0, 600.0));
        let half = egui::Rect::from_center_size(avail.center(), egui::vec2(400.0, 300.0));
        let (zoom, pan) =
            region_zoom_target(1.0, Vec2::ZERO, avail, image_rect, (800.0, 600.0), half).unwrap();
        assert!((zoom - 2.0).abs() < 0.01);
        assert!(pan.length() < 0.01);
        assert!(
            region_zoom_target(
                1.0,
                Vec2::ZERO,
                avail,
                image_rect,
                (800.0, 600.0),
                egui::Rect::from_min_size(avail.center(), egui::vec2(2.0, 2.0))
            )
            .is_none()
        );
        let (z, _) = region_zoom_target(
            60.0,
            Vec2::ZERO,
            avail,
            image_rect,
            (800.0, 600.0),
            egui::Rect::from_center_size(avail.center(), egui::vec2(100.0, 100.0)),
        )
        .unwrap();
        assert!(z <= 64.0);

        let right = egui::Rect::from_min_size(egui::pos2(500.0, 250.0), egui::vec2(200.0, 100.0));
        let (zoom, pan) =
            region_zoom_target(1.0, Vec2::ZERO, avail, image_rect, (800.0, 600.0), right).unwrap();
        assert!((zoom - 4.0).abs() < 0.01);
        assert!((pan.x + 800.0).abs() < 0.01, "unexpected pan {pan:?}");
        assert!(pan.y.abs() < 0.01);
        let corner = egui::Rect::from_min_size(egui::pos2(700.0, 500.0), egui::vec2(100.0, 100.0));
        let (zoom, pan) =
            region_zoom_target(1.0, Vec2::ZERO, avail, image_rect, (800.0, 600.0), corner).unwrap();
        assert!((zoom - 6.0).abs() < 0.01);
        assert!(
            (pan.x + 2000.0).abs() < 0.01,
            "unexpected clamped pan {pan:?}"
        );
        assert!((pan.y + 1500.0).abs() < 0.01);
    }

    #[test]
    fn magnifier_center_keeps_pointer_point() {
        let pointer = egui::pos2(650.0, 450.0);
        let image_center = egui::pos2(500.0, 400.0);
        let main_scale = 0.25;
        let target_scale = 2.5;
        let c = magnifier_image_center(pointer, image_center, main_scale, target_scale);
        let before = (pointer - image_center) / main_scale;
        let after = (pointer - c) / target_scale;
        assert!((before.x - after.x).abs() < 0.01);
        assert!((before.y - after.y).abs() < 0.01);
        let avail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        let rotated = viewer_geometry(avail, 4000, 2000, 1, 1.0, Vec2::ZERO, 24.0);
        let p = rotated.image_rect.center()
            + Vec2::new(
                rotated.image_rect.width() * 0.2,
                rotated.image_rect.height() * 0.1,
            );
        let c = magnifier_image_center(p, rotated.image_rect.center(), rotated.scale, target_scale);
        let before = (p - rotated.image_rect.center()) / rotated.scale;
        let after = (p - c) / target_scale;
        assert!((before.x - after.x).abs() < 0.01);
        assert!((before.y - after.y).abs() < 0.01);
    }

    #[test]
    fn magnifier_requires_primary_inside_fit_canvas() {
        assert!(magnifier_should_show(false, true, true, true));
        assert!(!magnifier_should_show(true, true, true, true));
        assert!(!magnifier_should_show(false, false, true, true));
        assert!(!magnifier_should_show(false, true, false, true));
        assert!(!magnifier_should_show(false, true, true, false));
    }

    #[test]
    fn clamp_loupe_center_keeps_loupe_in_canvas() {
        let avail = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let inside = egui::pos2(400.0, 300.0);
        assert_eq!(clamp_loupe_center(inside, avail, 160.0), inside);
        let top_left = clamp_loupe_center(egui::pos2(5.0, 5.0), avail, 160.0);
        assert_eq!(top_left, egui::pos2(80.0, 80.0));
        let bottom_right = clamp_loupe_center(egui::pos2(795.0, 595.0), avail, 160.0);
        assert_eq!(bottom_right, egui::pos2(720.0, 520.0));
    }

    #[test]
    fn crop_screen_rect_maps_and_roundtrips() {
        let image_rect =
            egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(800.0, 400.0));
        let sel = egui::Rect::from_min_size(egui::pos2(300.0, 150.0), egui::vec2(200.0, 100.0));
        let crop = screen_rect_to_crop_rect(sel, image_rect, 4000, 2000).unwrap();
        assert_eq!(
            crop,
            crate::export::CropRect {
                x: 1000,
                y: 500,
                w: 1000,
                h: 500
            }
        );
        let screen = crop_rect_to_screen(crop, image_rect, 4000, 2000);
        assert!((screen.left() - 300.0).abs() < 0.01 && (screen.top() - 150.0).abs() < 0.01);
        assert!(
            screen_rect_to_crop_rect(
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(2.0, 2.0)),
                image_rect,
                4000,
                2000
            )
            .is_none()
        );
    }

    #[test]
    fn crop_mode_disables_transform_controls() {
        assert!(crop_allows_transform_controls(false));
        assert!(!crop_allows_transform_controls(true));
    }

    #[test]
    fn crop_aspect_adjusts_within_bounds() {
        let display = (2000, 1000);
        let rect = crate::export::CropRect {
            x: 200,
            y: 100,
            w: 400,
            h: 400,
        };
        let sq = apply_crop_aspect(rect, CropAspect::Square, display.0, display.1);
        assert_eq!(sq.w, sq.h);
        assert!(sq.x + sq.w <= display.0 && sq.y + sq.h <= display.1);
        let wide = apply_crop_aspect(rect, CropAspect::Ratio16x9, display.0, display.1);
        assert!((wide.w as f32 / wide.h as f32 - 16.0 / 9.0).abs() < 0.05);
        assert!(wide.x + wide.w <= display.0 && wide.y + wide.h <= display.1);
        let free = apply_crop_aspect(rect, CropAspect::Free, display.0, display.1);
        assert_eq!(free, rect);
    }

    #[test]
    fn video_controls_fit_narrow_rows() {
        let layout = video_controls_layout(600.0, 1.1, 8.0);
        assert!(layout.timeline_w >= 40.0);
        let total = layout.play_w
            + layout.time_w
            + layout.mute_w
            + layout.volume_w
            + layout.timeline_w
            + 8.0 * 4.0;
        assert!(total <= 600.0 + 0.01);

        let tight = video_controls_layout(360.0, 1.1, 8.0);
        assert_eq!(tight.timeline_w, 40.0);
    }
}
