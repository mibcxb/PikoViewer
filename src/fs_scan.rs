//! Filesystem scanning: hidden/system filters, sorting and home directory.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::time::SystemTime;

use crate::archive::ArchiveService;
use crate::media::{ext_lower, is_media_ext};
use crate::model::SortType;
use crate::paths::{FileStat, file_stat, io_path, is_archive_ext, split_archive, strip_verbatim};
use crate::remote;

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};

pub(crate) struct ScanRequest {
    pub(crate) dir: PathBuf,
    pub(crate) generation: u64,
    pub(crate) show_unsupported: bool,
}

pub(crate) struct SearchRequest {
    pub(crate) dir: PathBuf,
    pub(crate) query: String,
    pub(crate) generation: u64,
}

pub(crate) struct SearchResult {
    pub(crate) generation: u64,
    pub(crate) files: Vec<PathBuf>,
}

pub(crate) fn spawn_search_worker(
    req: XReceiver<SearchRequest>,
    res: XSender<SearchResult>,
    cancel: Arc<AtomicU64>,
) {
    std::thread::Builder::new()
        .name("search-dispatcher".into())
        .spawn(move || {
            while let Ok(r) = req.recv() {
                let res = res.clone();
                let cancel = cancel.clone();
                let _ = std::thread::Builder::new()
                    .name("search-worker".into())
                    .spawn(move || {
                        let query = r.query.to_lowercase();
                        let mut files: Vec<PathBuf> = Vec::new();
                        if !query.is_empty() {
                            for entry in walkdir::WalkDir::new(io_path(&r.dir))
                                .max_depth(12)
                                .into_iter()
                                .filter_entry(|e| e.depth() == 0 || !hidden_or_system(e.path()))
                                .filter_map(|e| e.ok())
                            {
                                if cancel.load(AtomicOrdering::Relaxed) != r.generation {
                                    return;
                                }
                                if files.len() >= 2000 {
                                    break;
                                }
                                if !entry.file_type().is_file() {
                                    continue;
                                }
                                let p = entry.path();
                                if !(is_media_ext(p) || is_archive_ext(p)) {
                                    continue;
                                }
                                let name = p
                                    .file_name()
                                    .map(|s| s.to_string_lossy().to_lowercase())
                                    .unwrap_or_default();
                                if name.contains(&query) {
                                    files.push(strip_verbatim(p));
                                }
                            }
                        }
                        if cancel.load(AtomicOrdering::Relaxed) != r.generation {
                            return;
                        }
                        files.sort_by_key(|p| name_key(p));
                        let _ = res.send(SearchResult {
                            generation: r.generation,
                            files,
                        });
                    });
            }
        })
        .ok();
}

pub(crate) struct ScanResult {
    pub(crate) dir: PathBuf,
    pub(crate) generation: u64,
    pub(crate) files: Vec<PathBuf>,
    pub(crate) dirs: HashSet<PathBuf>,
    pub(crate) hidden_unsupported: usize,
    pub(crate) error: Option<String>,
}

/// At most this many directory reads run at once. A blocked read (e.g. a dead
/// network share) therefore cannot stall scans of healthy directories, and
/// pending requests are coalesced to the latest one.
const MAX_SCAN_THREADS: usize = 2;

pub(crate) fn spawn_scan_worker(
    req: XReceiver<ScanRequest>,
    res: XSender<ScanResult>,
    archive: ArchiveService,
) {
    std::thread::Builder::new()
        .name("scan-dispatcher".into())
        .spawn(move || {
            let (done_tx, done_rx) = unbounded::<()>();
            let mut in_flight = 0usize;
            let mut pending: Option<ScanRequest> = None;
            loop {
                crossbeam_channel::select! {
                    recv(req) -> msg => match msg {
                        Ok(r) => pending = Some(r),
                        Err(_) => break,
                    },
                    recv(done_rx) -> _ => {
                        in_flight = in_flight.saturating_sub(1);
                    }
                }
                while in_flight < MAX_SCAN_THREADS {
                    let Some(r) = pending.take() else { break };
                    in_flight += 1;
                    let res = res.clone();
                    let archive = archive.clone();
                    let done_tx = done_tx.clone();
                    let spawned = std::thread::Builder::new()
                        .name("scan-worker".into())
                        .spawn(move || {
                            let (files, dirs, hidden_unsupported, error) =
                                if let Some((archive_path, inner)) = split_archive(&r.dir) {
                                    let (f, d, err) =
                                        archive.list_archive_dir(&archive_path, &inner);
                                    (f, d, 0, err)
                                } else {
                                    match list_fs_dir(&r.dir, r.show_unsupported) {
                                        Ok((f, d, skipped)) => (f, d, skipped, None),
                                        Err(e) => (Vec::new(), HashSet::new(), 0, Some(e)),
                                    }
                                };
                            let _ = res.send(ScanResult {
                                dir: r.dir,
                                generation: r.generation,
                                files,
                                dirs,
                                hidden_unsupported,
                                error,
                            });
                            let _ = done_tx.send(());
                        });
                    if spawned.is_err() {
                        in_flight = in_flight.saturating_sub(1);
                    }
                }
            }
        })
        .ok();
}

#[cfg(windows)]
fn has_hidden_or_system_attr(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    fs::symlink_metadata(io_path(p))
        .map(|m| m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn has_hidden_or_system_attr(_p: &Path) -> bool {
    false
}

pub(crate) fn hidden_or_system(p: &Path) -> bool {
    if !remote::is_remote_path(p) && has_hidden_or_system_attr(p) {
        return true;
    }
    let name = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    if name.starts_with('.') {
        return true;
    }
    let upper = name.to_uppercase();
    const DENY: [&str; 28] = [
        "$RECYCLE.BIN",
        "SYSTEM VOLUME INFORMATION",
        "$WINREAGENT",
        "RECYCLER",
        "PAGEFILE.SYS",
        "HIBERFIL.SYS",
        "SWAPFILE.SYS",
        "DUMPSTACK.LOG.TMP",
        "DESKTOP.INI",
        "THUMBS.DB",
        "RECOVERY",
        "CONFIG.MSI",
        "SPOTLIGHT-V100",
        "TRASHES",
        "FSEVENTSD",
        "APDISK",
        "LOCALIZED",
        "DOCUMENTREVISIONS-V100",
        "TEMPORARYITEMS",
        "LOST+FOUND",
        "NETWORK TRASH FOLDER",
        "MOBILE COMPUTERS",
        "NETHOOD",
        "PRINTHOOD",
        "RECENT",
        "SENDTO",
        "TEMPLATES",
        "DOCUMENTS AND SETTINGS",
    ];
    DENY.contains(&upper.as_str())
}

pub(crate) fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(p) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(p);
        }
        if let Some(p) = std::env::var_os("HOME") {
            return PathBuf::from(p);
        }
        PathBuf::from("C:\\")
    }
    #[cfg(not(windows))]
    {
        if let Some(p) = std::env::var_os("HOME") {
            return PathBuf::from(p);
        }
        PathBuf::from("/")
    }
}

pub(crate) fn list_fs_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    if remote::is_remote_path(dir) {
        return remote::list_dir(dir, show_unsupported);
    }
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    let mut hidden_unsupported = 0usize;
    let rd = fs::read_dir(io_path(dir))
        .map_err(|e| crate::i18n::tf("无法读取文件夹：{}", &[&e.to_string()]))?;
    for e in rd {
        let Ok(e) = e else { continue };
        let p = strip_verbatim(&e.path());
        if hidden_or_system(&p) {
            continue;
        }
        if p.is_dir() {
            dirs.insert(p);
        } else if is_media_ext(&p) || is_archive_ext(&p) || show_unsupported {
            files.push(p);
        } else {
            hidden_unsupported += 1;
        }
    }
    Ok((files, dirs, hidden_unsupported))
}

/// List child directories of `path` for the navigation tree (runs off the UI thread).
pub(crate) fn list_subdirs(path: &Path) -> Vec<PathBuf> {
    if remote::is_remote_path(path) {
        return remote::list_subdirs(path);
    }
    let mut v: Vec<PathBuf> = fs::read_dir(io_path(path))
        .ok()
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| strip_verbatim(&e.path()))
                .filter(|p| p.is_dir() && !hidden_or_system(p))
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|a| name_key(a));
    v
}

pub(crate) fn sibling_folder(current: &Path, delta: isize) -> Option<PathBuf> {
    if delta == 0 || crate::paths::is_archive_entry(current) || remote::is_remote_path(current) {
        return None;
    }
    let parent = current.parent()?;
    let mut dirs = list_subdirs(parent);
    dirs.sort_by(|a, b| natural_cmp(&name_key(a), &name_key(b)));
    if dirs.len() <= 1 {
        return None;
    }
    let current_norm = crate::paths::normalize_path(current);
    let idx = dirs
        .iter()
        .position(|d| crate::paths::normalize_path(d) == current_norm)?;
    let len = dirs.len() as isize;
    let target = dirs[((idx as isize + delta).rem_euclid(len)) as usize].clone();
    if crate::paths::normalize_path(&target) == current_norm {
        None
    } else {
        Some(target)
    }
}

pub(crate) fn name_key(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

pub(crate) fn time_key<F: Fn(&FileStat) -> Option<SystemTime>>(p: &Path, f: F) -> u128 {
    file_stat(p)
        .and_then(|m| f(&m))
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// Natural, case-insensitive comparison: `IMG_2` sorts before `IMG_10`.
pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let (mut i, mut j) = (0usize, 0usize);
    while i < a.len() && j < b.len() {
        let (ca, cb) = (a[i], b[j]);
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let si = i;
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            let sj = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let da = &a[si..i];
            let db = &b[sj..j];
            let ta = da.iter().position(|c| *c != '0').unwrap_or(da.len());
            let tb = db.iter().position(|c| *c != '0').unwrap_or(db.len());
            let na = &da[ta..];
            let nb = &db[tb..];
            let ord = na
                .len()
                .cmp(&nb.len())
                .then_with(|| na.cmp(nb))
                .then_with(|| da.len().cmp(&db.len()));
            if ord != Ordering::Equal {
                return ord;
            }
        } else {
            if ca != cb {
                return ca.cmp(&cb);
            }
            i += 1;
            j += 1;
        }
    }
    a.len().cmp(&b.len())
}

fn fs_sort_key(path: &Path, sort: SortType) -> u128 {
    match sort {
        SortType::FileLength => file_stat(path).map(|m| m.len as u128).unwrap_or(0),
        SortType::CreateTime => time_key(path, |m| m.created),
        SortType::LastModified => time_key(path, |m| m.modified),
        _ => 0,
    }
}

pub(crate) fn sort_files(
    files: &mut [PathBuf],
    sort: SortType,
    descending: bool,
    dirs: &HashSet<PathBuf>,
) {
    if matches!(
        sort,
        SortType::FileLength | SortType::CreateTime | SortType::LastModified
    ) {
        // Precompute filesystem keys once per file instead of statting inside the
        // O(n log n) comparator.
        let mut keyed: Vec<(PathBuf, u128)> = files
            .iter()
            .map(|p| (p.clone(), fs_sort_key(p, sort)))
            .collect();
        keyed.sort_by(|(a, ka), (b, kb)| {
            let a_dir = dirs.contains(a);
            let b_dir = dirs.contains(b);
            if a_dir != b_dir {
                return if a_dir {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            let ord = ka
                .cmp(kb)
                .then_with(|| natural_cmp(&name_key(a), &name_key(b)));
            if descending { ord.reverse() } else { ord }
        });
        for (slot, (p, _)) in files.iter_mut().zip(keyed) {
            *slot = p;
        }
        return;
    }
    files.sort_by(|a, b| {
        let a_dir = dirs.contains(a);
        let b_dir = dirs.contains(b);
        if a_dir != b_dir {
            return if a_dir {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let ord = match sort {
            SortType::FileName => natural_cmp(&name_key(a), &name_key(b)),
            SortType::FileType => {
                let ea = ext_lower(a);
                let eb = ext_lower(b);
                ea.cmp(&eb)
                    .then_with(|| natural_cmp(&name_key(a), &name_key(b)))
            }
            _ => Ordering::Equal,
        };
        let ord = ord.then_with(|| natural_cmp(&name_key(a), &name_key(b)));
        if descending { ord.reverse() } else { ord }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn hidden_or_system_matches_names() {
        assert!(hidden_or_system(Path::new("desktop.ini")));
        assert!(hidden_or_system(Path::new(".git")));
        assert!(hidden_or_system(Path::new("$RECYCLE.BIN")));
        assert!(hidden_or_system(Path::new("NetHood")));
        assert!(hidden_or_system(Path::new("Documents and Settings")));
        assert!(!hidden_or_system(Path::new("photo.jpg")));
    }

    #[test]
    fn sort_by_name_is_case_insensitive_and_natural() {
        let mut files = vec![
            PathBuf::from("b.JPG"),
            PathBuf::from("IMG_10.jpg"),
            PathBuf::from("A.jpg"),
            PathBuf::from("IMG_2.jpg"),
            PathBuf::from("c.jpg"),
        ];
        let dirs = HashSet::new();
        sort_files(&mut files, SortType::FileName, false, &dirs);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(
            names,
            ["A.jpg", "b.JPG", "c.jpg", "IMG_2.jpg", "IMG_10.jpg"]
        );
        sort_files(&mut files, SortType::FileName, true, &dirs);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(
            names,
            ["IMG_10.jpg", "IMG_2.jpg", "c.jpg", "b.JPG", "A.jpg"]
        );
    }

    #[test]
    fn sort_keeps_folders_first_even_descending() {
        let mut dirs = HashSet::new();
        let folder_a = PathBuf::from("Alpha");
        let folder_b = PathBuf::from("Zeta");
        dirs.insert(folder_a.clone());
        dirs.insert(folder_b.clone());
        let mut files = vec![
            PathBuf::from("b.jpg"),
            folder_b.clone(),
            PathBuf::from("a.jpg"),
            folder_a.clone(),
        ];
        sort_files(&mut files, SortType::FileName, true, &dirs);
        assert_eq!(
            files,
            vec![
                folder_b,
                folder_a,
                PathBuf::from("b.jpg"),
                PathBuf::from("a.jpg")
            ]
        );
    }

    #[test]
    fn sort_by_type_groups_extensions() {
        let mut files = vec![
            PathBuf::from("b.png"),
            PathBuf::from("a.jpg"),
            PathBuf::from("c.jpg"),
        ];
        let dirs = HashSet::new();
        sort_files(&mut files, SortType::FileType, false, &dirs);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, ["a.jpg", "c.jpg", "b.png"]);
    }

    #[test]
    fn natural_cmp_handles_numbers_and_leading_zeros() {
        assert_eq!(natural_cmp("img2", "img10"), Ordering::Less);
        assert_eq!(natural_cmp("IMG_02", "img_2"), Ordering::Greater);
        assert_eq!(natural_cmp("a", "a"), Ordering::Equal);
        assert_eq!(natural_cmp("a10b2", "a10b10"), Ordering::Less);
    }

    #[test]
    fn list_fs_dir_reports_missing_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_fs_dir(&dir.path().join("missing"), false).is_err());
        assert!(list_fs_dir(dir.path(), false).is_ok());
    }

    #[test]
    fn list_fs_dir_counts_or_shows_unsupported_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.jpg"), b"x").unwrap();
        fs::write(dir.path().join("b.txt"), b"x").unwrap();
        fs::write(dir.path().join("c.pdf"), b"x").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        let (files, dirs, hidden) = list_fs_dir(dir.path(), false).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(dirs.len(), 1);
        assert_eq!(hidden, 2);
        let (files, _, hidden) = list_fs_dir(dir.path(), true).unwrap();
        assert_eq!(files.len(), 3);
        assert_eq!(hidden, 0);
    }

    #[test]
    fn list_fs_dir_returns_clean_entry_paths() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).unwrap();
        let file = dir.path().join("photo.jpg");
        fs::write(&file, b"x").unwrap();
        let (files, dirs, hidden) = list_fs_dir(dir.path(), false).unwrap();
        assert_eq!(hidden, 0);
        assert_eq!(files, vec![file.clone()]);
        assert_eq!(dirs.into_iter().collect::<Vec<_>>(), vec![sub.clone()]);
        assert_eq!(files[0].parent(), Some(dir.path()));
        assert!(list_subdirs(dir.path()).contains(&sub));
    }

    #[test]
    fn list_subdirs_sorts_and_skips_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("beta")).unwrap();
        fs::create_dir(dir.path().join("Alpha")).unwrap();
        fs::write(dir.path().join("file.jpg"), b"x").unwrap();
        let subs = list_subdirs(dir.path());
        let names: Vec<String> = subs
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, ["Alpha", "beta"]);
    }

    #[test]
    fn sort_by_size_orders_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let small = dir.path().join("small.bin");
        let large = dir.path().join("large.bin");
        std::fs::File::create(&small)
            .unwrap()
            .write_all(b"123")
            .unwrap();
        std::fs::File::create(&large)
            .unwrap()
            .write_all(b"1234567890")
            .unwrap();
        let mut files = vec![large.clone(), small.clone()];
        let dirs = HashSet::new();
        sort_files(&mut files, SortType::FileLength, false, &dirs);
        assert_eq!(files, [small, large]);
    }

    #[test]
    fn sibling_folder_orders_and_wraps() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["b", "img_10", "a", "img_2"] {
            fs::create_dir(dir.path().join(name)).unwrap();
        }
        let a = dir.path().join("a");
        assert_eq!(sibling_folder(&a, 1), Some(dir.path().join("b")));
        assert_eq!(sibling_folder(&a, -1), Some(dir.path().join("img_10")));
        let last = dir.path().join("img_10");
        assert_eq!(sibling_folder(&last, 1), Some(a));
    }

    #[test]
    fn sibling_folder_returns_none_for_single_or_virtual_paths() {
        let dir = tempfile::tempdir().unwrap();
        let only = dir.path().join("only");
        fs::create_dir(&only).unwrap();
        assert_eq!(sibling_folder(&only, 1), None);
        let archive_entry = crate::paths::archive_join_inner(&dir.path().join("x.zip"), "dir");
        assert_eq!(sibling_folder(&archive_entry, 1), None);
    }
}
