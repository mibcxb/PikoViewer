//! Image decoding: thumbnails, previews and full-resolution images.

use std::path::Path;

use egui::ColorImage;
use image::imageops::FilterType;

use crate::archive::read_entry_bytes_of_path;
use crate::media::is_video_ext;
use crate::media::video::decode_video_thumb;
use crate::paths::is_archive_entry;

pub(crate) const THUMB_SIZE: u32 = 224;

pub(crate) fn load_image_from_path(path: &Path) -> Option<image::DynamicImage> {
    if is_archive_entry(path) {
        let bytes = read_entry_bytes_of_path(path)?;
        image::load_from_memory(&bytes).ok()
    } else {
        image::open(path).ok()
    }
}

pub(crate) fn thumb_from_image(img: image::DynamicImage) -> Option<ColorImage> {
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

pub(crate) fn decode_thumb(path: &Path) -> Option<ColorImage> {
    if is_archive_entry(path) {
        let img = load_image_from_path(path)?;
        return thumb_from_image(img);
    }
    if is_video_ext(path) {
        return decode_video_thumb(path);
    }
    let img = image::open(path).ok()?;
    thumb_from_image(img)
}

pub(crate) fn decode_full(path: &Path) -> Option<(ColorImage, usize, usize)> {
    let img = load_image_from_path(path)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some((ci, w as usize, h as usize))
}

pub(crate) fn decode_preview(path: &Path) -> Option<ColorImage> {
    let img = load_image_from_path(path)?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    const MAX_PX: u32 = 900;
    let largest = w.max(h);
    let scale = if largest > MAX_PX {
        MAX_PX as f64 / largest as f64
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

    #[test]
    fn thumb_target_never_upscales() {
        assert_eq!(thumb_target(100, 50), (100, 50));
        assert_eq!(thumb_target(50, 100), (50, 100));
        assert_eq!(thumb_target(4000, 3000), (224, 168));
        assert_eq!(thumb_target(0, 10), (1, 1));
    }
}
