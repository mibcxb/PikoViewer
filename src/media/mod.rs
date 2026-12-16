//! Media type detection and FFmpeg-backed video helpers.

pub(crate) mod audio;
pub(crate) mod gif;
pub(crate) mod video;

use std::path::Path;
use std::process::Child;

/// Kill and reap a child process, if any.
pub(crate) fn kill_child(child: &mut Option<Child>) {
    if let Some(mut c) = child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

pub(crate) fn ext_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
}

pub(crate) fn is_image_ext(path: &Path) -> bool {
    matches!(
        ext_lower(path).as_str(),
        "jpg" | "jpeg" | "png" | "apng" | "gif" | "bmp" | "webp" | "tiff" | "tif" | "ico" | "svg"
    )
}

pub(crate) fn is_video_ext(path: &Path) -> bool {
    matches!(
        ext_lower(path).as_str(),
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
    ext_lower(path) == "gif"
}
