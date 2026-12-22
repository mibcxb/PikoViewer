//! Virtual archive paths and filesystem path helpers.
//!
//! Internally archive entries use `archive\0/inner/path`. The leading NUL byte
//! cannot occur in real OS filenames, so the separator is unambiguous even when
//! a real Unix path or an archive entry contains the visible `!/` sequence.
//! User-facing text uses `!/` (see [`display_path`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use crate::remote;

const ARCHIVE_SEP: &str = "\0/";

fn sanitize_inner(s: &str) -> String {
    s.replace('\0', "")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ArcFormat {
    Zip,
    SevenZ,
    Tar,
    TarGz,
    TarBz2,
    TarXz,
}

pub(crate) fn is_archive_ext(path: &Path) -> bool {
    arc_format(path).is_some()
}

pub(crate) fn is_archive_entry(p: &Path) -> bool {
    p.to_string_lossy().contains('\0')
}

/// Split `outer.zip\0/inner.zip\0/dir/file` into the innermost archive path
/// (`outer.zip\0/inner.zip`) and the entry path inside it (`dir/file`).
pub(crate) fn split_archive(p: &Path) -> Option<(PathBuf, String)> {
    let s = p.to_string_lossy();
    let idx = s.rfind(ARCHIVE_SEP)?;
    let archive = PathBuf::from(&s[..idx]);
    let inner = s[idx + ARCHIVE_SEP.len()..]
        .trim_start_matches('/')
        .to_string();
    Some((archive, inner))
}

/// Join an archive path and an entry path inside it using the internal
/// unambiguous separator.
pub(crate) fn archive_join_inner(archive: &Path, inner: &str) -> PathBuf {
    let inner = inner.trim_matches('/');
    if inner.is_empty() {
        archive_root_dir(archive)
    } else {
        PathBuf::from(format!(
            "{}{}{}",
            archive.display(),
            ARCHIVE_SEP,
            sanitize_inner(inner)
        ))
    }
}

/// For a nested archive (`outer.zip!/sub/inner.zip`), return the directory
/// that contains it (`outer.zip!/sub` or `outer.zip!/`). `None` for a real file.
pub(crate) fn archive_entry_parent(archive: &Path) -> Option<PathBuf> {
    let (outer, entry) = split_archive(archive)?;
    let t = entry.trim_end_matches('/');
    Some(match t.rfind('/') {
        Some(i) => archive_join_inner(&outer, &t[..i]),
        None => archive_root_dir(&outer),
    })
}

pub(crate) fn archive_root_dir(archive: &Path) -> PathBuf {
    PathBuf::from(format!("{}{}", archive.display(), ARCHIVE_SEP))
}

pub(crate) fn archive_entry_path(archive: &Path, inner: &str, name: &str) -> PathBuf {
    let inner = inner.trim_matches('/');
    let name = name.trim_matches('/');
    let rel = if inner.is_empty() {
        sanitize_inner(name)
    } else {
        format!("{}/{}", sanitize_inner(inner), sanitize_inner(name))
    };
    archive_join_inner(archive, &rel)
}

pub(crate) fn arc_format(path: &Path) -> Option<ArcFormat> {
    let name = path.file_name()?.to_str()?.to_lowercase();
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        Some(ArcFormat::TarGz)
    } else if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") {
        Some(ArcFormat::TarBz2)
    } else if name.ends_with(".tar.xz") || name.ends_with(".txz") {
        Some(ArcFormat::TarXz)
    } else if name.ends_with(".tar") {
        Some(ArcFormat::Tar)
    } else if name.ends_with(".zip") {
        Some(ArcFormat::Zip)
    } else if name.ends_with(".7z") {
        Some(ArcFormat::SevenZ)
    } else {
        None
    }
}

/// Filesystem path components, from the drive root to the full path.
pub(crate) fn fs_path_components(p: &Path) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    let base: Option<PathBuf> = {
        use std::path::Component;
        match p.components().next() {
            Some(Component::Prefix(prefix)) => {
                let mut root = PathBuf::from(prefix.as_os_str());
                root.push(std::path::MAIN_SEPARATOR_STR);
                Some(root)
            }
            Some(Component::RootDir) => Some(PathBuf::from(std::path::MAIN_SEPARATOR_STR)),
            _ => None,
        }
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
    if is_archive_entry(p) || remote::is_remote_path(p) {
        return strip_verbatim(p);
    }
    match dunce::canonicalize(p) {
        Ok(c) => strip_verbatim(&c),
        Err(_) => strip_verbatim(p),
    }
}

fn lexical_clean(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                } else {
                    out.push(comp.as_os_str());
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Lexical path key (no filesystem resolution) for candidate conflict checks.
pub(crate) fn lexical_key(path: &Path) -> String {
    let norm = lexical_clean(path);
    let s = norm.to_string_lossy().replace('\\', "/");
    #[cfg(any(windows, target_os = "macos"))]
    let s = s.to_lowercase();
    s.trim_end_matches('/').to_string()
}

/// Normalized path key for equality checks across equivalent local spellings.
pub(crate) fn normalized_key(path: &Path) -> String {
    lexical_key(&normalize_path(path))
}

/// Text form for cache keys / texture ids: internal archive separators become
/// the human-readable `!/` sequence again (keeps existing cache keys valid and
/// avoids NUL bytes in SQLite text).
pub(crate) fn key_text(p: &Path) -> String {
    p.to_string_lossy().replace('\0', "!")
}

/// Unique temporary file path inside `dir`, safe across concurrent threads and
/// separate PikoViewer processes sharing the same cache directory.
pub(crate) fn unique_temp_file(dir: &Path, hash: &str) -> PathBuf {
    static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);
    dir.join(format!(
        "{}.{}.{}.tmp",
        hash,
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ))
}

/// Reserve a collision-safe temporary file path in `dir` by creating it exclusively.
pub(crate) fn reserve_temp_file(dir: &Path, hash: &str) -> Option<PathBuf> {
    for _ in 0..1024 {
        let path = unique_temp_file(dir, hash);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(io_path(&path))
        {
            Ok(_) => return Some(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

/// Windows long-path safe path for real filesystem I/O. Paths longer than the
/// legacy MAX_PATH limit are converted to extended-length (`\\?\`) form.
/// Virtual archive paths are returned unchanged.
pub(crate) fn io_path(p: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let s = p.to_string_lossy();
        if p.is_absolute()
            && s.len() >= 240
            && !s.starts_with(r"\\?\")
            && !is_archive_entry(p)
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
    if remote::is_remote_path(p) {
        let m = remote::cached_metadata(p)?;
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
    if remote::is_remote_path(p) {
        return remote::read_file(p);
    }
    std::fs::read(io_path(p)).ok().map(Arc::new)
}

pub(crate) fn is_dir(p: &Path) -> bool {
    file_stat(p).is_some_and(|m| m.is_dir)
}

pub(crate) fn is_file(p: &Path) -> bool {
    file_stat(p).is_some_and(|m| !m.is_dir)
}

pub(crate) fn is_local_path(p: &Path) -> bool {
    !is_archive_entry(p) && !remote::is_remote_path(p)
}

pub(crate) fn is_local_dir(p: &Path) -> bool {
    is_local_path(p) && is_dir(p)
}

pub(crate) fn is_local_file(p: &Path) -> bool {
    is_local_path(p) && is_file(p)
}

pub(crate) fn display_path(p: &Path) -> String {
    if remote::is_remote_path(p) {
        remote::display_path(p)
    } else {
        key_text(p)
    }
}

/// Breadcrumb components for a filesystem directory, SMB path or archive entry.
pub(crate) fn path_components(current_dir: &Path) -> Vec<PathBuf> {
    if remote::is_remote_path(current_dir) {
        return remote::session_path_components(current_dir);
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
            parts.push(archive_join_inner(&archive, &acc));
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
    fn archive_format_detects_zip_7z_and_tar_family() {
        let cases = [
            ("a.zip", Some(ArcFormat::Zip)),
            ("a.ZIP", Some(ArcFormat::Zip)),
            ("a.7z", Some(ArcFormat::SevenZ)),
            ("a.tar", Some(ArcFormat::Tar)),
            ("a.tar.gz", Some(ArcFormat::TarGz)),
            ("a.TGZ", Some(ArcFormat::TarGz)),
            ("a.tar.bz2", Some(ArcFormat::TarBz2)),
            ("a.tbz2", Some(ArcFormat::TarBz2)),
            ("a.tar.xz", Some(ArcFormat::TarXz)),
            ("a.txz", Some(ArcFormat::TarXz)),
            ("a.gz", None),
            ("a.bz2", None),
            ("a.xz", None),
            ("a.txt", None),
        ];
        for (name, want) in cases {
            let p = std::path::Path::new(name);
            assert_eq!(arc_format(p), want, "{name}");
            assert_eq!(is_archive_ext(p), want.is_some(), "{name}");
        }
    }

    #[test]
    fn normalized_key_collapses_dot_segments_for_missing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        let direct = dir.path().join("missing.png");
        let dotted = sub.join("..").join("missing.png");
        assert_eq!(normalized_key(&direct), normalized_key(&dotted));
    }

    #[test]
    fn normalized_key_preserves_leading_parent_segments() {
        let leading = PathBuf::from("..").join("..").join("a");
        assert_ne!(normalized_key(&leading), normalized_key(Path::new("a")));
        let trailing = PathBuf::from("a").join("..").join("..").join("b");
        let parent = PathBuf::from("..").join("b");
        assert_eq!(normalized_key(&trailing), normalized_key(&parent));
    }

    #[test]
    fn split_archive_parses_inner_path() {
        let entry = archive_entry_path(Path::new(r"C:\pics\a.zip"), "sub", "b.png");
        let (archive, inner) = split_archive(&entry).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "sub/b.png");
        assert_eq!(display_path(&entry), r"C:\pics\a.zip!/sub/b.png");
    }

    #[test]
    fn split_archive_accepts_archive_root() {
        let root = archive_root_dir(Path::new(r"C:\pics\a.zip"));
        let (archive, inner) = split_archive(&root).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "");
        assert_eq!(display_path(&root), r"C:\pics\a.zip!/");
    }

    #[test]
    fn split_archive_rejects_plain_path_and_visible_separator_is_unambiguous() {
        assert!(split_archive(Path::new(r"C:\pics\b.png")).is_none());
        assert!(!is_archive_entry(Path::new(r"/pics/a.zip!/b.png")));
        assert!(split_archive(Path::new(r"/pics/a.zip!/b.png")).is_none());
    }

    #[test]
    fn archive_entry_path_joins_root_and_subdir() {
        let a = Path::new("a.zip");
        let root_entry = archive_entry_path(a, "", "b.png");
        assert_eq!(
            root_entry,
            PathBuf::from(format!("a.zip{ARCHIVE_SEP}b.png"))
        );
        assert!(is_archive_entry(&root_entry));
        let sub_entry = archive_entry_path(a, "sub/", "c.png");
        assert_eq!(
            sub_entry,
            PathBuf::from(format!("a.zip{ARCHIVE_SEP}sub/c.png"))
        );
        assert_eq!(
            split_archive(&sub_entry),
            Some((PathBuf::from("a.zip"), "sub/c.png".to_string()))
        );
    }

    #[test]
    fn archive_entries_keep_bang_slash_components_distinct() {
        let archive = Path::new("/home/me/weird!/a!.zip");
        let entry = archive_entry_path(archive, "dir!", "photo.png");
        assert!(is_archive_entry(&entry));
        assert_eq!(
            split_archive(&entry),
            Some((archive.to_path_buf(), "dir!/photo.png".to_string()))
        );
        let nested = archive_entry_path(&entry, "", "inner.zip");
        let (outer, inner) = split_archive(&nested).unwrap();
        assert_eq!(outer, entry);
        assert_eq!(inner, "inner.zip");
        assert_eq!(
            display_path(&nested),
            "/home/me/weird!/a!.zip!/dir!/photo.png!/inner.zip"
        );
    }

    #[test]
    fn archive_entry_path_sanitizes_nul_in_entry_names() {
        let entry = archive_entry_path(Path::new("a.zip"), "dir\0x", "b\0.png");
        let (archive, inner) = split_archive(&entry).unwrap();
        assert_eq!(archive, PathBuf::from("a.zip"));
        assert_eq!(inner, "dirx/b.png");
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

    #[cfg(windows)]
    #[test]
    fn fs_path_components_handles_unc_path() {
        assert_eq!(
            fs_path_components(Path::new(r"\\server\share\dir")),
            vec![
                PathBuf::from(r"\\server\share\"),
                PathBuf::from(r"\\server\share\dir"),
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
        let root = archive_root_dir(Path::new(r"C:\pics\a.zip"));
        let sub = archive_join_inner(Path::new(r"C:\pics\a.zip"), "sub");
        assert_eq!(display_path(&sub), r"C:\pics\a.zip!/sub");
        assert_eq!(
            path_components(&sub),
            vec![PathBuf::from(r"C:\"), PathBuf::from(r"C:\pics"), root, sub,]
        );
    }

    #[test]
    fn split_archive_nested_uses_innermost_archive() {
        let nested = archive_entry_path(Path::new(r"C:\pics\outer.zip"), "sub", "inner.zip");
        let deep = archive_entry_path(&nested, "dir", "a.png");
        let (archive, inner) = split_archive(&deep).unwrap();
        assert_eq!(archive, nested);
        assert_eq!(inner, "dir/a.png");
        let nested_root = archive_root_dir(&nested);
        let (archive, inner) = split_archive(&nested_root).unwrap();
        assert_eq!(archive, nested);
        assert_eq!(inner, "");
        assert_eq!(
            display_path(&deep),
            r"C:\pics\outer.zip!/sub/inner.zip!/dir/a.png"
        );
    }

    #[test]
    fn archive_entry_parent_walks_nested_archives() {
        let inner_archive = archive_entry_path(Path::new(r"C:\pics\outer.zip"), "", "inner.zip");
        assert_eq!(
            archive_entry_parent(&inner_archive),
            Some(archive_root_dir(Path::new(r"C:\pics\outer.zip")))
        );
        let sub_archive = archive_entry_path(Path::new(r"C:\pics\outer.zip"), "sub", "inner.zip");
        assert_eq!(
            archive_entry_parent(&sub_archive),
            Some(archive_join_inner(Path::new(r"C:\pics\outer.zip"), "sub"))
        );
        assert_eq!(archive_entry_parent(Path::new(r"C:\pics\a.zip")), None);
    }

    #[cfg(windows)]
    #[test]
    fn nested_archive_path_components() {
        let nested = archive_entry_path(Path::new(r"C:\pics\outer.zip"), "sub", "inner.zip");
        let deep = archive_join_inner(&nested, "dir");
        assert_eq!(
            path_components(&deep),
            vec![
                PathBuf::from(r"C:\"),
                PathBuf::from(r"C:\pics"),
                archive_root_dir(Path::new(r"C:\pics\outer.zip")),
                archive_join_inner(Path::new(r"C:\pics\outer.zip"), "sub"),
                archive_root_dir(&nested),
                deep,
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
        let virtual_p = archive_entry_path(Path::new(&"x".repeat(260)), "", "a.jpg");
        assert_eq!(io_path(&virtual_p), virtual_p);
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

    #[test]
    fn local_path_helpers_reject_archive_entries() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("photo.jpg");
        std::fs::write(&file, b"x").unwrap();
        assert!(is_local_path(&file));
        assert!(is_local_file(&file));
        assert!(is_local_dir(dir.path()));
        let archive_entry = archive_join_inner(&dir.path().join("x.zip"), "inner/a.jpg");
        assert!(!is_local_path(&archive_entry));
        assert!(!is_local_file(&archive_entry));
        assert!(!is_local_dir(&archive_entry));
    }
}
