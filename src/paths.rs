//! Virtual archive paths and filesystem path helpers.
//!
//! Archive entries use `archive!/inner/path`; the separator is `!/`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use crate::smb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ArcFormat {
    Zip,
    SevenZ,
}

pub(crate) fn is_archive_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "zip" | "7z"
    )
}

pub(crate) fn is_archive_entry(p: &Path) -> bool {
    p.to_string_lossy().contains("!/")
}

/// Split `outer.zip!/inner.zip!/dir/file` into the innermost archive path
/// (`outer.zip!/inner.zip`) and the entry path inside it (`dir/file`).
pub(crate) fn split_archive(p: &Path) -> Option<(PathBuf, String)> {
    let s = p.to_string_lossy().to_string();
    let idx = s.rfind("!/")?;
    let (a, b) = s.split_at(idx);
    let inner = b[2..].trim_start_matches('/').to_string();
    Some((PathBuf::from(a), inner))
}

/// For a nested archive (`outer.zip!/sub/inner.zip`), return the directory
/// that contains it (`outer.zip!/sub` or `outer.zip!/`). `None` for a real file.
pub(crate) fn archive_entry_parent(archive: &Path) -> Option<PathBuf> {
    let (outer, entry) = split_archive(archive)?;
    let t = entry.trim_end_matches('/');
    Some(match t.rfind('/') {
        Some(i) => PathBuf::from(format!("{}!/{}", outer.display(), &t[..i])),
        None => archive_root_dir(&outer),
    })
}

pub(crate) fn archive_root_dir(archive: &Path) -> PathBuf {
    PathBuf::from(format!("{}!/", archive.display()))
}

pub(crate) fn archive_entry_path(archive: &Path, inner: &str, name: &str) -> PathBuf {
    if inner.is_empty() {
        PathBuf::from(format!("{}!/{}", archive.display(), name))
    } else {
        PathBuf::from(format!(
            "{}!/{}/{}",
            archive.display(),
            inner.trim_end_matches('/'),
            name
        ))
    }
}

pub(crate) fn arc_format(path: &Path) -> Option<ArcFormat> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "zip" => Some(ArcFormat::Zip),
        "7z" => Some(ArcFormat::SevenZ),
        _ => None,
    }
}

/// Filesystem path components, from the drive root to the full path.
pub(crate) fn fs_path_components(p: &Path) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    let base: Option<PathBuf> = {
        let s = p.to_string_lossy().to_string();
        s.split(':')
            .next()
            .map(|d| PathBuf::from(format!("{}:\\", d)))
    };
    #[cfg(not(windows))]
    let base: Option<PathBuf> = Some(PathBuf::from("/"));
    if let Some(mut b) = base {
        parts.push(b.clone());
        for comp in p.components().skip(1) {
            if let std::path::Component::Normal(c) = comp {
                b.push(c);
                parts.push(b.clone());
            }
        }
    }
    parts
}

#[cfg(any(windows, all(unix, not(target_os = "macos"))))]
fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[derive(Clone, Copy)]
pub(crate) enum AppDirKind {
    Config,
    Cache,
}

#[cfg(windows)]
fn app_dir_named(_kind: AppDirKind, name: &str) -> PathBuf {
    env_dir("APPDATA")
        .map(|base| base.join(name))
        .unwrap_or_else(|| crate::fs_scan::home_dir().join(format!(".{name}")))
}

#[cfg(target_os = "macos")]
fn app_dir_named(kind: AppDirKind, name: &str) -> PathBuf {
    let base = match kind {
        AppDirKind::Config => "Library/Application Support",
        AppDirKind::Cache => "Library/Caches",
    };
    crate::fs_scan::home_dir().join(base).join(name)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn app_dir_named(kind: AppDirKind, name: &str) -> PathBuf {
    let (env_name, fallback) = match kind {
        AppDirKind::Config => ("XDG_CONFIG_HOME", ".config"),
        AppDirKind::Cache => ("XDG_CACHE_HOME", ".cache"),
    };
    env_dir(env_name)
        .unwrap_or_else(|| crate::fs_scan::home_dir().join(fallback))
        .join(name)
}

#[cfg(not(any(windows, unix)))]
fn app_dir_named(_kind: AppDirKind, _name: &str) -> PathBuf {
    crate::fs_scan::home_dir().join(".PikoViewer")
}

const APP_DIR_NAME: &str = "PikoViewer";
const LEGACY_APP_DIR_NAME: &str = "rImageViewer";

/// Portable mode is enabled by placing an empty `portable.flag` next to the
/// executable (same convention as winapp-updater). Data is then stored in a
/// `data/` folder beside the executable, with cache files under `data/cache`.
fn portable_dir_for(exe: &Path) -> Option<PathBuf> {
    let base = exe.parent()?;
    base.join("portable.flag")
        .is_file()
        .then(|| base.join("data"))
}

fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    portable_dir_for(&exe)
}

pub(crate) fn is_portable() -> bool {
    portable_root().is_some()
}

fn app_dir(kind: AppDirKind) -> PathBuf {
    if let Some(root) = portable_root() {
        return match kind {
            AppDirKind::Config => root,
            AppDirKind::Cache => root.join("cache"),
        };
    }
    app_dir_named(kind, APP_DIR_NAME)
}

/// Per-user application data directory (settings or thumbnail cache).
pub(crate) fn app_data_dir(kind: AppDirKind) -> PathBuf {
    app_dir(kind)
}

/// Move settings/cache from the old working name on first launch after rename.
pub(crate) fn migrate_legacy_data() {
    if is_portable() {
        return;
    }
    for kind in [AppDirKind::Config, AppDirKind::Cache] {
        let new = app_dir(kind);
        if new.exists() {
            continue;
        }
        let old = app_dir_named(kind, LEGACY_APP_DIR_NAME);
        if old.exists() {
            if let Some(parent) = new.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::rename(&old, &new).is_err() {
                let _ = std::fs::create_dir_all(&new);
                if let Ok(entries) = std::fs::read_dir(&old) {
                    for entry in entries.flatten() {
                        let _ = std::fs::copy(entry.path(), new.join(entry.file_name()));
                    }
                }
            }
        }
    }
}

/// Normalize a path for cache keys: resolve when possible and strip Windows `\\?\`.
pub(crate) fn normalize_path(p: &Path) -> PathBuf {
    match dunce::canonicalize(p) {
        Ok(c) => strip_verbatim(&c),
        Err(_) => strip_verbatim(p),
    }
}

/// Windows long-path safe path for real filesystem I/O. Paths longer than the
/// legacy MAX_PATH limit are converted to extended-length (`\\?\`) form.
/// Virtual archive paths (`*.zip!/...`) are returned unchanged.
pub(crate) fn io_path(p: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let s = p.to_string_lossy();
        if p.is_absolute()
            && s.len() >= 240
            && !s.starts_with(r"\\?\")
            && !s.contains("!/")
            && !s.contains('/')
            && !s.contains("..")
        {
            if let Some(unc) = s.strip_prefix(r"\\") {
                return PathBuf::from(format!(r"\\?\UNC\{}", unc));
            }
            return PathBuf::from(format!(r"\\?\{}", s));
        }
    }
    p.to_path_buf()
}

pub(crate) fn strip_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        if rest.len() >= 2 && rest.as_bytes().get(1) == Some(&b':') {
            return PathBuf::from(rest);
        }
        if let Some(unc) = rest.strip_prefix("UNC\\") {
            return PathBuf::from(format!(r"\\{}", unc));
        }
    }
    p.to_path_buf()
}

#[derive(Clone, Debug)]
pub(crate) struct FileStat {
    pub(crate) len: u64,
    pub(crate) modified: Option<SystemTime>,
    pub(crate) created: Option<SystemTime>,
    pub(crate) is_dir: bool,
}

/// Metadata for a local file or connected SMB path.
pub(crate) fn file_stat(p: &Path) -> Option<FileStat> {
    if smb::is_smb_path(p) {
        let m = smb::cached_metadata(p)?;
        return Some(FileStat {
            len: m.len,
            modified: m.modified,
            created: m.created,
            is_dir: m.is_dir,
        });
    }
    let meta = std::fs::metadata(io_path(p)).ok()?;
    Some(FileStat {
        len: meta.len(),
        modified: meta.modified().ok(),
        created: meta.created().ok(),
        is_dir: meta.is_dir(),
    })
}

/// Read full file bytes for a local file or connected SMB path.
pub(crate) fn file_bytes(p: &Path) -> Option<Arc<Vec<u8>>> {
    if smb::is_smb_path(p) {
        return smb::read_file(p);
    }
    std::fs::read(io_path(p)).ok().map(Arc::new)
}

pub(crate) fn is_dir(p: &Path) -> bool {
    file_stat(p).is_some_and(|m| m.is_dir)
}

pub(crate) fn is_file(p: &Path) -> bool {
    file_stat(p).is_some_and(|m| !m.is_dir)
}

pub(crate) fn display_path(p: &Path) -> String {
    if smb::is_smb_path(p) {
        smb::display_path(p)
    } else {
        p.to_string_lossy().to_string()
    }
}

/// Breadcrumb components for a filesystem directory, SMB path or archive entry.
pub(crate) fn path_components(current_dir: &Path) -> Vec<PathBuf> {
    if smb::is_smb_path(current_dir) {
        return smb::session_path_components(current_dir);
    }
    if let Some((archive, inner)) = split_archive(current_dir) {
        let mut parts = path_components(&archive);
        if let Some(last) = parts.pop() {
            parts.push(archive_root_dir(&last));
        }
        let mut acc = String::new();
        for comp in inner.split('/').filter(|c| !c.is_empty()) {
            acc = if acc.is_empty() {
                comp.to_string()
            } else {
                format!("{}/{}", acc, comp)
            };
            parts.push(PathBuf::from(format!("{}!/{}", archive.display(), acc)));
        }
        parts
    } else {
        fs_path_components(current_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_archive_parses_inner_path() {
        let (archive, inner) = split_archive(Path::new(r"C:\pics\a.zip!/sub/b.png")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "sub/b.png");
    }

    #[test]
    fn split_archive_accepts_archive_root() {
        let (archive, inner) = split_archive(Path::new(r"C:\pics\a.zip!/")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "");
    }

    #[test]
    fn split_archive_rejects_plain_path() {
        assert!(split_archive(Path::new(r"C:\pics\b.png")).is_none());
    }

    #[test]
    fn archive_entry_path_joins_root_and_subdir() {
        let a = Path::new("a.zip");
        assert_eq!(
            archive_entry_path(a, "", "b.png"),
            PathBuf::from("a.zip!/b.png")
        );
        assert_eq!(
            archive_entry_path(a, "sub/", "c.png"),
            PathBuf::from("a.zip!/sub/c.png")
        );
    }

    #[cfg(windows)]
    #[test]
    fn fs_path_components_walks_from_drive_root() {
        assert_eq!(
            fs_path_components(Path::new(r"C:\pics\sub")),
            vec![
                PathBuf::from(r"C:\"),
                PathBuf::from(r"C:\pics"),
                PathBuf::from(r"C:\pics\sub"),
            ]
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn fs_path_components_walks_from_root_unix() {
        assert_eq!(
            fs_path_components(Path::new("/home/me/pics")),
            vec![
                PathBuf::from("/"),
                PathBuf::from("/home"),
                PathBuf::from("/home/me"),
                PathBuf::from("/home/me/pics"),
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn archive_path_components_include_root_and_inner() {
        assert_eq!(
            path_components(Path::new(r"C:\pics\a.zip!/sub")),
            vec![
                PathBuf::from(r"C:\"),
                PathBuf::from(r"C:\pics"),
                PathBuf::from(r"C:\pics\a.zip!/"),
                PathBuf::from(r"C:\pics\a.zip!/sub"),
            ]
        );
    }

    #[test]
    fn split_archive_nested_uses_innermost_archive() {
        let (archive, inner) =
            split_archive(Path::new(r"C:\pics\outer.zip!/sub/inner.zip!/dir/a.png")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\outer.zip!/sub/inner.zip"));
        assert_eq!(inner, "dir/a.png");
        let (archive, inner) = split_archive(Path::new(r"C:\pics\outer.zip!/inner.zip!/")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\outer.zip!/inner.zip"));
        assert_eq!(inner, "");
    }

    #[test]
    fn archive_entry_parent_walks_nested_archives() {
        assert_eq!(
            archive_entry_parent(Path::new(r"C:\pics\outer.zip!/inner.zip")),
            Some(PathBuf::from(r"C:\pics\outer.zip!/"))
        );
        assert_eq!(
            archive_entry_parent(Path::new(r"C:\pics\outer.zip!/sub/inner.zip")),
            Some(PathBuf::from(r"C:\pics\outer.zip!/sub"))
        );
        assert_eq!(archive_entry_parent(Path::new(r"C:\pics\a.zip")), None);
    }

    #[cfg(windows)]
    #[test]
    fn nested_archive_path_components() {
        assert_eq!(
            path_components(Path::new(r"C:\pics\outer.zip!/sub/inner.zip!/dir")),
            vec![
                PathBuf::from(r"C:\"),
                PathBuf::from(r"C:\pics"),
                PathBuf::from(r"C:\pics\outer.zip!/"),
                PathBuf::from(r"C:\pics\outer.zip!/sub"),
                PathBuf::from(r"C:\pics\outer.zip!/sub/inner.zip!/"),
                PathBuf::from(r"C:\pics\outer.zip!/sub/inner.zip!/dir"),
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn io_path_prefixes_only_long_absolute_paths() {
        let short = Path::new(r"C:\pics\a.jpg");
        assert_eq!(io_path(short), short);
        let long = format!(r"C:\{}\a.jpg", "x".repeat(260));
        let p = io_path(Path::new(&long));
        assert!(p.to_string_lossy().starts_with(r"\\?\C:\"));
        assert_eq!(strip_verbatim(&p), PathBuf::from(&long));
        let virtual_p = format!("{}!/a.jpg", "x".repeat(260));
        assert_eq!(io_path(Path::new(&virtual_p)), PathBuf::from(&virtual_p));
    }

    #[test]
    fn portable_marker_uses_data_beside_the_executable() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("PikoViewer.exe");
        std::fs::write(&exe, b"").unwrap();
        assert!(portable_dir_for(&exe).is_none());
        std::fs::write(dir.path().join("portable.flag"), b"").unwrap();
        assert_eq!(portable_dir_for(&exe), Some(dir.path().join("data")));
    }

    #[test]
    fn app_dirs_end_with_app_folder() {
        for kind in [AppDirKind::Config, AppDirKind::Cache] {
            assert!(app_data_dir(kind).to_string_lossy().ends_with("PikoViewer"));
        }
    }

    #[test]
    fn strip_verbatim_removes_windows_prefix() {
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\C:\pics\a.jpg")),
            PathBuf::from(r"C:\pics\a.jpg")
        );
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\UNC\srv\share\a.jpg")),
            PathBuf::from(r"\\srv\share\a.jpg")
        );
        assert_eq!(
            strip_verbatim(Path::new(r"C:\pics\a.jpg")),
            PathBuf::from(r"C:\pics\a.jpg")
        );
    }
}
