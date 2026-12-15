//! Media type detection and FFmpeg-backed video helpers.

pub(crate) mod audio;
pub(crate) mod gif;
pub(crate) mod video;

use std::path::Path;

pub(crate) fn is_image_ext(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "png" | "apng" | "gif" | "bmp" | "webp" | "tiff" | "tif" | "ico" | "svg"
    )
}

pub(crate) fn is_video_ext(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "mp4"
            | "mkv"
            | "avi"
            | "mov"
            | "webm"
            | "flv"
            | "wmv"
            | "m4v"
            | "ts"
            | "mpg"
            | "mpeg"
            | "3gp"
            | "ogv"
    )
}

pub(crate) fn is_media_ext(path: &Path) -> bool {
    is_image_ext(path) || is_video_ext(path)
}

pub(crate) fn is_gif(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "gif"
    )
}
