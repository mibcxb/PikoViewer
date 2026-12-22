//! Contact sheet layout, rendering and export.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ab_glyph::{Font, FontRef, ScaleFont, point};
use image::imageops::FilterType;
use image::{DynamicImage, Rgba, RgbaImage};

use crate::export::{self, ExportFormat};
use crate::paths::{display_path, is_local_dir, normalize_path};

const CAPTION_HEIGHT: u32 = 20;
const MAX_SHEET_EDGE: u32 = 20_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContactSheetSpec {
    pub(crate) columns: u32,
    pub(crate) cell_width: u32,
    pub(crate) gap: u32,
    pub(crate) show_names: bool,
    pub(crate) format: ExportFormat,
    pub(crate) quality: u8,
}

pub(crate) fn contact_sheet_spec_default() -> ContactSheetSpec {
    ContactSheetSpec {
        columns: 4,
        cell_width: 240,
        gap: 16,
        show_names: true,
        format: ExportFormat::Jpeg,
        quality: 90,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContactSheetLayout {
    pub(crate) cols: u32,
    pub(crate) rows: u32,
    pub(crate) cell_w: u32,
    pub(crate) cell_h: u32,
    pub(crate) caption_h: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct ContactSheetJob {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) dest: PathBuf,
    pub(crate) spec: ContactSheetSpec,
}

pub(crate) fn contact_sheet_layout(
    count: usize,
    spec: &ContactSheetSpec,
) -> Result<ContactSheetLayout, String> {
    if count == 0 {
        return Err(crate::i18n::t("没有可导出的图片"));
    }
    if !(1..=10).contains(&spec.columns) {
        return Err(crate::i18n::t("联系表列数必须在 1 到 10 之间"));
    }
    if !(80..=640).contains(&spec.cell_width) {
        return Err(crate::i18n::t("缩略图宽度必须在 80 到 640 之间"));
    }
    if spec.gap > 64 {
        return Err(crate::i18n::t("联系表间距必须在 0 到 64 之间"));
    }
    if !matches!(spec.format, ExportFormat::Jpeg | ExportFormat::Png) {
        return Err(crate::i18n::t("联系表仅支持 JPEG 或 PNG"));
    }
    let cols = spec.columns;
    let rows = ((count as u64).div_ceil(cols as u64)) as u32;
    let cell_w = spec.cell_width;
    let cell_h = ((cell_w as u64 * 2 + 1) / 3).max(1) as u32;
    let caption_h = if spec.show_names { CAPTION_HEIGHT } else { 0 };
    let gap = spec.gap as u64;
    let width = 2 * gap + cols as u64 * cell_w as u64 + (cols as u64 - 1) * gap;
    let height =
        2 * gap + rows as u64 * (cell_h as u64 + caption_h as u64) + (rows as u64 - 1) * gap;
    if width > MAX_SHEET_EDGE as u64
        || height > MAX_SHEET_EDGE as u64
        || width.saturating_mul(height) > export::MAX_EXPORT_PIXELS
    {
        return Err(crate::i18n::t("联系表尺寸过大，请减少列数或缩略图宽度"));
    }
    Ok(ContactSheetLayout {
        cols,
        rows,
        cell_w,
        cell_h,
        caption_h,
        width: width as u32,
        height: height as u32,
    })
}

pub(crate) fn fit_thumbnail(w: u32, h: u32, cell_w: u32, cell_h: u32) -> (u32, u32) {
    if w == 0 || h == 0 || cell_w == 0 || cell_h == 0 {
        return (1, 1);
    }
    let scale = (cell_w as f64 / w as f64)
        .min(cell_h as f64 / h as f64)
        .min(1.0);
    (
        ((w as f64 * scale).round().max(1.0) as u32).min(cell_w),
        ((h as f64 * scale).round().max(1.0) as u32).min(cell_h),
    )
}

pub(crate) fn select_contact_sheet_base(
    current_dir: &Path,
    sources: &[PathBuf],
) -> Result<PathBuf, String> {
    if is_local_dir(current_dir) {
        return Ok(current_dir.to_path_buf());
    }
    if let Some(parent) = sources.first().and_then(|p| p.parent())
        && is_local_dir(parent)
    {
        return Ok(parent.to_path_buf());
    }
    Err(crate::i18n::t("仅支持本地文件夹"))
}

pub(crate) fn contact_sheet_sources(
    files: &[PathBuf],
    selected: &HashSet<PathBuf>,
) -> Vec<PathBuf> {
    if selected.is_empty() {
        files
            .iter()
            .filter(|p| export::is_exportable_source(p))
            .cloned()
            .collect()
    } else {
        files
            .iter()
            .filter(|p| selected.contains(*p) && export::is_exportable_source(p))
            .cloned()
            .collect()
    }
}

fn caption_font() -> Option<FontRef<'static>> {
    FontRef::try_from_slice(crate::ui::fonts::BUNDLED_UI_FONT).ok()
}

fn require_caption_font<'a>(
    show_names: bool,
    font: Option<FontRef<'a>>,
) -> Result<Option<FontRef<'a>>, String> {
    if show_names && font.is_none() {
        Err(crate::i18n::t("无法加载标题字体"))
    } else {
        Ok(font)
    }
}

fn text_width(font: &FontRef<'_>, text: &str, px: f32) -> f32 {
    let scaled = font.as_scaled(px);
    text.chars()
        .map(|ch| scaled.h_advance(font.glyph_id(ch)))
        .sum()
}

fn fit_caption(font: &FontRef<'_>, text: &str, max_width: f32, px: f32) -> String {
    if text_width(font, text, px) <= max_width {
        return text.to_string();
    }
    let ellipsis = "…";
    let ellipsis_w = text_width(font, ellipsis, px);
    let budget = (max_width - ellipsis_w).max(0.0);
    let scaled = font.as_scaled(px);
    let mut out = String::new();
    let mut w = 0.0;
    for ch in text.chars() {
        let cw = scaled.h_advance(font.glyph_id(ch));
        if w + cw > budget {
            break;
        }
        out.push(ch);
        w += cw;
    }
    if out.is_empty() {
        ellipsis.to_string()
    } else {
        out.push('…');
        out
    }
}

fn draw_text(
    canvas: &mut RgbaImage,
    font: &FontRef<'_>,
    text: &str,
    center_x: f32,
    baseline_y: f32,
    px: f32,
    color: [u8; 3],
) {
    let scaled = font.as_scaled(px);
    let total_w = text_width(font, text, px);
    let mut x = center_x - total_w / 2.0;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        let advance = scaled.h_advance(id);
        if !ch.is_whitespace() {
            let glyph = id.with_scale_and_position(px, point(x, baseline_y));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, coverage| {
                    let px_x = bounds.min.x as i32 + gx as i32;
                    let px_y = bounds.min.y as i32 + gy as i32;
                    if px_x >= 0
                        && px_y >= 0
                        && (px_x as u32) < canvas.width()
                        && (px_y as u32) < canvas.height()
                    {
                        let a = coverage.clamp(0.0, 1.0);
                        let p = canvas.get_pixel_mut(px_x as u32, px_y as u32);
                        for (channel, &target) in p.0.iter_mut().take(3).zip(color.iter()) {
                            *channel =
                                (*channel as f32 * (1.0 - a) + target as f32 * a).round() as u8;
                        }
                        p.0[3] = 255;
                    }
                });
            }
        }
        x += advance;
    }
}

pub(crate) fn compose_contact_sheet(
    paths: &[PathBuf],
    spec: &ContactSheetSpec,
) -> Result<RgbaImage, String> {
    let layout = contact_sheet_layout(paths.len(), spec)?;
    let mut canvas = RgbaImage::from_pixel(layout.width, layout.height, Rgba([255, 255, 255, 255]));
    let font = require_caption_font(
        spec.show_names,
        if spec.show_names {
            caption_font()
        } else {
            None
        },
    )?;
    let gap = spec.gap;
    for (index, path) in paths.iter().enumerate() {
        let img = crate::decode::load_local_image_limited(path)
            .ok_or_else(|| crate::i18n::tf("无法加载图片：{}", &[&display_path(path)]))?;
        let (fw, fh) = fit_thumbnail(img.width(), img.height(), layout.cell_w, layout.cell_h);
        let thumb = img.resize_exact(fw, fh, FilterType::Triangle).to_rgba8();
        let col = index as u32 % layout.cols;
        let row = index as u32 / layout.cols;
        let cell_x = gap + col * (layout.cell_w + gap);
        let cell_y = gap + row * (layout.cell_h + layout.caption_h + gap);
        let dx = cell_x + (layout.cell_w - fw) / 2;
        let dy = cell_y + (layout.cell_h - fh) / 2;
        for (tx, ty, p) in thumb.enumerate_pixels() {
            let x = dx + tx;
            let y = dy + ty;
            if x >= canvas.width() || y >= canvas.height() {
                continue;
            }
            let a = p.0[3] as f32 / 255.0;
            let dst = canvas.get_pixel_mut(x, y);
            for c in 0..3 {
                dst.0[c] = (p.0[c] as f32 * a + dst.0[c] as f32 * (1.0 - a)).round() as u8;
            }
            dst.0[3] = 255;
        }
        if spec.show_names
            && let Some(font) = &font
        {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let caption = fit_caption(font, &name, layout.cell_w as f32 - 4.0, 12.0);
            draw_text(
                &mut canvas,
                font,
                &caption,
                cell_x as f32 + layout.cell_w as f32 / 2.0,
                cell_y as f32 + layout.cell_h as f32 + 15.0,
                12.0,
                [40, 40, 40],
            );
        }
    }
    Ok(canvas)
}

fn path_key(path: &Path) -> String {
    let norm = normalize_path(path);
    let s = norm.to_string_lossy().replace('\\', "/");
    #[cfg(any(windows, target_os = "macos"))]
    let s = s.to_lowercase();
    s.trim_end_matches('/').to_string()
}

pub(crate) fn execute_contact_sheet(job: &ContactSheetJob) -> Result<PathBuf, String> {
    if !matches!(job.spec.format, ExportFormat::Jpeg | ExportFormat::Png) {
        return Err(crate::i18n::t("联系表仅支持 JPEG 或 PNG"));
    }
    let dest_key = path_key(&job.dest);
    if job.paths.iter().any(|p| path_key(p) == dest_key) {
        return Err(crate::i18n::t("输出文件名不能与源图片相同"));
    }
    let sheet = compose_contact_sheet(&job.paths, &job.spec)?;
    let bytes = export::encode_image(
        &DynamicImage::ImageRgba8(sheet),
        job.spec.format,
        job.spec.quality,
    )?;
    export::write_export_file(&job.dest, &bytes)?;
    Ok(job.dest.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::ExportFormat;
    use std::collections::HashSet;

    #[test]
    fn contact_sheet_layout_computes_rows_dimensions_and_limits() {
        let spec = ContactSheetSpec {
            columns: 4,
            cell_width: 240,
            gap: 16,
            show_names: true,
            format: ExportFormat::Jpeg,
            quality: 90,
        };
        let l = contact_sheet_layout(5, &spec).unwrap();
        assert_eq!((l.cols, l.rows), (4, 2));
        assert_eq!(l.cell_w, 240);
        assert_eq!(l.cell_h, 160);
        assert_eq!(l.caption_h, 20);
        assert_eq!(l.width, 2 * 16 + 4 * 240 + 3 * 16);
        assert_eq!(l.height, 2 * 16 + 2 * (160 + 20) + 16);
        let no_names = ContactSheetSpec {
            show_names: false,
            ..spec.clone()
        };
        assert_eq!(
            contact_sheet_layout(5, &no_names).unwrap().height,
            2 * 16 + 2 * 160 + 16
        );
        assert!(contact_sheet_layout(0, &spec).is_err());
        let huge = ContactSheetSpec {
            columns: 10,
            cell_width: 640,
            gap: 16,
            ..spec
        };
        assert!(contact_sheet_layout(1000, &huge).is_err());
    }

    #[test]
    fn contact_sheet_cell_height_rounds_to_nearest() {
        let base = ContactSheetSpec {
            columns: 4,
            cell_width: 240,
            gap: 16,
            show_names: true,
            format: ExportFormat::Jpeg,
            quality: 90,
        };
        for (width, expected) in [(80, 53), (100, 67), (240, 160), (640, 427)] {
            let spec = ContactSheetSpec {
                cell_width: width,
                ..base.clone()
            };
            assert_eq!(
                contact_sheet_layout(1, &spec).unwrap().cell_h,
                expected,
                "width {width}"
            );
        }
    }

    #[test]
    fn contact_sheet_validation_reports_specific_errors() {
        let base = ContactSheetSpec {
            columns: 4,
            cell_width: 240,
            gap: 16,
            show_names: true,
            format: ExportFormat::Jpeg,
            quality: 90,
        };
        let col = ContactSheetSpec {
            columns: 0,
            ..base.clone()
        };
        assert!(contact_sheet_layout(1, &col).unwrap_err().contains("列数"));
        let width = ContactSheetSpec {
            cell_width: 79,
            ..base.clone()
        };
        assert!(
            contact_sheet_layout(1, &width)
                .unwrap_err()
                .contains("缩略图宽度")
        );
        let gap = ContactSheetSpec {
            gap: 65,
            ..base.clone()
        };
        assert!(contact_sheet_layout(1, &gap).unwrap_err().contains("间距"));
        let format = ContactSheetSpec {
            format: ExportFormat::Bmp,
            ..base
        };
        assert!(
            contact_sheet_layout(1, &format)
                .unwrap_err()
                .contains("JPEG")
        );
    }

    #[test]
    fn caption_font_required_only_when_names_requested() {
        assert!(require_caption_font(true, None).is_err());
        assert!(require_caption_font(false, None).unwrap().is_none());
    }

    #[test]
    fn fit_caption_truncates_to_width() {
        let font = caption_font().unwrap();
        let text = "a_very_long_contact_sheet_file_name_that_must_be_truncated.png";
        let out = fit_caption(&font, text, 80.0, 12.0);
        assert_ne!(out, text);
        assert!(out.ends_with('…'));
        assert!(text_width(&font, &out, 12.0) <= 80.5);
    }

    #[test]
    fn execute_contact_sheet_writes_source_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.png");
        let b = dir.path().join("b.png");
        let img = image::RgbaImage::from_pixel(20, 10, image::Rgba([255, 0, 0, 255]));
        image::DynamicImage::ImageRgba8(img.clone())
            .save(&a)
            .unwrap();
        image::DynamicImage::ImageRgba8(img).save(&b).unwrap();
        let a_bytes = std::fs::read(&a).unwrap();
        let spec = ContactSheetSpec {
            columns: 2,
            cell_width: 80,
            gap: 8,
            show_names: false,
            format: ExportFormat::Png,
            quality: 90,
        };
        let dest = dir.path().join("sheet.png");
        let job = ContactSheetJob {
            paths: vec![a.clone(), b.clone()],
            dest: dest.clone(),
            spec: spec.clone(),
        };
        assert_eq!(execute_contact_sheet(&job).unwrap(), dest);
        assert!(dest.exists());
        assert_eq!(std::fs::read(&a).unwrap(), a_bytes);
        let layout = contact_sheet_layout(2, &spec).unwrap();
        let decoded = image::open(&dest).unwrap();
        assert_eq!(decoded.width(), layout.width);
        assert_eq!(decoded.height(), layout.height);

        let conflict = ContactSheetJob {
            dest: a.clone(),
            ..job
        };
        assert!(execute_contact_sheet(&conflict).is_err());
        assert_eq!(std::fs::read(&a).unwrap(), a_bytes);
    }

    #[test]
    fn contact_sheet_worker_runs_task() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.png");
        let img = image::RgbaImage::from_pixel(20, 10, image::Rgba([255, 0, 0, 255]));
        image::DynamicImage::ImageRgba8(img).save(&src).unwrap();
        let dest = dir.path().join("sheet.jpg");
        let job = ContactSheetJob {
            paths: vec![src],
            dest: dest.clone(),
            spec: contact_sheet_spec_default(),
        };
        let ctx = eframe::egui::Context::default();
        let (req_tx, req_rx) = crossbeam_channel::unbounded();
        let (res_tx, res_rx) = crossbeam_channel::unbounded();
        crate::export::spawn_export_worker(req_rx, res_tx, ctx);
        req_tx
            .send(crate::export::ExportTask::ContactSheet(job))
            .unwrap();
        let out = res_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        assert!(out.result.is_ok(), "worker error: {:?}", out.result);
        assert_eq!(out.dest, dest);
        assert!(dest.exists());
    }

    #[test]
    fn fit_thumbnail_preserves_aspect() {
        assert_eq!(fit_thumbnail(400, 200, 240, 160), (240, 120));
        assert_eq!(fit_thumbnail(100, 400, 240, 160), (40, 160));
        assert_eq!(fit_thumbnail(50, 20, 240, 160), (50, 20));
    }

    #[test]
    fn contact_sheet_base_dir_falls_back_and_rejects_missing() {
        let dir = tempfile::tempdir().unwrap();
        let local = dir.path().join("local");
        std::fs::create_dir(&local).unwrap();
        let src = local.join("a.jpg");
        std::fs::write(&src, b"x").unwrap();
        assert_eq!(
            select_contact_sheet_base(&local, std::slice::from_ref(&src)).unwrap(),
            local
        );
        let remote_like = dir.path().join("missing");
        assert_eq!(
            select_contact_sheet_base(&remote_like, std::slice::from_ref(&src)).unwrap(),
            local
        );
        assert!(select_contact_sheet_base(&remote_like, &[]).is_err());
    }

    #[test]
    fn contact_sheet_compose_paints_cells_captions_and_background() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.png");
        let b = dir.path().join("b.png");
        let img = image::RgbaImage::from_pixel(20, 10, image::Rgba([255, 0, 0, 255]));
        image::DynamicImage::ImageRgba8(img).save(&a).unwrap();
        let img = image::RgbaImage::from_pixel(10, 20, image::Rgba([0, 0, 255, 255]));
        image::DynamicImage::ImageRgba8(img).save(&b).unwrap();
        let spec = ContactSheetSpec {
            columns: 2,
            cell_width: 80,
            gap: 8,
            show_names: true,
            format: ExportFormat::Png,
            quality: 90,
        };
        let layout = contact_sheet_layout(2, &spec).unwrap();
        let sheet = compose_contact_sheet(&[a.clone(), b.clone()], &spec).unwrap();
        assert_eq!(sheet.dimensions(), (layout.width, layout.height));
        assert_eq!(sheet.get_pixel(2, 2).0, [255, 255, 255, 255]);
        let has_color = |x0: u32, x1: u32, pred: &dyn Fn([u8; 4]) -> bool| {
            (0..layout.height).any(|y| (x0..x1).any(|x| pred(sheet.get_pixel(x, y).0)))
        };
        assert!(has_color(8, 88, &|p| p[0] > 200 && p[1] < 50));
        assert!(has_color(96, 176, &|p| p[2] > 200 && p[0] < 50));
        let caption_has_ink =
            (61..81).any(|y| (8..88).any(|x| sheet.get_pixel(x, y).0 != [255, 255, 255, 255]));
        assert!(caption_has_ink, "caption text was not rendered");
        let no_names = ContactSheetSpec {
            show_names: false,
            ..spec
        };
        let sheet2 = compose_contact_sheet(&[a.clone(), b], &no_names).unwrap();
        assert!(sheet2.height() < sheet.height());
        assert!(compose_contact_sheet(&[dir.path().join("missing.png")], &spec).is_err());
    }

    #[test]
    fn contact_sheet_omits_captions_when_show_names_is_false() {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Vec::new();
        for i in 0..3 {
            let p = dir.path().join(format!("image_{i}.png"));
            let img = image::RgbaImage::from_pixel(20, 10, image::Rgba([255, 0, 0, 255]));
            image::DynamicImage::ImageRgba8(img).save(&p).unwrap();
            paths.push(p);
        }
        let spec = ContactSheetSpec {
            columns: 2,
            cell_width: 80,
            gap: 8,
            show_names: false,
            format: ExportFormat::Png,
            quality: 90,
        };
        let sheet = compose_contact_sheet(&paths, &spec).unwrap();
        // Row 0 image occupies y=8..61, row 1 cell begins at y=69 and its
        // centered image starts at y=85; without captions y=61..85 must be white.
        let caption_band_ink = (61..85)
            .any(|y| (0..sheet.width()).any(|x| sheet.get_pixel(x, y).0 != [255, 255, 255, 255]));
        assert!(
            !caption_band_ink,
            "caption ink appeared when show_names=false"
        );
    }

    #[test]
    fn contact_sheet_sources_prefers_selection_else_all_exportable() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.gif");
        std::fs::write(&a, b"x").unwrap();
        std::fs::write(&b, b"x").unwrap();
        let files = vec![a.clone(), b];
        assert_eq!(
            contact_sheet_sources(&files, &HashSet::new()),
            vec![a.clone()]
        );
        assert_eq!(
            contact_sheet_sources(&files, &HashSet::from([a.clone()])),
            vec![a]
        );
    }
}
