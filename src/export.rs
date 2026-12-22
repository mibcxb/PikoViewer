//! Image export pipeline: transforms, crop, resize, encoding and safe writes.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::thread;

use crossbeam_channel::{Receiver, Sender};
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};

use crate::paths::{display_path, io_path, is_local_dir, is_local_file};

pub(crate) const MAX_EXPORT_PIXELS: u64 = 100_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportFormat {
    Jpeg,
    Png,
    Bmp,
    Tiff,
}

impl ExportFormat {
    pub(crate) fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            "bmp" => Some(Self::Bmp),
            "tif" | "tiff" => Some(Self::Tiff),
            _ => None,
        }
    }

    pub(crate) fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Self::from_extension(ext)
    }

    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Bmp => "bmp",
            Self::Tiff => "tif",
        }
    }

    pub(crate) fn accepts_ext(self, ext: &str) -> bool {
        Self::from_extension(ext) == Some(self)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TransformSpec {
    pub(crate) rotation: u16,
    pub(crate) flip_h: bool,
    pub(crate) flip_v: bool,
}

impl TransformSpec {
    pub(crate) fn is_identity(self) -> bool {
        self.rotation.is_multiple_of(4) && !self.flip_h && !self.flip_v
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CropRect {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) w: u32,
    pub(crate) h: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResizeFilter {
    Nearest,
    Triangle,
    CatmullRom,
    Lanczos3,
}

impl ResizeFilter {
    fn to_image(self) -> FilterType {
        match self {
            Self::Nearest => FilterType::Nearest,
            Self::Triangle => FilterType::Triangle,
            Self::CatmullRom => FilterType::CatmullRom,
            Self::Lanczos3 => FilterType::Lanczos3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResizeSpec {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) keep_aspect: bool,
    pub(crate) filter: ResizeFilter,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExportSpec {
    pub(crate) format: ExportFormat,
    pub(crate) quality: u8,
    pub(crate) transform: TransformSpec,
    pub(crate) crop: Option<CropRect>,
    pub(crate) resize: Option<ResizeSpec>,
}

#[derive(Clone, Debug)]
pub(crate) struct ExportJob {
    pub(crate) source: PathBuf,
    pub(crate) dest: PathBuf,
    pub(crate) spec: ExportSpec,
}

pub(crate) fn is_exportable_source(path: &Path) -> bool {
    if !is_local_file(path) {
        return false;
    }
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "apng" | "bmp" | "webp" | "tif" | "tiff" | "ico"
    )
}

pub(crate) fn apply_transform(img: DynamicImage, spec: TransformSpec) -> DynamicImage {
    let mut out = img;
    if spec.flip_h {
        out = out.fliph();
    }
    if spec.flip_v {
        out = out.flipv();
    }
    match spec.rotation % 4 {
        1 => out.rotate90(),
        2 => out.rotate180(),
        3 => out.rotate270(),
        _ => out,
    }
}

pub(crate) fn apply_crop(img: DynamicImage, crop: CropRect) -> Result<DynamicImage, String> {
    if crop.w == 0 || crop.h == 0 {
        return Err(crate::i18n::t("裁剪区域超出图像范围"));
    }
    let right = crop.x as u64 + crop.w as u64;
    let bottom = crop.y as u64 + crop.h as u64;
    if right > img.width() as u64 || bottom > img.height() as u64 {
        return Err(crate::i18n::t("裁剪区域超出图像范围"));
    }
    Ok(img.crop_imm(crop.x, crop.y, crop.w, crop.h))
}

pub(crate) fn resize_dimensions(w: u32, h: u32, spec: &ResizeSpec) -> Result<(u32, u32), String> {
    if w == 0 || h == 0 {
        return Err(crate::i18n::t("目标宽度或高度必须大于 0"));
    }
    let (tw, th) = if spec.keep_aspect {
        if spec.width == 0 && spec.height == 0 {
            return Err(crate::i18n::t("目标宽度或高度必须大于 0"));
        }
        if spec.width > 0 && spec.height > 0 {
            let scale = (spec.width as f64 / w as f64).min(spec.height as f64 / h as f64);
            (
                (w as f64 * scale).round().max(1.0),
                (h as f64 * scale).round().max(1.0),
            )
        } else if spec.width > 0 {
            let scale = spec.width as f64 / w as f64;
            (spec.width as f64, (h as f64 * scale).round().max(1.0))
        } else {
            let scale = spec.height as f64 / h as f64;
            ((w as f64 * scale).round().max(1.0), spec.height as f64)
        }
    } else {
        if spec.width == 0 || spec.height == 0 {
            return Err(crate::i18n::t("目标宽度或高度必须大于 0"));
        }
        (spec.width as f64, spec.height as f64)
    };
    if !tw.is_finite()
        || !th.is_finite()
        || tw > u32::MAX as f64
        || th > u32::MAX as f64
        || tw < 1.0
        || th < 1.0
    {
        return Err(crate::i18n::t("目标尺寸过大"));
    }
    let (tw, th) = (tw.round() as u32, th.round() as u32);
    if tw == 0 || th == 0 || (tw as u64).saturating_mul(th as u64) > MAX_EXPORT_PIXELS {
        return Err(crate::i18n::t("目标尺寸过大"));
    }
    Ok((tw, th))
}

pub(crate) fn process_image(img: DynamicImage, spec: &ExportSpec) -> Result<DynamicImage, String> {
    let mut out = apply_transform(img, spec.transform);
    if let Some(crop) = spec.crop {
        out = apply_crop(out, crop)?;
    }
    if let Some(resize) = &spec.resize {
        let (tw, th) = resize_dimensions(out.width(), out.height(), resize)?;
        out = out.resize_exact(tw, th, resize.filter.to_image());
    }
    Ok(out)
}

fn flatten_on_white(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = image::RgbImage::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p.0[3] as u32;
        let blend = |c: u8| (((c as u32 * a) + 255 * (255 - a)) / 255).min(255) as u8;
        out.put_pixel(
            x,
            y,
            image::Rgb([blend(p.0[0]), blend(p.0[1]), blend(p.0[2])]),
        );
    }
    out
}

pub(crate) fn encode_image(
    img: &DynamicImage,
    format: ExportFormat,
    quality: u8,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let result: Result<(), String> = match format {
        ExportFormat::Jpeg => {
            let rgb = flatten_on_white(img);
            let mut cursor = Cursor::new(&mut bytes);
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut cursor,
                quality.clamp(1, 100),
            );
            encoder.encode_image(&rgb).map_err(|e| e.to_string())
        }
        ExportFormat::Png => {
            let mut cursor = Cursor::new(&mut bytes);
            img.write_to(&mut cursor, ImageFormat::Png)
                .map_err(|e| e.to_string())
        }
        ExportFormat::Bmp => {
            let mut cursor = Cursor::new(&mut bytes);
            img.write_to(&mut cursor, ImageFormat::Bmp)
                .map_err(|e| e.to_string())
        }
        ExportFormat::Tiff => {
            let mut cursor = Cursor::new(&mut bytes);
            img.write_to(&mut cursor, ImageFormat::Tiff)
                .map_err(|e| e.to_string())
        }
    };
    result.map_err(|e| crate::i18n::tf("图像编码失败：{}", &[&e]))?;
    Ok(bytes)
}

pub(crate) fn default_export_destination(source: &Path, format: ExportFormat) -> PathBuf {
    let parent = source.parent().unwrap_or_else(|| Path::new("."));
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "image".to_string());
    parent.join(format!("{stem}_edited.{}", format.extension()))
}

pub(crate) fn resolve_destination(
    base: &Path,
    input: &str,
    format: ExportFormat,
) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(crate::i18n::t("请输入输出文件名"));
    }
    let mut path = if Path::new(trimmed).is_absolute() {
        PathBuf::from(trimmed)
    } else {
        base.join(trimmed)
    };
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext {
        None => {
            path.set_extension(format.extension());
        }
        Some(ext) => {
            if !format.accepts_ext(&ext) {
                return Err(crate::i18n::t("扩展名与所选格式不一致"));
            }
        }
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| crate::i18n::t("输出目录不存在或不受支持"))?;
    if !is_local_dir(parent) {
        return Err(crate::i18n::t("输出目录不存在或不受支持"));
    }
    if fs::symlink_metadata(io_path(&path))
        .map(|m| m.is_dir())
        .unwrap_or(false)
    {
        return Err(crate::i18n::t("输出目标不能是文件夹"));
    }
    Ok(path)
}

pub(crate) fn resolve_export_destination(
    source: &Path,
    input: &str,
    format: ExportFormat,
) -> Result<PathBuf, String> {
    let base = source
        .parent()
        .ok_or_else(|| crate::i18n::t("输出目录不存在或不受支持"))?;
    let dest = resolve_destination(base, input, format)?;
    if crate::paths::normalized_key(source) == crate::paths::normalized_key(&dest) {
        return Err(crate::i18n::t("输出文件不能与原文件相同"));
    }
    Ok(dest)
}

fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(io_path(path)).is_ok()
}

fn remove_existing(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(io_path(path)).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        return Err(crate::i18n::t("输出目标不能是文件夹"));
    }
    fs::remove_file(io_path(path)).map_err(|e| e.to_string())
}

pub(crate) fn write_export_file(dest: &Path, bytes: &[u8]) -> Result<Option<String>, String> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| crate::i18n::t("输出目录不存在或不受支持"))?;
    let Some(tmp) = crate::paths::reserve_temp_file(parent, "export") else {
        return Err(crate::i18n::t("无法创建临时文件"));
    };
    if let Err(e) = fs::write(io_path(&tmp), bytes) {
        let _ = fs::remove_file(io_path(&tmp));
        return Err(crate::i18n::tf("导出写入失败：{}", &[&e.to_string()]));
    }
    if path_exists(dest) {
        if fs::symlink_metadata(io_path(dest))
            .map(|m| m.is_dir())
            .unwrap_or(false)
        {
            let _ = fs::remove_file(io_path(&tmp));
            return Err(crate::i18n::t("输出目标不能是文件夹"));
        }
        let Some(backup) = crate::paths::reserve_temp_file(parent, "export-backup") else {
            let _ = fs::remove_file(io_path(&tmp));
            return Err(crate::i18n::t("无法创建临时文件"));
        };
        if let Err(e) = fs::rename(io_path(dest), io_path(&backup)) {
            let _ = fs::remove_file(io_path(&tmp));
            let _ = fs::remove_file(io_path(&backup));
            return Err(crate::i18n::tf("导出写入失败：{}", &[&e.to_string()]));
        }
        if let Err(e) = fs::rename(io_path(&tmp), io_path(dest)) {
            let restore = fs::rename(io_path(&backup), io_path(dest));
            let _ = fs::remove_file(io_path(&tmp));
            return Err(match restore {
                Ok(()) => crate::i18n::tf("导出写入失败：{}", &[&e.to_string()]),
                Err(re) => crate::i18n::tf(
                    "导出写入失败：{}",
                    &[&format!(
                        "{}; backup={} restore={}",
                        e,
                        backup.display(),
                        re
                    )],
                ),
            });
        }
        if let Err(e) = remove_existing(&backup) {
            return Ok(Some(crate::i18n::tf(
                "导出已写入，但清理备份失败：{}",
                &[&format!("{}: {}", display_path(&backup), e)],
            )));
        }
        Ok(None)
    } else {
        if let Err(e) = fs::rename(io_path(&tmp), io_path(dest)) {
            let _ = fs::remove_file(io_path(&tmp));
            return Err(crate::i18n::tf("导出写入失败：{}", &[&e.to_string()]));
        }
        Ok(None)
    }
}

pub(crate) fn execute_export(job: &ExportJob) -> Result<Option<String>, String> {
    if !is_exportable_source(&job.source) {
        return Err(crate::i18n::t("仅支持本地静态图片"));
    }
    if crate::paths::normalized_key(&job.source) == crate::paths::normalized_key(&job.dest) {
        return Err(crate::i18n::t("输出文件不能与原文件相同"));
    }
    let img = crate::decode::load_local_image_limited(&job.source)
        .ok_or_else(|| crate::i18n::t("无法加载图片"))?;
    let processed = process_image(img, &job.spec)?;
    let bytes = encode_image(&processed, job.spec.format, job.spec.quality)?;
    write_export_file(&job.dest, &bytes)
}

pub(crate) enum ExportTask {
    Image(ExportJob),
    ContactSheet(crate::contact_sheet::ContactSheetJob),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportKind {
    Image,
    ContactSheet,
}

#[derive(Clone, Debug)]
pub(crate) struct ExportOutcome {
    pub(crate) dest: PathBuf,
    pub(crate) kind: ExportKind,
    pub(crate) result: Result<(), String>,
    pub(crate) warning: Option<String>,
}

pub(crate) fn run_export_job_guarded<F>(dest: PathBuf, kind: ExportKind, job: F) -> ExportOutcome
where
    F: FnOnce() -> Result<Option<String>, String>,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
        Ok(Ok(warning)) => ExportOutcome {
            dest,
            kind,
            result: Ok(()),
            warning,
        },
        Ok(Err(e)) => ExportOutcome {
            dest,
            kind,
            result: Err(e),
            warning: None,
        },
        Err(payload) => {
            let message = crate::panic_message(payload.as_ref());
            ExportOutcome {
                dest,
                kind,
                result: Err(crate::i18n::tf("导出任务异常：{}", &[&message])),
                warning: None,
            }
        }
    }
}

pub(crate) fn spawn_export_worker(
    rx: Receiver<ExportTask>,
    tx: Sender<ExportOutcome>,
    ctx: egui::Context,
) {
    let _ = thread::Builder::new()
        .name("export-worker".into())
        .spawn(move || {
            while let Ok(task) = rx.recv() {
                let outcome = match task {
                    ExportTask::Image(job) => {
                        let dest = job.dest.clone();
                        run_export_job_guarded(dest, ExportKind::Image, || execute_export(&job))
                    }
                    ExportTask::ContactSheet(job) => {
                        let dest = job.dest.clone();
                        run_export_job_guarded(dest, ExportKind::ContactSheet, || {
                            crate::contact_sheet::execute_contact_sheet(&job)
                        })
                    }
                };
                let _ = tx.send(outcome);
                ctx.request_repaint();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgba, RgbaImage};
    use std::fs;

    fn sample() -> DynamicImage {
        let mut img = RgbaImage::new(2, 2);
        img.put_pixel(0, 0, Rgba([10, 0, 0, 255]));
        img.put_pixel(1, 0, Rgba([20, 0, 0, 255]));
        img.put_pixel(0, 1, Rgba([30, 0, 0, 255]));
        img.put_pixel(1, 1, Rgba([40, 0, 0, 255]));
        DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn transform_flips_then_rotates_clockwise() {
        let t = TransformSpec {
            rotation: 1,
            flip_h: true,
            flip_v: false,
        };
        let out = apply_transform(sample(), t).to_rgba8();
        assert_eq!(out.get_pixel(0, 0).0[0], 40);
        assert_eq!(out.get_pixel(1, 0).0[0], 20);
        assert_eq!(out.get_pixel(0, 1).0[0], 30);
        assert_eq!(out.get_pixel(1, 1).0[0], 10);
        let rot = apply_transform(
            sample(),
            TransformSpec {
                rotation: 1,
                flip_h: false,
                flip_v: false,
            },
        )
        .to_rgba8();
        assert_eq!(rot.dimensions(), (2, 2));
        assert_eq!(rot.get_pixel(0, 0).0[0], 30);
        assert_eq!(rot.get_pixel(1, 0).0[0], 10);
    }

    #[test]
    fn crop_validates_bounds_and_pixels() {
        let out = apply_crop(
            sample(),
            CropRect {
                x: 1,
                y: 0,
                w: 1,
                h: 2,
            },
        )
        .unwrap()
        .to_rgba8();
        assert_eq!(out.dimensions(), (1, 2));
        assert_eq!(out.get_pixel(0, 0).0[0], 20);
        assert_eq!(out.get_pixel(0, 1).0[0], 40);
        assert!(
            apply_crop(
                sample(),
                CropRect {
                    x: 2,
                    y: 0,
                    w: 1,
                    h: 1
                }
            )
            .is_err()
        );
        assert!(
            apply_crop(
                sample(),
                CropRect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 1
                }
            )
            .is_err()
        );
    }

    #[test]
    fn resize_dimensions_preserves_aspect_and_limits() {
        let spec = |w, h, keep| ResizeSpec {
            width: w,
            height: h,
            keep_aspect: keep,
            filter: ResizeFilter::Triangle,
        };
        assert_eq!(
            resize_dimensions(4000, 2000, &spec(1000, 1000, true)).unwrap(),
            (1000, 500)
        );
        assert_eq!(
            resize_dimensions(4000, 2000, &spec(800, 0, true)).unwrap(),
            (800, 400)
        );
        assert_eq!(
            resize_dimensions(4000, 2000, &spec(0, 400, true)).unwrap(),
            (800, 400)
        );
        assert_eq!(
            resize_dimensions(4000, 2000, &spec(640, 480, false)).unwrap(),
            (640, 480)
        );
        assert!(resize_dimensions(4000, 2000, &spec(0, 0, true)).is_err());
        assert!(resize_dimensions(4000, 2000, &spec(0, 480, false)).is_err());
        assert!(resize_dimensions(4000, 2000, &spec(100000, 100000, true)).is_err());
    }

    #[test]
    fn encode_formats_magic_and_jpeg_flattens_alpha_on_white() {
        let mut img = RgbaImage::new(1, 1);
        img.put_pixel(0, 0, Rgba([255, 0, 0, 0]));
        let img = DynamicImage::ImageRgba8(img);
        let jpeg = encode_image(&img, ExportFormat::Jpeg, 90).unwrap();
        assert!(jpeg.starts_with(&[0xFF, 0xD8, 0xFF]));
        let decoded = image::load_from_memory(&jpeg).unwrap().to_rgb8();
        let px = decoded.get_pixel(0, 0);
        assert!(px.0[0] > 240 && px.0[1] > 240 && px.0[2] > 240);
        assert!(
            encode_image(&img, ExportFormat::Png, 90)
                .unwrap()
                .starts_with(&[0x89, b'P', b'N', b'G'])
        );
        assert!(
            encode_image(&img, ExportFormat::Bmp, 90)
                .unwrap()
                .starts_with(b"BM")
        );
        let tiff = encode_image(&img, ExportFormat::Tiff, 90).unwrap();
        assert!(tiff.starts_with(b"II*") || tiff.starts_with(b"MM\x00*"));
    }

    #[test]
    fn destination_resolution_validates_extension_parent_and_source() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.jpg");
        fs::write(&src, b"x").unwrap();
        assert_eq!(
            resolve_destination(dir.path(), "out.png", ExportFormat::Png).unwrap(),
            dir.path().join("out.png")
        );
        assert_eq!(
            resolve_destination(dir.path(), "out", ExportFormat::Png).unwrap(),
            dir.path().join("out.png")
        );
        assert_eq!(
            resolve_export_destination(
                &src,
                &dir.path().join("abs.png").to_string_lossy(),
                ExportFormat::Png
            )
            .unwrap(),
            dir.path().join("abs.png")
        );
        assert!(resolve_destination(dir.path(), "out.jpg", ExportFormat::Png).is_err());
        assert!(resolve_destination(dir.path(), "", ExportFormat::Png).is_err());
        assert!(
            resolve_destination(&dir.path().join("missing"), "o.png", ExportFormat::Png).is_err()
        );
        assert!(resolve_export_destination(&src, "a.jpg", ExportFormat::Jpeg).is_err());
    }

    #[test]
    fn encode_png_preserves_alpha_and_all_formats_decode() {
        let mut img = RgbaImage::new(1, 1);
        img.put_pixel(0, 0, Rgba([10, 20, 30, 0]));
        let img = DynamicImage::ImageRgba8(img);
        let png = encode_image(&img, ExportFormat::Png, 90).unwrap();
        let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0).0[3], 0);
        for format in [ExportFormat::Bmp, ExportFormat::Tiff] {
            let bytes = encode_image(&img, format, 90).unwrap();
            let decoded = image::load_from_memory(&bytes).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (1, 1));
        }
    }

    fn jpeg_with_exif() -> Vec<u8> {
        use std::io::Cursor;
        let img =
            DynamicImage::ImageRgb8(image::RgbImage::from_pixel(4, 2, image::Rgb([200, 10, 10])));
        let mut raw = Vec::new();
        img.write_to(&mut Cursor::new(&mut raw), image::ImageFormat::Jpeg)
            .unwrap();
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II*\0");
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&0x0112u16.to_le_bytes());
        tiff.extend_from_slice(&3u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&[6, 0, 0, 0]);
        tiff.extend_from_slice(&0x8825u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&38u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0001u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&2u32.to_le_bytes());
        tiff.extend_from_slice(b"N\0\0\0");
        tiff.extend_from_slice(&0u32.to_le_bytes());
        let mut exif = Vec::new();
        exif.extend_from_slice(b"Exif\0\0");
        exif.extend_from_slice(&tiff);
        let mut out = Vec::new();
        out.extend_from_slice(&raw[..2]);
        out.extend_from_slice(&[0xFF, 0xE1]);
        out.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(&exif);
        out.extend_from_slice(&raw[2..]);
        out
    }

    #[test]
    fn execute_export_strips_metadata_and_honors_exif_orientation() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src.jpg");
        fs::write(&src, jpeg_with_exif()).unwrap();
        assert_eq!(image::image_dimensions(&src).unwrap(), (4, 2));
        for (format, ext) in [
            (ExportFormat::Jpeg, "jpg"),
            (ExportFormat::Png, "png"),
            (ExportFormat::Bmp, "bmp"),
            (ExportFormat::Tiff, "tif"),
        ] {
            let dest = dir.path().join(format!("out.{ext}"));
            let job = ExportJob {
                source: src.clone(),
                dest: dest.clone(),
                spec: ExportSpec {
                    format,
                    quality: 90,
                    transform: TransformSpec::default(),
                    crop: None,
                    resize: None,
                },
            };
            execute_export(&job).unwrap();
            let bytes = fs::read(&dest).unwrap();
            let decoded = image::load_from_memory(&bytes).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (2, 4), "{ext}");
            assert!(
                !bytes.windows(4).any(|w| w == b"Exif"),
                "EXIF marker leaked into {ext}"
            );
            assert!(
                !bytes.windows(3).any(|w| w == b"GPS"),
                "GPS marker leaked into {ext}"
            );
        }
    }

    #[test]
    fn write_export_file_overwrite_succeeds_and_cleans_backup() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("out.bin");
        fs::write(&dest, b"old").unwrap();
        assert!(write_export_file(&dest, b"new").unwrap().is_none());
        assert_eq!(fs::read(&dest).unwrap(), b"new");
        let names: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["out.bin".to_string()]);
    }

    #[test]
    fn remove_existing_refuses_directories() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("backup-dir");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("keep"), b"k").unwrap();
        assert!(remove_existing(&folder).is_err());
        assert!(folder.join("keep").exists());
    }

    #[test]
    fn exportable_source_accepts_apng_first_frame() {
        let dir = tempfile::tempdir().unwrap();
        let apng = dir.path().join("anim.apng");
        fs::write(&apng, b"x").unwrap();
        assert!(is_exportable_source(&apng));
    }

    #[test]
    fn execute_export_accepts_apng_first_frame_content() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("anim.apng");
        let png = encode_image(&sample(), ExportFormat::Png, 90).unwrap();
        fs::write(&src, png).unwrap();
        let src_bytes = fs::read(&src).unwrap();
        let dest = dir.path().join("out.jpg");
        let job = ExportJob {
            source: src,
            dest: dest.clone(),
            spec: ExportSpec {
                format: ExportFormat::Jpeg,
                quality: 90,
                transform: TransformSpec::default(),
                crop: None,
                resize: None,
            },
        };
        execute_export(&job).unwrap();
        let decoded = image::open(&dest).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (2, 2));
        assert_eq!(fs::read(dir.path().join("anim.apng")).unwrap(), src_bytes);
    }

    #[test]
    fn export_worker_guard_reports_panic() {
        let out =
            run_export_job_guarded(PathBuf::from("x.png"), ExportKind::Image, || panic!("boom"));
        assert!(out.result.is_err());
        assert_eq!(out.dest, PathBuf::from("x.png"));
        assert_eq!(out.kind, ExportKind::Image);
    }

    #[test]
    fn export_worker_guard_propagates_warning_as_success() {
        let out = run_export_job_guarded(PathBuf::from("x.png"), ExportKind::Image, || {
            Ok(Some("cleanup warning".to_string()))
        });
        assert!(out.result.is_ok());
        assert_eq!(out.warning.as_deref(), Some("cleanup warning"));
    }

    #[test]
    fn process_image_rotates_then_crops() {
        let spec = ExportSpec {
            format: ExportFormat::Png,
            quality: 90,
            transform: TransformSpec {
                rotation: 1,
                flip_h: false,
                flip_v: false,
            },
            crop: Some(CropRect {
                x: 0,
                y: 0,
                w: 1,
                h: 2,
            }),
            resize: None,
        };
        let out = process_image(sample(), &spec).unwrap().to_rgba8();
        assert_eq!(out.dimensions(), (1, 2));
        assert_eq!(out.get_pixel(0, 0).0[0], 30);
        assert_eq!(out.get_pixel(0, 1).0[0], 40);
    }

    #[test]
    fn resolve_destination_rejects_directory_target() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("out.png");
        fs::create_dir(&folder).unwrap();
        assert!(resolve_destination(dir.path(), "out.png", ExportFormat::Png).is_err());
    }

    #[test]
    fn export_worker_runs_image_task() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("s.png");
        sample().save(&src).unwrap();
        let dest = dir.path().join("o.png");
        let ctx = eframe::egui::Context::default();
        let (req_tx, req_rx) = crossbeam_channel::unbounded();
        let (res_tx, res_rx) = crossbeam_channel::unbounded();
        spawn_export_worker(req_rx, res_tx, ctx);
        req_tx
            .send(ExportTask::Image(ExportJob {
                source: src,
                dest: dest.clone(),
                spec: ExportSpec {
                    format: ExportFormat::Png,
                    quality: 90,
                    transform: TransformSpec::default(),
                    crop: None,
                    resize: None,
                },
            }))
            .unwrap();
        let out = res_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        assert!(out.result.is_ok());
        assert_eq!(out.dest, dest);
        assert!(dest.exists());
    }

    #[test]
    fn execute_export_writes_source_untouched_and_preserves_target_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src.png");
        sample().save(&src).unwrap();
        let src_bytes = fs::read(&src).unwrap();
        let dest = dir.path().join("out.png");
        let job = ExportJob {
            source: src.clone(),
            dest: dest.clone(),
            spec: ExportSpec {
                format: ExportFormat::Png,
                quality: 90,
                transform: TransformSpec {
                    rotation: 1,
                    flip_h: false,
                    flip_v: false,
                },
                crop: None,
                resize: None,
            },
        };
        execute_export(&job).unwrap();
        assert_eq!(fs::read(&src).unwrap(), src_bytes);
        assert_eq!(image::open(&dest).unwrap().width(), 2);
        fs::write(&dest, b"old").unwrap();
        let bad = ExportJob {
            spec: ExportSpec {
                crop: Some(CropRect {
                    x: 9,
                    y: 9,
                    w: 1,
                    h: 1,
                }),
                ..job.spec.clone()
            },
            ..job
        };
        assert!(execute_export(&bad).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(
            !names.iter().any(|n| n.to_string_lossy().contains("tmp")),
            "leftover temp: {names:?}"
        );
    }
}
