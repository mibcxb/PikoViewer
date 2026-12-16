//! Persisted user settings (JSON under the app data directory).

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{GridSize, SortType, ThemePref};
use crate::paths::{AppDirKind, app_data_dir};
use crate::smb::SmbConnection;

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
    #[serde(default = "default_true")]
    pub(crate) filmstrip: bool,
    #[serde(default)]
    pub(crate) show_unsupported: bool,
    #[serde(default)]
    pub(crate) recursive_search: bool,
    #[serde(default = "default_true")]
    pub(crate) confirm_delete: bool,
    #[serde(default = "default_true")]
    pub(crate) remember_last_dir: bool,
    #[serde(default = "default_volume")]
    pub(crate) video_volume: f32,
    #[serde(default)]
    pub(crate) video_muted: bool,
    #[serde(default)]
    pub(crate) smb_connections: Vec<SmbConnection>,
    /// UI language preference: empty = follow system locale, otherwise a
    /// built-in or custom language pack code (e.g. `zh-CN`, `en`, `ja`).
    #[serde(default)]
    pub(crate) locale: String,
    #[serde(default)]
    pub(crate) window: Option<[f32; 2]>,
    #[serde(default)]
    pub(crate) window_pos: Option<[f32; 2]>,
    #[serde(default = "default_interval")]
    pub(crate) slide_interval_ms: u64,
}

fn default_volume() -> f32 {
    1.0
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
            filmstrip: true,
            show_unsupported: false,
            recursive_search: false,
            confirm_delete: true,
            remember_last_dir: true,
            video_volume: default_volume(),
            video_muted: false,
            smb_connections: Vec::new(),
            locale: String::new(),
            window: None,
            window_pos: None,
            slide_interval_ms: default_interval(),
        }
    }
}

pub(crate) fn settings_path() -> PathBuf {
    app_data_dir(AppDirKind::Config).join("settings.json")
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
        assert!(back.filmstrip);
        assert!(!back.show_unsupported);
        assert!(!back.recursive_search);
        assert!(back.confirm_delete);
        assert!(back.remember_last_dir);
        assert_eq!(back.video_volume, 1.0);
        assert!(!back.video_muted);
        assert!(back.smb_connections.is_empty());
        assert!(back.locale.is_empty());
        assert_eq!(back.slide_interval_ms, 3000);
    }

    #[test]
    fn smb_connections_roundtrip_and_legacy_settings_default() {
        let mut s = Settings::default();
        s.smb_connections.push(SmbConnection {
            host: "nas".into(),
            share: "photos".into(),
            path: "2024".into(),
            domain: "WORKGROUP".into(),
            username: "alice".into(),
            password: "secret".into(),
            guest: false,
        });
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.smb_connections, s.smb_connections);

        let legacy: Settings = serde_json::from_str("{}").unwrap();
        assert!(legacy.smb_connections.is_empty());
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
