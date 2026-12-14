//! FFmpeg executable discovery and video thumbnail extraction.

use std::path::{Path, PathBuf};
use std::process::Command;

use egui::ColorImage;

pub(crate) fn ffmpeg_bin(name: &str) -> PathBuf {
    let exe = if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::var("FFMPEG_DIR") {
        candidates.push(PathBuf::from(&dir).join("bin").join(&exe));
    }
    candidates
        .push(PathBuf::from(r"C:\ffmpeg\ffmpeg-master-latest-win64-gpl-shared\bin").join(&exe));
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from(exe)
}

pub(crate) fn ffmpeg_exe() -> PathBuf {
    ffmpeg_bin("ffmpeg")
}

pub(crate) fn ffprobe_exe() -> PathBuf {
    ffmpeg_bin("ffprobe")
}

pub(crate) fn format_ts(ms: f64) -> String {
    let s = (ms / 1000.0).max(0.0);
    let secs = s as u64;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let sec = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

pub(crate) fn decode_video_thumb(path: &Path) -> Option<ColorImage> {
    let out = Command::new(ffmpeg_exe())
        .args([
            "-loglevel",
            "error",
            "-y",
            "-ss",
            "0.5",
            "-i",
            &path.to_string_lossy().to_string(),
            "-vf",
            "scale='min(224,iw)':-2",
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }
    let img = image::load_from_memory(&out.stdout).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}
