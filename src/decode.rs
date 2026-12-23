//! Image decoding: thumbnails, previews and full-resolution images.

use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::SystemTime;

use egui::ColorImage;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits};

use crate::archive::ArchiveService;
use crate::media::is_video_ext;
use crate::media::video::decode_video_thumb;
use crate::model::FileMetaInfo;
use crate::paths::{file_bytes, file_stat, io_path, is_archive_entry};
use crate::remote;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Histogram {
    pub(crate) r: [u32; 256],
    pub(crate) g: [u32; 256],
    pub(crate) b: [u32; 256],
    pub(crate) luma: [u32; 256],
}

impl Default for Histogram {
    fn default() -> Self {
        Self {
            r: [0; 256],
            g: [0; 256],
            b: [0; 256],
            luma: [0; 256],
        }
    }
}

impl Histogram {
    pub(crate) fn max(&self) -> u32 {
        self.r
            .iter()
            .chain(self.g.iter())
            .chain(self.b.iter())
            .chain(self.luma.iter())
            .copied()
            .max()
            .unwrap_or(0)
    }
}

pub(crate) fn compute_histogram(rgba: &[u8]) -> Histogram {
    let mut h = Histogram::default();
    for px in rgba.as_chunks::<4>().0 {
        let (r, g, b) = (px[0] as usize, px[1] as usize, px[2] as usize);
        h.r[r] += 1;
        h.g[g] += 1;
        h.b[b] += 1;
        let luma = (77 * r + 150 * g + 29 * b) >> 8;
        h.luma[luma] += 1;
    }
    h
}

pub(crate) const THUMB_SIZE: u32 = 224;

/// Pixel target for thumbnails at the current display scale (1x/1.5x/2x).
pub(crate) fn thumb_px_for_scale(scale: f32) -> u32 {
    if scale <= 1.26 {
        THUMB_SIZE
    } else if scale <= 1.76 {
        336
    } else {
        448
    }
}
pub(crate) const MAX_PIXELS: u64 = 100_000_000;
const MAX_TEXTURE_EDGE: u32 = 6144;
const PREVIEW_MAX_PX: u32 = 900;
const MAX_DECODE_ALLOC_BYTES: u64 = 1024 * 1024 * 1024;

fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(65_535);
    limits.max_image_height = Some(65_535);
    limits.max_alloc = Some(MAX_DECODE_ALLOC_BYTES);
    limits
}

pub(crate) fn dimensions_allowed(w: u32, h: u32) -> bool {
    let pixels = w as u64 * h as u64;
    w > 0 && h > 0 && pixels <= MAX_PIXELS
}

fn decode_file_limited(path: &Path) -> Option<DynamicImage> {
    // Read header dimensions first so decompression bombs never reach allocation.
    let dims = ImageReader::open(io_path(path))
        .ok()?
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if !dimensions_allowed(dims.0, dims.1) {
        return None;
    }
    let mut reader = ImageReader::open(io_path(path))
        .ok()?
        .with_guessed_format()
        .ok()?;
    reader.limits(decode_limits());
    reader.decode().ok()
}

fn decode_bytes_limited(bytes: &[u8]) -> Option<DynamicImage> {
    let dims = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if !dimensions_allowed(dims.0, dims.1) {
        return None;
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(decode_limits());
    reader.decode().ok()
}

fn exif_orientation<R: BufRead + Seek>(reader: &mut R) -> u32 {
    use exif::{In, Reader, Tag};
    match Reader::new().read_from_container(reader) {
        Ok(exif) => exif
            .get_field(Tag::Orientation, In::PRIMARY)
            .and_then(|f| f.value.get_uint(0))
            .unwrap_or(1),
        Err(_) => 1,
    }
}

/// Apply EXIF orientation 1..=8 to an image.
pub(crate) fn apply_orientation(img: DynamicImage, orientation: u32) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate90().flipv(),
        8 => img.rotate270(),
        _ => img,
    }
}

/// Image dimensions as displayed after applying EXIF orientation (local files).
pub(crate) fn oriented_dimensions(path: &Path) -> Option<(u32, u32)> {
    if is_archive_entry(path) || remote::is_remote_path(path) {
        return None;
    }
    let mut reader = BufReader::new(File::open(io_path(path)).ok()?);
    let orientation = exif_orientation(&mut reader);
    let (w, h) = image::image_dimensions(io_path(path)).ok()?;
    if (5..=8).contains(&orientation) {
        Some((h, w))
    } else {
        Some((w, h))
    }
}

/// Human-readable EXIF summary for files (archive entries are skipped).
pub(crate) fn exif_summary(path: &Path) -> Option<String> {
    if is_archive_entry(path) {
        return None;
    }
    if remote::is_remote_path(path) {
        let bytes = file_bytes(path)?;
        let mut reader = Cursor::new(bytes.as_slice());
        return exif_summary_reader(&mut reader);
    }
    let mut reader = BufReader::new(File::open(io_path(path)).ok()?);
    exif_summary_reader(&mut reader)
}

fn exif_summary_reader<R: BufRead + Seek>(reader: &mut R) -> Option<String> {
    use exif::{In, Reader, Tag};
    let exif = Reader::new().read_from_container(reader).ok()?;
    let mut parts: Vec<String> = Vec::new();
    let text = |tag: Tag| -> Option<String> {
        exif.get_field(tag, In::PRIMARY)
            .map(|f| f.display_value().with_unit(&exif).to_string())
            .filter(|s| !s.is_empty() && s != "Unknown")
    };
    let mut camera = String::new();
    if let Some(make) = text(Tag::Make) {
        camera.push_str(&make);
        camera.push(' ');
    }
    if let Some(model) = text(Tag::Model) {
        camera.push_str(&model);
    }
    if !camera.trim().is_empty() {
        parts.push(camera.trim().to_string());
    }
    for (label, tag) in [
        (crate::i18n::t("拍摄时间"), Tag::DateTimeOriginal),
        (crate::i18n::t("镜头"), Tag::LensModel),
        (crate::i18n::t("光圈"), Tag::FNumber),
        (crate::i18n::t("快门"), Tag::ExposureTime),
        (crate::i18n::t("ISO"), Tag::PhotographicSensitivity),
        (crate::i18n::t("焦距"), Tag::FocalLength),
    ] {
        if let Some(v) = text(tag) {
            parts.push(format!("{}: {}", label, v));
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

pub(crate) fn render_svg(bytes: &[u8]) -> Option<DynamicImage> {
    let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default()).ok()?;
    let size = tree.size();
    let (w, h) = (size.width(), size.height());
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let scale = (MAX_TEXTURE_EDGE as f32 / w.max(h)).min(1.0);
    let tw = ((w * scale).round() as u32).max(1);
    let th = ((h * scale).round() as u32).max(1);
    if !dimensions_allowed(tw, th) {
        return None;
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(tw, th)?;
    let ts = resvg::tiny_skia::Transform::from_scale(tw as f32 / w, th as f32 / h);
    resvg::render(&tree, ts, &mut pixmap.as_mut());
    let mut rgba = pixmap.data().to_vec();
    // tiny-skia outputs premultiplied RGBA; image::RgbaImage expects straight alpha.
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    let img = image::RgbaImage::from_raw(tw, th, rgba)?;
    Some(DynamicImage::ImageRgba8(img))
}

pub(crate) fn load_bytes_image_limited(bytes: &[u8]) -> Option<DynamicImage> {
    let mut cur = Cursor::new(bytes);
    let orientation = exif_orientation(&mut cur);
    let img = decode_bytes_limited(bytes)?;
    let img = apply_orientation(img, orientation);
    dimensions_allowed(img.width(), img.height()).then_some(img)
}

pub(crate) fn load_local_image_limited(path: &Path) -> Option<DynamicImage> {
    let mut reader = BufReader::new(File::open(io_path(path)).ok()?);
    let orientation = exif_orientation(&mut reader);
    let img = decode_file_limited(path)?;
    let img = apply_orientation(img, orientation);
    dimensions_allowed(img.width(), img.height()).then_some(img)
}

pub(crate) fn load_image_from_path(path: &Path, archive: &ArchiveService) -> Option<DynamicImage> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "svg" {
        if is_archive_entry(path) {
            let bytes = archive.read_entry_bytes_of_path(path)?;
            return render_svg(&bytes);
        }
        if remote::is_remote_path(path) {
            let bytes = file_bytes(path)?;
            return render_svg(bytes.as_slice());
        }
        let bytes = std::fs::read(io_path(path)).ok()?;
        return render_svg(&bytes);
    }
    if is_archive_entry(path) {
        let bytes = archive.read_entry_bytes_of_path(path)?;
        load_bytes_image_limited(&bytes)
    } else if remote::is_remote_path(path) {
        let bytes = file_bytes(path)?;
        load_bytes_image_limited(bytes.as_slice())
    } else {
        load_local_image_limited(path)
    }
}

fn tiff_u16(b: &[u8], le: bool) -> u16 {
    if le {
        u16::from_le_bytes([b[0], b[1]])
    } else {
        u16::from_be_bytes([b[0], b[1]])
    }
}

fn tiff_u32(b: &[u8], le: bool) -> u32 {
    if le {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    } else {
        u32::from_be_bytes([b[0], b[1], b[2], b[3]])
    }
}

fn tiff_page_count_reader<R: Read + Seek>(reader: &mut R) -> Option<u32> {
    let mut header = [0u8; 8];
    reader.read_exact(&mut header).ok()?;
    let le = match &header[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    if tiff_u16(&header[2..4], le) != 42 {
        return None;
    }
    let mut offset = tiff_u32(&header[4..8], le) as u64;
    let mut pages = 0u32;
    while offset != 0 && pages < 1000 {
        reader.seek(SeekFrom::Start(offset)).ok()?;
        let mut count = [0u8; 2];
        reader.read_exact(&mut count).ok()?;
        let n = tiff_u16(&count, le) as u64;
        let next_pos = offset.checked_add(2 + n * 12)?;
        reader.seek(SeekFrom::Start(next_pos)).ok()?;
        let mut next = [0u8; 4];
        reader.read_exact(&mut next).ok()?;
        offset = tiff_u32(&next, le) as u64;
        pages += 1;
    }
    (pages > 0).then_some(pages)
}

fn tiff_page_count(path: &Path) -> Option<u32> {
    if is_archive_entry(path) {
        return None;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "tif" && ext != "tiff" {
        return None;
    }
    if remote::is_remote_path(path) {
        let bytes = file_bytes(path)?;
        let mut cur = Cursor::new(bytes.as_slice());
        return tiff_page_count_reader(&mut cur);
    }
    let mut file = File::open(io_path(path)).ok()?;
    tiff_page_count_reader(&mut file)
}

fn bytes_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// Collect non-preview file metadata once at the UI boundary.
pub(crate) fn collect_file_meta(path: &Path) -> FileMetaInfo {
    let archive = is_archive_entry(path);
    let remote = remote::is_remote_path(path);
    let is_dir = !archive
        && if remote {
            remote::is_dir(path)
        } else {
            path.is_dir()
        };
    let meta = if archive { None } else { file_stat(path) };
    let dims = if archive || is_dir || is_video_ext(path) {
        None
    } else if remote {
        file_bytes(path).and_then(|bytes| bytes_dimensions(bytes.as_slice()))
    } else {
        image::image_dimensions(io_path(path)).ok()
    };
    let modified_secs = meta
        .as_ref()
        .and_then(|m| m.modified)
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let (exif, hint) = if archive || is_dir || is_video_ext(path) {
        (None, None)
    } else {
        (exif_summary(path), image_extra_hint(path))
    };
    FileMetaInfo {
        dims,
        size: meta.map(|m| m.len),
        modified_secs,
        exif,
        hint,
    }
}

pub(crate) fn is_apng_bytes(bytes: &[u8]) -> bool {
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return false;
    }
    let mut pos = 8usize;
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        let kind = &bytes[pos + 4..pos + 8];
        if kind == b"acTL" {
            return true;
        }
        if kind == b"IDAT" {
            return false;
        }
        let next = pos.saturating_add(12).saturating_add(len);
        if next <= pos || next > bytes.len() {
            return false;
        }
        pos = next;
    }
    false
}

pub(crate) fn is_animated_webp_bytes(bytes: &[u8]) -> bool {
    if bytes.len() < 16 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return false;
    }
    if &bytes[12..16] == b"VP8X" && bytes.len() >= 21 {
        return bytes[20] & 0x02 != 0;
    }
    false
}

fn read_prefix(path: &Path, max: usize) -> Option<Vec<u8>> {
    if is_archive_entry(path) {
        return None;
    }
    if remote::is_remote_path(path) {
        let bytes = file_bytes(path)?;
        return Some(bytes[..bytes.len().min(max)].to_vec());
    }
    let file = File::open(io_path(path)).ok()?;
    let mut buf = Vec::new();
    file.take(max as u64).read_to_end(&mut buf).ok()?;
    Some(buf)
}

/// Extra viewer hint for formats that currently only render their first frame.
pub(crate) fn image_extra_hint(path: &Path) -> Option<String> {
    if let Some(n) = tiff_page_count(path)
        && n > 1
    {
        return Some(crate::i18n::tf(
            "多页 TIFF：共 {} 页（当前仅显示第 1 页）",
            &[&n.to_string()],
        ));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "webp" {
        let bytes = read_prefix(path, 64 * 1024)?;
        if is_animated_webp_bytes(&bytes) {
            return Some(crate::i18n::t("动态 WebP：当前仅显示首帧"));
        }
    } else if ext == "png" || ext == "apng" {
        let bytes = read_prefix(path, 1024 * 1024)?;
        if is_apng_bytes(&bytes) {
            return Some(crate::i18n::t("APNG 动图：当前仅显示首帧"));
        }
    }
    None
}

pub(crate) fn thumb_from_image(img: DynamicImage, target: u32) -> Option<ColorImage> {
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    let (tw, th) = thumb_target(w, h, target);
    let small = img.thumbnail(tw, th).to_rgba8();
    let (ow, oh) = small.dimensions();
    if ow == 0 || oh == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [ow as usize, oh as usize],
        &small,
    ))
}

pub(crate) fn thumb_target(w: u32, h: u32, target: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1, 1);
    }
    let target = target.max(1);
    let (tw, th) = if w >= h {
        (target, (target * h) / w)
    } else {
        ((target * w) / h, target)
    };
    (tw.min(w).max(1), th.min(h).max(1))
}

pub(crate) fn decode_thumb(
    path: &Path,
    archive: &ArchiveService,
    target: u32,
) -> Option<ColorImage> {
    if is_archive_entry(path) {
        let img = load_image_from_path(path, archive)?;
        return thumb_from_image(img, target);
    }
    if is_video_ext(path) {
        return decode_video_thumb(path);
    }
    let img = load_image_from_path(path, archive)?;
    thumb_from_image(img, target)
}

pub(crate) fn decode_preview(path: &Path, archive: &ArchiveService) -> Option<ColorImage> {
    let img = load_image_from_path(path, archive)?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    let largest = w.max(h);
    let scale = if largest > PREVIEW_MAX_PX {
        PREVIEW_MAX_PX as f64 / largest as f64
    } else {
        1.0
    };
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let small = img.resize(tw, th, FilterType::Triangle).to_rgba8();
    let (ow, oh) = small.dimensions();
    if ow == 0 || oh == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [ow as usize, oh as usize],
        &small,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    use std::fs;

    #[test]
    fn thumb_target_never_upscales() {
        assert_eq!(thumb_target(100, 50, 224), (100, 50));
        assert_eq!(thumb_target(50, 100, 224), (50, 100));
        assert_eq!(thumb_target(4000, 3000, 224), (224, 168));
        assert_eq!(thumb_target(4000, 3000, 336), (336, 252));
        assert_eq!(thumb_target(4000, 3000, 448), (448, 336));
        assert_eq!(thumb_target(0, 10, 224), (1, 1));
    }

    #[test]
    fn thumb_px_buckets_follow_scale() {
        assert_eq!(thumb_px_for_scale(1.0), 224);
        assert_eq!(thumb_px_for_scale(1.25), 224);
        assert_eq!(thumb_px_for_scale(1.5), 336);
        assert_eq!(thumb_px_for_scale(1.75), 336);
        assert_eq!(thumb_px_for_scale(2.0), 448);
    }

    fn test_image() -> DynamicImage {
        // 2x3 image: (x, y) -> pixel id = y*2 + x
        let img = RgbImage::from_fn(2, 3, |x, y| Rgb([(y * 2 + x) as u8, 0, 0]));
        DynamicImage::ImageRgb8(img)
    }

    #[test]
    fn dimensions_limit_rejects_oversized_images() {
        assert!(dimensions_allowed(1, 1));
        assert!(dimensions_allowed(10_000, 10_000));
        assert!(!dimensions_allowed(0, 100));
        assert!(!dimensions_allowed(10_001, 10_000));
        assert!(!dimensions_allowed(20_000, 15_000));
        assert!(!dimensions_allowed(u32::MAX, u32::MAX));
    }

    #[test]
    fn tiff_page_count_parses_ifd_chain() {
        // Little-endian TIFF header + two empty IFDs.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"II");
        bytes.extend_from_slice(&42u16.to_le_bytes());
        bytes.extend_from_slice(&8u32.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes()); // IFD1: 0 entries
        bytes.extend_from_slice(&14u32.to_le_bytes()); // next IFD
        bytes.extend_from_slice(&0u16.to_le_bytes()); // IFD2: 0 entries
        bytes.extend_from_slice(&0u32.to_le_bytes()); // end
        assert_eq!(tiff_page_count_reader(&mut Cursor::new(&bytes)), Some(2));
        assert_eq!(tiff_page_count_reader(&mut Cursor::new(b"II*\0bad")), None);
    }

    #[test]
    fn detects_apng_and_animated_webp_headers() {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&8u32.to_be_bytes());
        png.extend_from_slice(b"acTL");
        png.extend_from_slice(&[0; 8]);
        png.extend_from_slice(&0u32.to_be_bytes());
        png.extend_from_slice(b"IEND");
        assert!(is_apng_bytes(&png));
        let static_png = b"\x89PNG\r\n\x1a\n\0\0\0\0IEND";
        assert!(!is_apng_bytes(static_png));

        let mut webp = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
        webp.extend_from_slice(&[0u8; 4]);
        webp.push(0x02); // animation flag
        webp.extend_from_slice(&[0u8; 4]);
        assert!(is_animated_webp_bytes(&webp));
        webp[20] = 0;
        assert!(!is_animated_webp_bytes(&webp));
    }

    #[test]
    fn renders_svg_to_rgba_image() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="8"><rect width="10" height="8" fill="#ff0000"/></svg>"##;
        let img = render_svg(svg).unwrap();
        assert_eq!((img.width(), img.height()), (10, 8));
        let rgba = img.to_rgba8();
        assert_eq!(rgba.get_pixel(1, 1).0, [255, 0, 0, 255]);
        assert!(render_svg(b"not svg").is_none());
    }

    #[test]
    fn limited_loaders_decode_local_and_bytes_images() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clip.png");
        let img = image::RgbImage::from_pixel(3, 2, image::Rgb([255, 0, 0]));
        img.save(&path).unwrap();
        let local = load_local_image_limited(&path).unwrap();
        assert_eq!((local.width(), local.height()), (3, 2));
        let bytes = fs::read(&path).unwrap();
        let from_bytes = load_bytes_image_limited(&bytes).unwrap();
        assert_eq!((from_bytes.width(), from_bytes.height()), (3, 2));
        assert!(load_bytes_image_limited(b"not an image").is_none());
    }

    #[test]
    fn file_meta_collects_dimensions_and_size_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        let img = image::RgbImage::from_pixel(3, 2, image::Rgb([255, 0, 0]));
        img.save(&path).unwrap();
        let meta = collect_file_meta(&path);
        assert_eq!(meta.dims, Some((3, 2)));
        assert_eq!(meta.size, Some(fs::metadata(&path).unwrap().len()));
        assert!(meta.exif.is_none());
        assert!(meta.hint.is_none());

        let dir_meta = collect_file_meta(dir.path());
        assert!(dir_meta.dims.is_none());
        assert!(dir_meta.exif.is_none());
    }

    #[test]
    fn oriented_dimensions_respects_exif_rotation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rot.jpg");
        let img = RgbImage::from_pixel(4, 2, Rgb([255, 0, 0]));
        let mut raw = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut raw), image::ImageFormat::Jpeg)
            .unwrap();
        let mut exif = Vec::new();
        exif.extend_from_slice(b"Exif\0\0");
        exif.extend_from_slice(b"II*\0");
        exif.extend_from_slice(&8u32.to_le_bytes());
        exif.extend_from_slice(&1u16.to_le_bytes());
        exif.extend_from_slice(&0x0112u16.to_le_bytes());
        exif.extend_from_slice(&3u16.to_le_bytes());
        exif.extend_from_slice(&1u32.to_le_bytes());
        exif.extend_from_slice(&6u16.to_le_bytes());
        exif.extend_from_slice(&0u16.to_le_bytes());
        exif.extend_from_slice(&0u32.to_le_bytes());
        let mut out = Vec::new();
        out.extend_from_slice(&raw[..2]);
        out.extend_from_slice(&[0xFF, 0xE1]);
        out.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(&exif);
        out.extend_from_slice(&raw[2..]);
        fs::write(&path, &out).unwrap();
        assert_eq!(oriented_dimensions(&path), Some((2, 4)));
        let loaded = load_local_image_limited(&path).unwrap();
        assert_eq!((loaded.width(), loaded.height()), (2, 4));
    }

    #[test]
    fn orientation_6_rotates_clockwise() {
        let out = apply_orientation(test_image(), 6).to_rgb8();
        assert_eq!(out.dimensions(), (3, 2));
        // rotate 90 CW: old (0,0) -> new (2,0); old (1,0) -> new (2,1)
        assert_eq!(out.get_pixel(2, 0).0[0], 0);
        assert_eq!(out.get_pixel(2, 1).0[0], 1);
        assert_eq!(out.get_pixel(0, 0).0[0], 4);
    }

    #[test]
    fn orientation_3_rotates_180() {
        let out = apply_orientation(test_image(), 3).to_rgb8();
        assert_eq!(out.dimensions(), (2, 3));
        assert_eq!(out.get_pixel(0, 0).0[0], 5);
        assert_eq!(out.get_pixel(1, 2).0[0], 0);
    }

    #[test]
    fn orientation_2_mirrors_horizontally() {
        let out = apply_orientation(test_image(), 2).to_rgb8();
        assert_eq!(out.dimensions(), (2, 3));
        assert_eq!(out.get_pixel(0, 0).0[0], 1);
        assert_eq!(out.get_pixel(1, 0).0[0], 0);
    }

    #[test]
    fn histogram_counts_channels_and_luma() {
        let rgba = [
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255, 10, 20, 30, 255,
        ];
        let h = compute_histogram(&rgba);
        assert_eq!(h.r[255], 2);
        assert_eq!(h.g[255], 2);
        assert_eq!(h.b[255], 2);
        assert_eq!(h.luma[255], 1);
        assert_eq!(h.luma[18], 1);
        assert_eq!(h.max(), 2);
    }

    #[test]
    fn histogram_handles_empty_and_trailing_bytes() {
        assert_eq!(compute_histogram(&[]).max(), 0);
        let h = compute_histogram(&[255, 255, 255, 255, 9, 9, 9]);
        assert_eq!(h.r[255], 1);
        assert_eq!(h.max(), 1);
    }
}
