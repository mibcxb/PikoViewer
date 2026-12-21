//! Platform integration: shell, recycle bin, clipboard and wallpaper.

#[cfg(not(windows))]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::io_path;

/// Filesystem roots shown under "This PC": drive letters on Windows,
/// `/` plus mounted volumes on macOS/Linux.
pub(crate) fn filesystem_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let mut roots = Vec::new();
        for c in b'A'..=b'Z' {
            let p = PathBuf::from(format!("{}:\\", c as char));
            if p.exists() {
                roots.push(p);
            }
        }
        roots
    }
    #[cfg(not(windows))]
    {
        let mut roots = vec![PathBuf::from("/")];
        let push_children = |dir: &Path, roots: &mut Vec<PathBuf>| {
            if let Ok(rd) = fs::read_dir(dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        roots.push(p);
                    }
                }
            }
        };
        #[cfg(target_os = "macos")]
        {
            push_children(Path::new("/Volumes"), &mut roots);
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if let Some(user) = std::env::var_os("USER") {
                push_children(&Path::new("/media").join(&user), &mut roots);
                push_children(&Path::new("/run/media").join(&user), &mut roots);
            }
            push_children(Path::new("/mnt"), &mut roots);
        }
        roots.sort();
        roots.dedup();
        roots
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn xdg_user_dir(key: &str, fallback: &str) -> PathBuf {
    let home = crate::fs_scan::home_dir();
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    if let Ok(text) = fs::read_to_string(config_dir.join("user-dirs.dirs")) {
        for line in text.lines() {
            let line = line.trim();
            if let Some(value) = line
                .strip_prefix(key)
                .and_then(|rest| rest.trim_start().strip_prefix('='))
            {
                let value = value.trim().trim_matches('"');
                if let Some(rel) = value.strip_prefix("$HOME/") {
                    return home.join(rel);
                }
                if value == "$HOME" {
                    return home;
                }
                if value.starts_with('/') {
                    return PathBuf::from(value);
                }
            }
        }
    }
    home.join(fallback)
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn xdg_user_dir(_key: &str, fallback: &str) -> PathBuf {
    crate::fs_scan::home_dir().join(fallback)
}

pub(crate) fn pictures_dir() -> PathBuf {
    xdg_user_dir("XDG_PICTURES_DIR", "Pictures")
}

pub(crate) fn desktop_dir() -> PathBuf {
    xdg_user_dir("XDG_DESKTOP_DIR", "Desktop")
}

pub(crate) fn downloads_dir() -> PathBuf {
    xdg_user_dir("XDG_DOWNLOAD_DIR", "Downloads")
}

/// Virtual desktop bounds in egui points: `[x, y, width, height]`.
pub(crate) fn virtual_screen_points(scale: f32) -> Option<[f32; 4]> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
        };
        let scale = if scale > 0.0 { scale } else { 1.0 };
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN) as f32 / scale;
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN) as f32 / scale;
            let w = GetSystemMetrics(SM_CXVIRTUALSCREEN) as f32 / scale;
            let h = GetSystemMetrics(SM_CYVIRTUALSCREEN) as f32 / scale;
            if w > 0.0 && h > 0.0 {
                return Some([x, y, w, h]);
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        let _ = scale;
        None
    }
}

pub(crate) fn reveal_in_explorer(path: &Path) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,\"{}\"", path.display()))
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg("-R").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(path);
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

pub(crate) fn open_with_default(path: &Path) -> Result<(), String> {
    opener::open(io_path(path)).map_err(|e| e.to_string())
}

pub(crate) fn copy_text(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text.to_string()).map_err(|e| e.to_string())
}

pub(crate) fn copy_image(path: &Path) -> Result<(), String> {
    let img = crate::decode::load_local_image_limited(path)
        .ok_or_else(|| crate::i18n::t("无法解码该文件").to_string())?
        .to_rgba8();
    copy_rgba(img)
}

pub(crate) fn copy_image_bytes(bytes: &[u8]) -> Result<(), String> {
    let img = crate::decode::load_bytes_image_limited(bytes)
        .ok_or_else(|| crate::i18n::t("无法解码该文件").to_string())?
        .to_rgba8();
    copy_rgba(img)
}

fn copy_rgba(img: image::RgbaImage) -> Result<(), String> {
    let (w, h) = img.dimensions();
    let data = arboard::ImageData {
        width: w as usize,
        height: h as usize,
        bytes: std::borrow::Cow::Owned(img.into_raw()),
    };
    let mut last_err = String::new();
    for _ in 0..3 {
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_image(data.clone())) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = e.to_string();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    Err(last_err)
}

pub(crate) fn delete_to_trash(paths: &[PathBuf]) -> Result<(), String> {
    for p in paths {
        trash::delete(io_path(p)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn rename_file(path: &Path, new_name: &str) -> Result<PathBuf, String> {
    let name = new_name.trim();
    if name.is_empty() || name.contains(['/', '\\']) {
        return Err(crate::i18n::t("文件名无效"));
    }
    let parent = path
        .parent()
        .ok_or_else(|| crate::i18n::t("无法获取父目录").to_string())?;
    let target = parent.join(name);
    if target == path {
        return Ok(target);
    }
    if target.exists()
        && crate::paths::normalize_path(&target) != crate::paths::normalize_path(path)
    {
        return Err(crate::i18n::t("目标文件已存在"));
    }
    std::fs::rename(io_path(path), io_path(&target)).map_err(|e| e.to_string())?;
    Ok(target)
}

pub(crate) fn set_wallpaper(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = io_path(path)
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        const SPI_SETDESKWALLPAPER: u32 = 0x0014;
        const SPIF_UPDATEINIFILE: u32 = 0x01;
        const SPIF_SENDCHANGE: u32 = 0x02;
        let ok = unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                wide.as_ptr() as *mut std::ffi::c_void,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(crate::i18n::t("设置壁纸失败"))
        }
    }
    #[cfg(target_os = "macos")]
    {
        let escaped = path
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let script = format!(
            "tell application \"Finder\" to set desktop picture to POSIX file \"{}\"",
            escaped
        );
        let out = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(crate::i18n::t("设置壁纸失败"))
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::fmt::Write;
        let path_str = path.to_string_lossy();
        let mut uri = String::from("file://");
        for b in path_str.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
                uri.push(b as char);
            } else {
                let _ = write!(uri, "%{:02X}", b);
            }
        }
        let gsettings = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
            .status();
        if matches!(gsettings, Ok(s) if s.success()) {
            return Ok(());
        }
        let feh = Command::new("feh")
            .args(["--bg-scale", path_str.as_ref()])
            .status();
        if matches!(feh, Ok(s) if s.success()) {
            return Ok(());
        }
        Err(crate::i18n::t("当前桌面环境暂不支持设置壁纸"))
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = path;
        Err(crate::i18n::t("当前平台暂不支持设置壁纸"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_and_quick_dirs_resolve() {
        assert!(!filesystem_roots().is_empty());
        assert!(pictures_dir().is_absolute());
        assert!(desktop_dir().is_absolute());
        assert!(downloads_dir().is_absolute());
    }

    #[test]
    fn rename_allows_case_only_rename() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.jpg");
        std::fs::write(&path, b"x").unwrap();
        let renamed = rename_file(&path, "PHOTO.JPG").unwrap();
        assert!(renamed.exists());
        assert_eq!(renamed.parent(), Some(dir.path()));
    }
}
