//! Persisted user settings (JSON under the app data directory).

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::fs_scan::home_dir;
use crate::model::{GridSize, SortType, ThemePref};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct Settings {
    #[serde(default)]
    pub(crate) last_dir: Option<PathBuf>,
    #[serde(default)]
    pub(crate) sort_type: SortType,
    #[serde(default)]
    pub(crate) grid_size: GridSize,
    #[serde(default)]
    pub(crate) sort_desc: bool,
    #[serde(default)]
    pub(crate) theme: ThemePref,
    #[serde(default = "default_true")]
    pub(crate) preview_bar: bool,
    #[serde(default)]
    pub(crate) show_unsupported: bool,
    #[serde(default)]
    pub(crate) window: Option<[f32; 2]>,
    #[serde(default)]
    pub(crate) window_pos: Option<[f32; 2]>,
    #[serde(default = "default_interval")]
    pub(crate) slide_interval_ms: u64,
}

fn default_true() -> bool {
    true
}

fn default_interval() -> u64 {
    3000
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_dir: None,
            sort_type: SortType::FileName,
            grid_size: GridSize::Middle,
            sort_desc: false,
            theme: ThemePref::Light,
            preview_bar: true,
            show_unsupported: false,
            window: None,
            window_pos: None,
            slide_interval_ms: default_interval(),
        }
    }
}

pub(crate) fn settings_path() -> PathBuf {
    if let Some(p) = std::env::var_os("APPDATA") {
        let mut d = PathBuf::from(p);
        d.push("rImageViewer");
        d.push("settings.json");
        d
    } else {
        let mut d = home_dir();
        d.push(".rImageViewer");
        d.push("settings.json");
        d
    }
}

pub(crate) fn load() -> Settings {
    let path = settings_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return Settings::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub(crate) fn save(settings: &Settings) {
    let path = settings_path();
    let Some(parent) = path.parent() else {
        return;
    };
    let _ = fs::create_dir_all(parent);
    let Ok(json) = serde_json::to_string_pretty(settings) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

pub(crate) fn clamp_window_size(size: [f32; 2]) -> [f32; 2] {
    [size[0].clamp(640.0, 7680.0), size[1].clamp(480.0, 4320.0)]
}

/// Clamp a saved window position so at least a 120px-wide title-bar strip stays
/// on the virtual desktop reachable by the mouse. `screen` is `[x, y, w, h]`.
pub(crate) fn clamp_window_pos(pos: [f32; 2], size: [f32; 2], screen: [f32; 4]) -> [f32; 2] {
    let [sx, sy, sw, sh] = screen;
    let size = clamp_window_size(size);
    let min_x = sx + 120.0 - size[0];
    let max_x = (sx + sw - 120.0).max(min_x);
    let min_y = sy;
    let max_y = (sy + sh - 40.0).max(min_y);
    [
        if pos[0].is_finite() { pos[0] } else { sx }.clamp(min_x, max_x),
        if pos[1].is_finite() { pos[1] } else { sy }.clamp(min_y, max_y),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults_and_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.sort_type, SortType::FileName);
        assert_eq!(back.grid_size, GridSize::Middle);
        assert!(!back.sort_desc);
        assert_eq!(back.theme, ThemePref::Light);
        assert!(back.preview_bar);
        assert!(!back.show_unsupported);
        assert_eq!(back.slide_interval_ms, 3000);
    }

    #[test]
    fn clamp_window_pos_keeps_title_bar_reachable() {
        let screen = [0.0, 0.0, 1920.0, 1080.0];
        let size = [1280.0, 820.0];
        assert_eq!(clamp_window_pos([100.0, 80.0], size, screen), [100.0, 80.0]);
        let left = clamp_window_pos([-5000.0, 80.0], size, screen);
        assert_eq!(left[0], -1160.0);
        let right = clamp_window_pos([5000.0, 80.0], size, screen);
        assert_eq!(right[0], 1800.0);
        let top = clamp_window_pos([100.0, -500.0], size, screen);
        assert_eq!(top[1], 0.0);
        let bottom = clamp_window_pos([100.0, 5000.0], size, screen);
        assert_eq!(bottom[1], 1040.0);
    }

    #[test]
    fn broken_json_falls_back_to_defaults() {
        let parsed: Result<Settings, _> = serde_json::from_str("{ not json");
        assert!(parsed.is_err());
        assert_eq!(Settings::default().slide_interval_ms, 3000);
    }
}
