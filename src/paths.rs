//! Virtual archive paths and filesystem path helpers.
//!
//! Archive entries use `archive!/inner/path`; the separator is `!/`.

use std::path::{Path, PathBuf};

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

pub(crate) fn split_archive(p: &Path) -> Option<(PathBuf, String)> {
    let s = p.to_string_lossy().to_string();
    let idx = s.find("!/")?;
    let (a, b) = s.split_at(idx);
    let inner = b[1..].trim_start_matches('/').to_string();
    Some((PathBuf::from(a), inner))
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

/// Normalize a path for cache keys: resolve when possible and strip Windows `\\?\`.
pub(crate) fn normalize_path(p: &Path) -> PathBuf {
    match dunce::canonicalize(p) {
        Ok(c) => strip_verbatim(&c),
        Err(_) => strip_verbatim(p),
    }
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

/// Breadcrumb components for a filesystem directory or an archive entry.
pub(crate) fn path_components(current_dir: &Path) -> Vec<PathBuf> {
    if let Some((archive, inner)) = split_archive(current_dir) {
        let mut parts = fs_path_components(&archive);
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
