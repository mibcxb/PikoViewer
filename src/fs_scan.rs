//! Filesystem scanning: hidden/system filters, sorting and home directory.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::archive::ArchiveService;
use crate::media::is_media_ext;
use crate::model::SortType;
use crate::paths::{is_archive_ext, split_archive};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};

pub(crate) struct ScanRequest {
    pub(crate) dir: PathBuf,
    pub(crate) generation: u64,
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

pub(crate) fn spawn_search_worker(req: XReceiver<SearchRequest>, res: XSender<SearchResult>) {
    std::thread::Builder::new()
        .name("search-worker".into())
        .spawn(move || {
            while let Ok(r) = req.recv() {
                let query = r.query.to_lowercase();
                let mut files: Vec<PathBuf> = Vec::new();
                if !query.is_empty() {
                    for entry in walkdir::WalkDir::new(&r.dir)
                        .max_depth(12)
                        .into_iter()
                        .filter_entry(|e| e.depth() == 0 || !hidden_or_system(e.path()))
                        .filter_map(|e| e.ok())
                    {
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
                            files.push(p.to_path_buf());
                        }
                    }
                }
                files.sort_by_key(|p| name_key(p));
                let _ = res.send(SearchResult {
                    generation: r.generation,
                    files,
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
                            let (files, dirs, error) =
                                if let Some((archive_path, inner)) = split_archive(&r.dir) {
                                    let (f, d) = archive.list_archive_dir(&archive_path, &inner);
                                    (f, d, None)
                                } else {
                                    match list_fs_dir(&r.dir) {
                                        Ok((f, d)) => (f, d, None),
                                        Err(e) => (Vec::new(), HashSet::new(), Some(e)),
                                    }
                                };
                            let _ = res.send(ScanResult {
                                dir: r.dir,
                                generation: r.generation,
                                files,
                                dirs,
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
    fs::metadata(p)
        .map(|m| m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn has_hidden_or_system_attr(_p: &Path) -> bool {
    false
}

pub(crate) fn hidden_or_system(p: &Path) -> bool {
    if has_hidden_or_system_attr(p) {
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
    const DENY: [&str; 22] = [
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
    ];
    DENY.contains(&upper.as_str())
}

pub(crate) fn home_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("USERPROFILE") {
        PathBuf::from(p)
    } else if let Some(p) = std::env::var_os("HOME") {
        PathBuf::from(p)
    } else if cfg!(windows) {
        PathBuf::from("C:\\")
    } else {
        PathBuf::from("/")
    }
}

pub(crate) fn list_fs_dir(dir: &Path) -> Result<(Vec<PathBuf>, HashSet<PathBuf>), String> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    let rd = fs::read_dir(dir).map_err(|e| format!("无法读取文件夹：{}", e))?;
    for e in rd {
        let Ok(e) = e else { continue };
        let p = e.path();
        if hidden_or_system(&p) {
            continue;
        }
        if p.is_dir() {
            dirs.insert(p);
        } else if is_media_ext(&p) || is_archive_ext(&p) {
            files.push(p);
        }
    }
    Ok((files, dirs))
}

/// List child directories of `path` for the navigation tree (runs off the UI thread).
pub(crate) fn list_subdirs(path: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(path)
        .ok()
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir() && !hidden_or_system(p))
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|a| name_key(a));
    v
}

pub(crate) fn name_key(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

pub(crate) fn time_key<F: Fn(&fs::Metadata) -> Option<SystemTime>>(p: &Path, f: F) -> u128 {
    fs::metadata(p)
        .ok()
        .and_then(|m| f(&m))
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

pub(crate) fn sort_files(files: &mut [PathBuf], sort: SortType) {
    files.sort_by(|a, b| match sort {
        SortType::FileName => name_key(a).cmp(&name_key(b)),
        SortType::FileLength => {
            let la = fs::metadata(a).map(|m| m.len()).unwrap_or(0);
            let lb = fs::metadata(b).map(|m| m.len()).unwrap_or(0);
            la.cmp(&lb)
        }
        SortType::CreateTime => {
            time_key(a, |m| m.created().ok()).cmp(&time_key(b, |m| m.created().ok()))
        }
        SortType::LastModified => {
            time_key(a, |m| m.modified().ok()).cmp(&time_key(b, |m| m.modified().ok()))
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn hidden_or_system_matches_names() {
        assert!(hidden_or_system(Path::new(r"C:\x\desktop.ini")));
        assert!(hidden_or_system(Path::new(r"C:\x\.git")));
        assert!(hidden_or_system(Path::new(r"C:\x\$RECYCLE.BIN")));
        assert!(!hidden_or_system(Path::new(r"C:\x\photo.jpg")));
    }

    #[test]
    fn sort_by_name_is_case_insensitive() {
        let mut files = vec![
            PathBuf::from(r"C:\x\b.JPG"),
            PathBuf::from(r"C:\x\A.jpg"),
            PathBuf::from(r"C:\x\c.jpg"),
        ];
        sort_files(&mut files, SortType::FileName);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, ["A.jpg", "b.JPG", "c.jpg"]);
    }

    #[test]
    fn list_fs_dir_reports_missing_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_fs_dir(&dir.path().join("missing")).is_err());
        assert!(list_fs_dir(dir.path()).is_ok());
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
        sort_files(&mut files, SortType::FileLength);
        assert_eq!(files, [small, large]);
    }
}
