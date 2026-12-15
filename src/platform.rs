//! Platform integration: shell, recycle bin, clipboard and wallpaper.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::io_path;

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
    #[cfg(not(windows))]
    {
        if let Some(parent) = path.parent() {
            let _ = Command::new("xdg-open").arg(parent).spawn();
        }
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
    let img = image::open(io_path(path))
        .map_err(|e| e.to_string())?
        .to_rgba8();
    copy_rgba(img)
}

pub(crate) fn copy_image_bytes(bytes: &[u8]) -> Result<(), String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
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
        return Err("文件名无效".into());
    }
    let parent = path.parent().ok_or_else(|| "无法获取父目录".to_string())?;
    let target = parent.join(name);
    if target == path {
        return Ok(target);
    }
    if target.exists() {
        return Err("目标文件已存在".into());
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
            Err("设置壁纸失败".into())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("当前平台暂不支持设置壁纸".into())
    }
}
