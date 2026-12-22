//! Persisted user settings (JSON under the app data directory).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{GridSize, SortType, ThemePref, UiFontPref, WheelMode};
use crate::paths::{AppDirKind, app_data_dir};
use crate::sftp::SftpConnection;
use crate::smb::SmbConnection;
use crate::webdav::WebDavConnection;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub(crate) struct ExternalEditor {
    pub(crate) name: String,
    pub(crate) command: String,
    pub(crate) args_template: String,
}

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
    #[serde(default)]
    pub(crate) webdav_connections: Vec<WebDavConnection>,
    #[serde(default)]
    pub(crate) sftp_connections: Vec<SftpConnection>,
    /// UI language preference: empty = follow system locale, otherwise a
    /// built-in or custom language pack code (e.g. `zh-CN`, `en`, `ja`).
    #[serde(default)]
    pub(crate) locale: String,
    /// UI font size multiplier (1.0 = original design baseline).
    #[serde(default = "default_font_scale")]
    pub(crate) font_scale: f32,
    #[serde(default)]
    pub(crate) ui_font: UiFontPref,
    #[serde(default)]
    pub(crate) window: Option<[f32; 2]>,
    #[serde(default)]
    pub(crate) window_pos: Option<[f32; 2]>,
    #[serde(default = "default_interval")]
    pub(crate) slide_interval_ms: u64,
    #[serde(default)]
    pub(crate) favorites: Vec<PathBuf>,
    #[serde(default)]
    pub(crate) wheel_mode: WheelMode,
    #[serde(default = "default_true")]
    pub(crate) fullscreen_info_overlay: bool,
    #[serde(default)]
    pub(crate) slideshow_shuffle: bool,
    #[serde(default)]
    pub(crate) external_editors: Vec<ExternalEditor>,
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

fn default_font_scale() -> f32 {
    crate::ui::tokens::DEFAULT_FONT_SCALE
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
            webdav_connections: Vec::new(),
            sftp_connections: Vec::new(),
            locale: String::new(),
            font_scale: default_font_scale(),
            ui_font: UiFontPref::Bundled,
            window: None,
            window_pos: None,
            slide_interval_ms: default_interval(),
            favorites: Vec::new(),
            wheel_mode: WheelMode::Zoom,
            fullscreen_info_overlay: true,
            slideshow_shuffle: false,
            external_editors: Vec::new(),
        }
    }
}

fn favorite_key(path: &Path) -> String {
    let norm = crate::paths::normalize_path(path);
    let s = norm.to_string_lossy().to_string();
    #[cfg(any(windows, target_os = "macos"))]
    {
        s.to_lowercase()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        s
    }
}

pub(crate) fn normalize_favorites(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        if seen.insert(favorite_key(&p)) {
            out.push(p);
        }
    }
    out
}

#[allow(dead_code)]
pub(crate) fn favorite_index(favorites: &[PathBuf], path: &Path) -> Option<usize> {
    let key = favorite_key(path);
    favorites.iter().position(|f| favorite_key(f) == key)
}

#[allow(dead_code)]
pub(crate) fn is_favorite(favorites: &[PathBuf], path: &Path) -> bool {
    favorite_index(favorites, path).is_some()
}

#[allow(dead_code)]
pub(crate) fn toggle_favorite(favorites: &mut Vec<PathBuf>, path: &Path) -> bool {
    if let Some(i) = favorite_index(favorites, path) {
        favorites.remove(i);
        false
    } else {
        favorites.push(path.to_path_buf());
        true
    }
}

pub(crate) fn settings_path() -> PathBuf {
    app_data_dir(AppDirKind::Config).join("settings.json")
}

pub(crate) fn load() -> Settings {
    let path = settings_path();
    let mut settings = load_from_path(&path);
    settings.font_scale = crate::ui::tokens::clamp_font_scale(settings.font_scale);
    settings.ui_font = crate::ui::fonts::normalize_ui_font_pref(settings.ui_font);
    settings.favorites = normalize_favorites(settings.favorites);
    if migrate_legacy_remote_passwords(&mut settings)
        && let Err(e) = save(&settings)
    {
        eprintln!("PikoViewer: failed to save migrated settings: {e}");
    }
    settings
}

fn load_from_path(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    match serde_json::from_str(&text) {
        Ok(settings) => settings,
        Err(e) => {
            let backup = path.with_extension("json.corrupt");
            match fs::copy(path, &backup) {
                Ok(_) => eprintln!(
                    "PikoViewer: failed to parse settings.json ({e}); backed up to {} and using defaults",
                    backup.display()
                ),
                Err(backup_err) => eprintln!(
                    "PikoViewer: failed to parse settings.json ({e}); backup failed ({backup_err}); using defaults"
                ),
            }
            Settings::default()
        }
    }
}

/// Move plaintext passwords from legacy `settings.json` files into the OS
/// credential store. Returns whether settings need to be written back.
fn migrate_legacy_remote_passwords(settings: &mut Settings) -> bool {
    let mut changed = false;
    for conn in &mut settings.smb_connections {
        if conn.guest || conn.password.is_empty() {
            continue;
        }
        let key = conn.key();
        let password = std::mem::take(&mut conn.password);
        if crate::secrets::save_password(&key, &password).is_err() {
            eprintln!("PikoViewer: failed to migrate SMB password to the OS credential store");
        }
        // Keep the flag set even after a failed migration so the next connect
        // reports a missing saved password instead of retrying with an empty one.
        conn.password_saved = true;
        changed = true;
    }
    for conn in &mut settings.webdav_connections {
        if conn.password.is_empty() {
            continue;
        }
        let stored = match conn.with_persisted_credentials() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("PikoViewer: failed to migrate WebDAV password: {e}");
                let mut c = conn.normalized();
                c.password.clear();
                c.password_saved = true;
                c
            }
        };
        *conn = stored;
        changed = true;
    }
    for conn in &mut settings.sftp_connections {
        if conn.password.is_empty() {
            continue;
        }
        let stored = match conn.with_persisted_credentials() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("PikoViewer: failed to migrate SFTP password: {e}");
                let mut c = conn.normalized();
                c.password.clear();
                c.password_saved = true;
                c
            }
        };
        *conn = stored;
        changed = true;
    }
    changed
}

pub(crate) fn save(settings: &Settings) -> Result<(), String> {
    let path = settings_path();
    save_to_path(settings, &path)
}

fn save_to_path(settings: &Settings, path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Err("cannot determine config directory".to_string());
    };
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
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
        assert!(back.webdav_connections.is_empty());
        assert!(back.sftp_connections.is_empty());
        assert!(back.locale.is_empty());
        assert_eq!(back.font_scale, crate::ui::tokens::DEFAULT_FONT_SCALE);
        assert_eq!(back.slide_interval_ms, 3000);
        assert!(back.favorites.is_empty());
        assert_eq!(back.wheel_mode, WheelMode::Zoom);
        assert!(back.fullscreen_info_overlay);
        assert!(!back.slideshow_shuffle);
        assert!(back.external_editors.is_empty());
    }

    #[test]
    fn legacy_settings_default_new_fields() {
        let s: Settings = serde_json::from_str(r#"{"locale":"en"}"#).unwrap();
        assert!(s.favorites.is_empty());
        assert_eq!(s.wheel_mode, WheelMode::Zoom);
        assert!(s.fullscreen_info_overlay);
        assert!(!s.slideshow_shuffle);
        assert!(s.external_editors.is_empty());
    }

    #[test]
    fn favorites_normalize_dedup_and_toggle() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        fs::create_dir(&a).unwrap();
        let mut favs = normalize_favorites(vec![a.clone(), a.clone()]);
        assert_eq!(favs.len(), 1);
        assert!(is_favorite(&favs, &a));
        assert_eq!(favorite_index(&favs, &a), Some(0));
        assert!(!toggle_favorite(&mut favs, &a));
        assert!(favs.is_empty());
        assert!(toggle_favorite(&mut favs, &a));
        assert!(is_favorite(&favs, &a));
    }

    #[test]
    fn external_editors_roundtrip() {
        let s = Settings {
            external_editors: vec![ExternalEditor {
                name: "GIMP".into(),
                command: "gimp".into(),
                args_template: "{path}".into(),
            }],
            ..Default::default()
        };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.external_editors, s.external_editors);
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
            password_saved: true,
            guest: false,
        });
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("secret"));
        let back: Settings = serde_json::from_str(&json).unwrap();
        let conn = &back.smb_connections[0];
        assert_eq!(conn.host, "nas");
        assert_eq!(conn.username, "alice");
        assert!(conn.password.is_empty());
        assert!(conn.password_saved);

        let legacy: Settings = serde_json::from_str(
            r#"{"smb_connections":[{"host":"nas","share":"photos","username":"alice","password":"old"}]}"#,
        )
        .unwrap();
        assert_eq!(legacy.smb_connections[0].password, "old");
        assert!(!legacy.smb_connections[0].password_saved);

        let empty: Settings = serde_json::from_str("{}").unwrap();
        assert!(empty.smb_connections.is_empty());
        assert!(empty.webdav_connections.is_empty());
        assert!(empty.sftp_connections.is_empty());
        assert_eq!(legacy.font_scale, crate::ui::tokens::DEFAULT_FONT_SCALE);
        assert_eq!(empty.font_scale, crate::ui::tokens::DEFAULT_FONT_SCALE);
        assert_eq!(legacy.ui_font, UiFontPref::Bundled);
        assert_eq!(empty.ui_font, UiFontPref::Bundled);
    }

    #[test]
    fn webdav_and_sftp_connections_roundtrip_without_plaintext_passwords() {
        let mut s = Settings::default();
        s.webdav_connections.push(crate::webdav::WebDavConnection {
            url: "https://nas.local:5006/dav".into(),
            path: "photos".into(),
            username: "alice".into(),
            password: "dav-secret".into(),
            password_saved: false,
            insecure_tls: true,
        });
        s.sftp_connections.push(crate::sftp::SftpConnection {
            host: "nas.local".into(),
            port: 2222,
            path: "home/alice".into(),
            username: "alice".into(),
            key_path: "~/.ssh/id_ed25519".into(),
            password: "sftp-secret".into(),
            password_saved: true,
        });
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("dav-secret"));
        assert!(!json.contains("sftp-secret"));
        let back: Settings = serde_json::from_str(&json).unwrap();
        let dav = &back.webdav_connections[0];
        assert_eq!(dav.url, "https://nas.local:5006/dav");
        assert_eq!(dav.username, "alice");
        assert!(dav.password.is_empty());
        assert!(dav.insecure_tls);
        let sftp = &back.sftp_connections[0];
        assert_eq!(sftp.port, 2222);
        assert_eq!(sftp.key_path, "~/.ssh/id_ed25519");
        assert!(sftp.password.is_empty());
        assert!(sftp.password_saved);
    }

    #[test]
    fn ui_font_pref_defaults_and_roundtrips() {
        let s = Settings::default();
        assert_eq!(s.ui_font, UiFontPref::Bundled);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.ui_font, UiFontPref::Bundled);
        let custom = Settings {
            ui_font: UiFontPref::Custom("MyFont.otf".into()),
            ..Default::default()
        };
        let back: Settings =
            serde_json::from_str(&serde_json::to_string(&custom).unwrap()).unwrap();
        assert_eq!(back.ui_font, UiFontPref::Custom("MyFont.otf".into()));
        let legacy: Settings = serde_json::from_str(r#"{"locale":"en"}"#).unwrap();
        assert_eq!(legacy.ui_font, UiFontPref::Bundled);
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

    #[test]
    fn corrupt_settings_file_is_backed_up_and_defaults_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, "{ not json").unwrap();

        let loaded = load_from_path(&path);
        assert_eq!(loaded.slide_interval_ms, 3000);
        let backup = path.with_extension("json.corrupt");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{ not json");
    }

    #[test]
    fn save_to_path_writes_atomically_and_reports_errors() {
        let dir = tempfile::tempdir().unwrap();
        let ok_path = dir.path().join("config").join("settings.json");
        let s = Settings {
            locale: "en".into(),
            ..Default::default()
        };
        save_to_path(&s, &ok_path).unwrap();
        let text = fs::read_to_string(&ok_path).unwrap();
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(back.locale, "en");
        assert!(!ok_path.with_extension("json.tmp").exists());

        let blocker = dir.path().join("blocked");
        fs::write(&blocker, b"file").unwrap();
        let bad_path = blocker.join("settings.json");
        assert!(save_to_path(&s, &bad_path).is_err());
    }
}
