//! Image decoding: thumbnails, previews and full-resolution images.

use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Seek};
use std::path::Path;

use egui::ColorImage;
use image::DynamicImage;
use image::imageops::FilterType;

use crate::archive::ArchiveService;
use crate::media::is_video_ext;
use crate::media::video::decode_video_thumb;
use crate::paths::is_archive_entry;

pub(crate) const THUMB_SIZE: u32 = 224;
const MAX_PIXELS: u64 = 300_000_000;
const MAX_TEXTURE_EDGE: u32 = 8192;
const PREVIEW_MAX_PX: u32 = 900;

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

/// Human-readable EXIF summary for files (archive entries are skipped).
pub(crate) fn exif_summary(path: &Path) -> Option<String> {
    use exif::{In, Reader, Tag};
    if is_archive_entry(path) {
        return None;
    }
    let mut reader = BufReader::new(File::open(path).ok()?);
    let exif = Reader::new().read_from_container(&mut reader).ok()?;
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
        ("拍摄时间", Tag::DateTimeOriginal),
        ("镜头", Tag::LensModel),
        ("光圈", Tag::FNumber),
        ("快门", Tag::ExposureTime),
        ("ISO", Tag::PhotographicSensitivity),
        ("焦距", Tag::FocalLength),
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

pub(crate) fn load_image_from_path(path: &Path, archive: &ArchiveService) -> Option<DynamicImage> {
    let (img, orientation) = if is_archive_entry(path) {
        let bytes = archive.read_entry_bytes_of_path(path)?;
        let mut cur = Cursor::new(bytes.as_slice());
        let orientation = exif_orientation(&mut cur);
        cur.set_position(0);
        let img = image::load_from_memory(&bytes).ok()?;
        (img, orientation)
    } else {
        let mut reader = BufReader::new(File::open(path).ok()?);
        let orientation = exif_orientation(&mut reader);
        let img = image::open(path).ok()?;
        (img, orientation)
    };
    let img = apply_orientation(img, orientation);
    let pixels = img.width() as u64 * img.height() as u64;
    if pixels == 0 || pixels > MAX_PIXELS {
        return None;
    }
    Some(img)
}

pub(crate) fn thumb_from_image(img: DynamicImage) -> Option<ColorImage> {
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    let (tw, th) = thumb_target(w, h);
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

pub(crate) fn thumb_target(w: u32, h: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1, 1);
    }
    let (tw, th) = if w >= h {
        (THUMB_SIZE, (THUMB_SIZE * h) / w)
    } else {
        ((THUMB_SIZE * w) / h, THUMB_SIZE)
    };
    (tw.min(w).max(1), th.min(h).max(1))
}

pub(crate) fn decode_thumb(path: &Path, archive: &ArchiveService) -> Option<ColorImage> {
    if is_archive_entry(path) {
        let img = load_image_from_path(path, archive)?;
        return thumb_from_image(img);
    }
    if is_video_ext(path) {
        return decode_video_thumb(path);
    }
    let img = load_image_from_path(path, archive)?;
    thumb_from_image(img)
}

pub(crate) fn decode_full(
    path: &Path,
    archive: &ArchiveService,
) -> Option<(ColorImage, usize, usize)> {
    let img = load_image_from_path(path, archive)?;
    let (orig_w, orig_h) = (img.width(), img.height());
    let mut img = img;
    let largest = orig_w.max(orig_h);
    if largest > MAX_TEXTURE_EDGE {
        let scale = MAX_TEXTURE_EDGE as f64 / largest as f64;
        let tw = ((orig_w as f64 * scale).round() as u32).max(1);
        let th = ((orig_h as f64 * scale).round() as u32).max(1);
        img = img.resize(tw, th, FilterType::CatmullRom);
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some((ci, orig_w as usize, orig_h as usize))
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

    #[test]
    fn thumb_target_never_upscales() {
        assert_eq!(thumb_target(100, 50), (100, 50));
        assert_eq!(thumb_target(50, 100), (50, 100));
        assert_eq!(thumb_target(4000, 3000), (224, 168));
        assert_eq!(thumb_target(0, 10), (1, 1));
    }

    fn test_image() -> DynamicImage {
        // 2x3 image: (x, y) -> pixel id = y*2 + x
        let img = RgbImage::from_fn(2, 3, |x, y| Rgb([(y * 2 + x) as u8, 0, 0]));
        DynamicImage::ImageRgb8(img)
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
}
