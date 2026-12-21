//! Unified remote filesystem facade for SMB, WebDAV and SFTP.
//!
//! Remote paths are represented as `PathBuf` values with a protocol prefix
//! (`smb://`, `webdav://`, `webdavs://`, or `sftp://`) so the browser, scanner,
//! thumbnail workers and viewer can share the existing path-based pipeline.
//! Protocol-specific connection and I/O code lives in `smb`, `webdav` and
//! `sftp`; this module dispatches by path/connection type and owns shared
//! metadata and materialization helpers.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::SystemTime;

use crate::config::Settings;
use crate::fs_scan::hidden_or_system;
use crate::media::is_media_ext;
use crate::paths::{AppDirKind, is_archive_ext};
use crate::sftp::{self, SftpConnection};
use crate::smb::{self, SmbConnection};
use crate::webdav::{self, WebDavConnection};

pub(crate) const MAX_REMOTE_READ_BYTES: u64 = 512 * 1024 * 1024;
pub(crate) const BYTE_CACHE_MAX_ENTRIES: usize = 8;
pub(crate) const BYTE_CACHE_MAX_FILE_BYTES: u64 = 24 * 1024 * 1024;
pub(crate) const META_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone, Debug)]
pub(crate) struct RemoteMeta {
    pub(crate) len: u64,
    pub(crate) modified: Option<SystemTime>,
    pub(crate) created: Option<SystemTime>,
    pub(crate) is_dir: bool,
}

impl From<smb::SmbMeta> for RemoteMeta {
    fn from(m: smb::SmbMeta) -> Self {
        Self {
            len: m.len,
            modified: m.modified,
            created: m.created,
            is_dir: m.is_dir,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum RemoteKind {
    #[default]
    Smb,
    WebDav,
    Sftp,
}

impl RemoteKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Smb => "SMB",
            Self::WebDav => "WebDAV",
            Self::Sftp => "SFTP",
        }
    }

    pub(crate) fn all() -> [Self; 3] {
        [Self::Smb, Self::WebDav, Self::Sftp]
    }

    /// Resolve the backend that owns a virtual remote path.
    pub(crate) fn of_path(path: &Path) -> Option<Self> {
        if smb::is_smb_path(path) {
            Some(Self::Smb)
        } else if webdav::is_webdav_path(path) {
            Some(Self::WebDav)
        } else if sftp::is_sftp_path(path) {
            Some(Self::Sftp)
        } else {
            None
        }
    }
}

/// Dispatch a path operation to the backend that owns the path, falling back
/// to the last arm for local or unsupported paths. Only the selected match arm
/// is evaluated.
macro_rules! dispatch_path {
    ($path:expr, $smb:expr, $webdav:expr, $sftp:expr, $fallback:expr) => {
        match RemoteKind::of_path($path) {
            Some(RemoteKind::Smb) => $smb,
            Some(RemoteKind::WebDav) => $webdav,
            Some(RemoteKind::Sftp) => $sftp,
            None => $fallback,
        }
    };
}

#[derive(Clone, Debug)]
pub(crate) enum RemoteConnection {
    Smb(SmbConnection),
    WebDav(WebDavConnection),
    Sftp(SftpConnection),
}

impl RemoteConnection {
    pub(crate) fn kind(&self) -> RemoteKind {
        match self {
            Self::Smb(_) => RemoteKind::Smb,
            Self::WebDav(_) => RemoteKind::WebDav,
            Self::Sftp(_) => RemoteKind::Sftp,
        }
    }

    pub(crate) fn protocol_label(&self) -> &'static str {
        self.kind().label()
    }

    pub(crate) fn normalized(&self) -> Self {
        match self {
            Self::Smb(c) => Self::Smb(c.normalized()),
            Self::WebDav(c) => Self::WebDav(c.normalized()),
            Self::Sftp(c) => Self::Sftp(c.normalized()),
        }
    }

    pub(crate) fn key(&self) -> String {
        match self {
            Self::Smb(c) => format!("smb:{}", c.key()),
            Self::WebDav(c) => c.key(),
            Self::Sftp(c) => c.key(),
        }
    }

    pub(crate) fn root_path(&self) -> PathBuf {
        match self {
            Self::Smb(c) => c.root_path(),
            Self::WebDav(c) => c.root_path(),
            Self::Sftp(c) => c.root_path(),
        }
    }

    pub(crate) fn display_path(&self) -> String {
        match self {
            Self::Smb(c) => c.display_path(),
            Self::WebDav(c) => c.display_path(),
            Self::Sftp(c) => c.display_path(),
        }
    }

    pub(crate) fn with_persisted_credentials(&self) -> Result<Self, String> {
        match self {
            Self::Smb(c) => c.with_persisted_credentials().map(Self::Smb),
            Self::WebDav(c) => c.with_persisted_credentials().map(Self::WebDav),
            Self::Sftp(c) => c.with_persisted_credentials().map(Self::Sftp),
        }
    }

    pub(crate) fn forget_saved_password(&self) {
        match self {
            Self::Smb(c) => smb::forget_saved_password(c),
            Self::WebDav(c) => webdav::forget_saved_password(c),
            Self::Sftp(c) => sftp::forget_saved_password(c),
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        match self {
            Self::Smb(c) => smb::is_connected_path(c),
            Self::WebDav(c) => webdav::is_connected_path(c),
            Self::Sftp(c) => sftp::is_connected_path(c),
        }
    }

    pub(crate) fn contains_path(&self, path: &Path) -> bool {
        match self {
            Self::Smb(c) => smb::conn_contains_path(c, path),
            Self::WebDav(c) => webdav::conn_contains_path(c, path),
            Self::Sftp(c) => sftp::conn_contains_path(c, path),
        }
    }
}

pub(crate) struct ConnectResult {
    pub(crate) conn: RemoteConnection,
    pub(crate) save: bool,
    pub(crate) result: Result<(), String>,
}

pub(crate) fn is_remote_path(p: &Path) -> bool {
    RemoteKind::of_path(p).is_some()
}

pub(crate) fn connect(conn: &RemoteConnection) -> Result<(), String> {
    match conn {
        RemoteConnection::Smb(c) => smb::connect(c),
        RemoteConnection::WebDav(c) => webdav::connect(c),
        RemoteConnection::Sftp(c) => sftp::connect(c),
    }
}

pub(crate) fn disconnect(conn: &RemoteConnection) {
    match conn {
        RemoteConnection::Smb(c) => smb::disconnect(c),
        RemoteConnection::WebDav(c) => webdav::disconnect(c),
        RemoteConnection::Sftp(c) => sftp::disconnect(c),
    }
}

pub(crate) fn connected_paths() -> Vec<RemoteConnection> {
    let mut out = Vec::new();
    out.extend(
        smb::connected_paths()
            .into_iter()
            .map(RemoteConnection::Smb),
    );
    out.extend(
        webdav::connected_paths()
            .into_iter()
            .map(RemoteConnection::WebDav),
    );
    out.extend(
        sftp::connected_paths()
            .into_iter()
            .map(RemoteConnection::Sftp),
    );
    out.sort_by_key(|c| c.display_path());
    out
}

pub(crate) fn saved_connections(settings: &Settings) -> Vec<RemoteConnection> {
    let mut out = Vec::new();
    out.extend(
        settings
            .smb_connections
            .iter()
            .cloned()
            .map(RemoteConnection::Smb),
    );
    out.extend(
        settings
            .webdav_connections
            .iter()
            .cloned()
            .map(RemoteConnection::WebDav),
    );
    out.extend(
        settings
            .sftp_connections
            .iter()
            .cloned()
            .map(RemoteConnection::Sftp),
    );
    out
}

pub(crate) fn clear_caches() {
    smb::clear_caches();
    webdav::clear_caches();
    sftp::clear_caches();
}

pub(crate) fn parent(p: &Path) -> Option<PathBuf> {
    dispatch_path!(p, smb::parent(p), webdav::parent(p), sftp::parent(p), None)
}

pub(crate) fn session_path_components(p: &Path) -> Vec<PathBuf> {
    dispatch_path!(
        p,
        smb::session_path_components(p),
        webdav::session_path_components(p),
        sftp::session_path_components(p),
        Vec::new()
    )
}

pub(crate) fn has_session_for(p: &Path) -> bool {
    dispatch_path!(
        p,
        smb::has_session_for(p),
        webdav::has_session_for(p),
        sftp::has_session_for(p),
        false
    )
}

pub(crate) fn is_session_root(p: &Path) -> bool {
    dispatch_path!(
        p,
        smb::is_session_root(p),
        webdav::is_session_root(p),
        sftp::is_session_root(p),
        false
    )
}

pub(crate) fn display_path(p: &Path) -> String {
    dispatch_path!(
        p,
        smb::display_path(p),
        webdav::display_path(p),
        sftp::display_path(p),
        crate::paths::key_text(p)
    )
}

pub(crate) fn crumb_label(p: &Path) -> String {
    dispatch_path!(
        p,
        smb::crumb_label(p),
        webdav::crumb_label(p),
        sftp::crumb_label(p),
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    )
}

pub(crate) fn metadata(p: &Path) -> Option<RemoteMeta> {
    dispatch_path!(
        p,
        smb::metadata(p).map(RemoteMeta::from),
        webdav::metadata(p),
        sftp::metadata(p),
        None
    )
}

pub(crate) fn cached_metadata(p: &Path) -> Option<RemoteMeta> {
    dispatch_path!(
        p,
        smb::cached_metadata(p).map(RemoteMeta::from),
        webdav::cached_metadata(p),
        sftp::cached_metadata(p),
        None
    )
}

pub(crate) fn is_dir(p: &Path) -> bool {
    metadata(p).is_some_and(|m| m.is_dir)
}

pub(crate) fn list_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    dispatch_path!(
        dir,
        smb::list_dir(dir, show_unsupported),
        webdav::list_dir(dir, show_unsupported),
        sftp::list_dir(dir, show_unsupported),
        Err(crate::i18n::t("远程路径协议不受支持").to_string())
    )
}

/// List immediate subdirectories sorted by display name, regardless of protocol.
pub(crate) fn list_subdirs(path: &Path) -> Vec<PathBuf> {
    if !is_remote_path(path) {
        return Vec::new();
    }
    let Ok((_, dirs, _)) = list_dir(path, false) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = dirs.into_iter().collect();
    v.sort_by_key(|a| crate::fs_scan::name_key(a));
    v
}

pub(crate) fn read_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    dispatch_path!(
        path,
        smb::read_file(path),
        webdav::read_file(path),
        sftp::read_file(path),
        None
    )
}

pub(crate) fn materialize(path: &Path) -> Option<PathBuf> {
    dispatch_path!(
        path,
        smb::materialize(path),
        webdav::materialize(path),
        sftp::materialize(path),
        None
    )
}

/// Whether `target` equals `root` or is nested below it on a path boundary.
pub(crate) fn path_within_root(root: &Path, target: &Path) -> bool {
    let root = root.to_string_lossy();
    let root = root.trim_end_matches('/');
    let target = target.to_string_lossy();
    let target = target.trim_end_matches('/');
    target == root
        || target
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Shared directory classification policy for network backends: hidden/system
/// entries are dropped, metadata is cached and files are limited to supported
/// media/archives unless `show_unsupported` is set.
pub(crate) fn classify_dir_entries(
    entries: impl IntoIterator<Item = (PathBuf, RemoteMeta)>,
    caches: &RemoteCaches,
    show_unsupported: bool,
) -> (Vec<PathBuf>, HashSet<PathBuf>, usize) {
    let mut files = Vec::new();
    let mut dirs = HashSet::new();
    let mut hidden_unsupported = 0usize;
    for (full, meta) in entries {
        if hidden_or_system(&full) {
            continue;
        }
        let is_dir = meta.is_dir;
        caches.store_meta(&full, meta);
        if is_dir {
            dirs.insert(full);
        } else if is_media_ext(&full) || is_archive_ext(&full) || show_unsupported {
            files.push(full);
        } else {
            hidden_unsupported += 1;
        }
    }
    (files, dirs, hidden_unsupported)
}

/// Shared on-disk cache used by network protocols that need a local path for
/// ffmpeg/audio playback.
pub(crate) fn materialize_cached(
    path: &Path,
    meta: &RemoteMeta,
    loader: impl FnOnce() -> Option<Arc<Vec<u8>>>,
) -> Option<PathBuf> {
    if meta.is_dir {
        return None;
    }
    let dir = crate::paths::app_data_dir(AppDirKind::Cache).join("remote_cache");
    let _ = std::fs::create_dir_all(&dir);
    let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
    sha2::Digest::update(
        &mut hasher,
        format!(
            "{}:{}:{}",
            path.to_string_lossy(),
            meta.len,
            meta.modified
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        )
        .as_bytes(),
    );
    let hash = format!("{:x}", sha2::Digest::finalize(hasher));
    let target = dir.join(&hash);
    if let Ok(m) = std::fs::metadata(&target)
        && m.len() == meta.len
    {
        return Some(target);
    }
    let data = loader()?;
    let tmp = crate::paths::unique_temp_file(&dir, &hash);
    std::fs::write(&tmp, data.as_slice()).ok()?;
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
        if std::fs::metadata(&target)
            .ok()
            .is_some_and(|m| m.len() == meta.len)
        {
            return Some(target);
        }
        return None;
    }
    Some(target)
}

/// Small shared metadata/byte cache helper used by the HTTP and SFTP backends.
pub(crate) struct RemoteCaches {
    meta: StdMutex<HashMap<String, (std::time::Instant, RemoteMeta)>>,
    bytes: StdMutex<(HashMap<String, CachedBytes>, Vec<String>)>,
    fetch_lock: StdMutex<()>,
}

pub(crate) struct CachedBytes {
    pub(crate) len: u64,
    pub(crate) modified: Option<SystemTime>,
    pub(crate) data: Arc<Vec<u8>>,
}

impl RemoteCaches {
    pub(crate) fn new() -> Self {
        Self {
            meta: StdMutex::new(HashMap::new()),
            bytes: StdMutex::new((HashMap::new(), Vec::new())),
            fetch_lock: StdMutex::new(()),
        }
    }

    pub(crate) fn cached_meta(&self, path: &Path) -> Option<RemoteMeta> {
        let m = self.meta.lock().ok()?;
        let (at, meta) = m.get(&key_of(path))?;
        (at.elapsed() <= META_CACHE_TTL).then(|| meta.clone())
    }

    pub(crate) fn raw_cached_meta(&self, path: &Path) -> Option<RemoteMeta> {
        let m = self.meta.lock().ok()?;
        m.get(&key_of(path)).map(|(_, meta)| meta.clone())
    }

    pub(crate) fn store_meta(&self, path: &Path, meta: RemoteMeta) {
        if let Ok(mut m) = self.meta.lock() {
            m.insert(key_of(path), (std::time::Instant::now(), meta));
        }
    }

    pub(crate) fn clear(&self) {
        if let Ok(mut m) = self.meta.lock() {
            m.clear();
        }
        if let Ok(mut b) = self.bytes.lock() {
            b.0.clear();
            b.1.clear();
        }
    }

    pub(crate) fn fetch_lock(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        self.fetch_lock.lock().ok()
    }

    pub(crate) fn cached_bytes(&self, path: &Path, meta: &RemoteMeta) -> Option<Arc<Vec<u8>>> {
        let guard = self.bytes.lock().ok()?;
        let c = guard.0.get(&key_of(path))?;
        (c.len == meta.len && c.modified == meta.modified).then(|| c.data.clone())
    }

    /// Return cached bytes or run `loader` once under the fetch lock, caching
    /// the result by size/modified time.
    pub(crate) fn cached_or_load_bytes(
        &self,
        path: &Path,
        meta: &RemoteMeta,
        loader: impl FnOnce() -> Option<Arc<Vec<u8>>>,
    ) -> Option<Arc<Vec<u8>>> {
        if let Some(data) = self.cached_bytes(path, meta) {
            return Some(data);
        }
        let _fetch = self.fetch_lock()?;
        if let Some(data) = self.cached_bytes(path, meta) {
            return Some(data);
        }
        let data = loader()?;
        self.store_bytes(path, meta, data.clone());
        Some(data)
    }

    pub(crate) fn store_bytes(&self, path: &Path, meta: &RemoteMeta, data: Arc<Vec<u8>>) {
        if data.len() as u64 > BYTE_CACHE_MAX_FILE_BYTES {
            return;
        }
        let Ok(mut guard) = self.bytes.lock() else {
            return;
        };
        let key = key_of(path);
        let (map, order) = &mut *guard;
        map.insert(
            key.clone(),
            CachedBytes {
                len: meta.len,
                modified: meta.modified,
                data,
            },
        );
        order.retain(|k| k != &key);
        order.push(key);
        while map.len() > BYTE_CACHE_MAX_ENTRIES {
            let Some(old) = order.first().cloned() else {
                break;
            };
            order.remove(0);
            map.remove(&old);
        }
    }
}

pub(crate) fn key_of(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// Global protocol-independent runtime for lazy managers (currently unused by
/// SMB which owns its own runtime, kept here so future backends can share it).
pub(crate) fn remote_runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("remote-rt")
            .enable_all()
            .build()
            .expect("failed to create remote runtime")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(is_dir: bool, len: u64) -> RemoteMeta {
        RemoteMeta {
            len,
            modified: None,
            created: None,
            is_dir,
        }
    }

    #[test]
    fn resolves_protocol_from_virtual_path() {
        assert_eq!(
            RemoteKind::of_path(Path::new("smb://nas/photos")),
            Some(RemoteKind::Smb)
        );
        assert_eq!(
            RemoteKind::of_path(Path::new("webdav://nas/dav/a.jpg")),
            Some(RemoteKind::WebDav)
        );
        assert_eq!(
            RemoteKind::of_path(Path::new("webdavs://nas/dav/a.jpg")),
            Some(RemoteKind::WebDav)
        );
        assert_eq!(
            RemoteKind::of_path(Path::new("sftp://alice@nas:22/home/a.jpg")),
            Some(RemoteKind::Sftp)
        );
        assert_eq!(RemoteKind::of_path(Path::new("D:/Pictures/a.jpg")), None);
        assert!(!is_remote_path(Path::new("D:/Pictures/a.jpg")));
        assert_eq!(parent(Path::new("D:/Pictures/a.jpg")), None);
        assert!(list_subdirs(Path::new("D:/Pictures")).is_empty());
        assert!(list_dir(Path::new("D:/Pictures"), false).is_err());
    }

    #[test]
    fn path_within_root_checks_slash_boundary() {
        let root = Path::new("webdavs://nas/dav/photos");
        assert!(path_within_root(
            root,
            Path::new("webdavs://nas/dav/photos")
        ));
        assert!(path_within_root(
            root,
            Path::new("webdavs://nas/dav/photos/2024/a.jpg")
        ));
        assert!(!path_within_root(
            root,
            Path::new("webdavs://nas/dav/photos2/a.jpg")
        ));
        assert!(!path_within_root(
            root,
            Path::new("webdavs://nas/dav/other/a.jpg")
        ));
    }

    #[test]
    fn classify_dir_entries_filters_and_caches_metadata() {
        let caches = RemoteCaches::new();
        let child = |name: &str| PathBuf::from(format!("webdav://nas/dav/{name}"));
        let entries = vec![
            (child("sub"), meta(true, 0)),
            (child("photo.JPG"), meta(false, 10)),
            (child("book.zip"), meta(false, 20)),
            (child("note.txt"), meta(false, 30)),
            (child(".hidden.jpg"), meta(false, 40)),
        ];
        let (files, dirs, hidden) = classify_dir_entries(entries, &caches, false);
        assert_eq!(files.len(), 2);
        assert!(dirs.contains(&child("sub")));
        assert_eq!(hidden, 1);
        assert!(caches.cached_meta(&child("photo.JPG")).is_some());
        assert!(caches.cached_meta(&child(".hidden.jpg")).is_none());

        let (files, _, hidden) =
            classify_dir_entries(vec![(child("note.txt"), meta(false, 30))], &caches, true);
        assert_eq!(files.len(), 1);
        assert_eq!(hidden, 0);
    }

    #[test]
    fn materialize_temp_paths_are_unique() {
        let a = crate::paths::unique_temp_file(Path::new("cache"), "hash");
        let b = crate::paths::unique_temp_file(Path::new("cache"), "hash");
        assert_ne!(a, b);
    }

    #[test]
    fn remote_cache_keys_preserve_case() {
        let upper = Path::new("webdav://nas/dav/A.jpg");
        let lower = Path::new("webdav://nas/dav/a.jpg");
        assert_ne!(key_of(upper), key_of(lower));

        let caches = RemoteCaches::new();
        let meta = meta(false, 4);
        caches.store_bytes(upper, &meta, Arc::new(b"UP!!".to_vec()));
        caches.store_bytes(lower, &meta, Arc::new(b"low!".to_vec()));
        assert_eq!(
            caches.cached_bytes(upper, &meta).unwrap().as_slice(),
            b"UP!!"
        );
        assert_eq!(
            caches.cached_bytes(lower, &meta).unwrap().as_slice(),
            b"low!"
        );
    }

    #[test]
    fn byte_cache_serves_repeated_reads_once_and_evicts_oldest() {
        let caches = RemoteCaches::new();
        let path = Path::new("webdav://nas/dav/a.jpg");
        let m = meta(false, 4);
        let mut loads = 0;
        let first = caches
            .cached_or_load_bytes(path, &m, || {
                loads += 1;
                Some(Arc::new(b"data".to_vec()))
            })
            .unwrap();
        let second = caches
            .cached_or_load_bytes(path, &m, || {
                loads += 1;
                Some(Arc::new(b"other".to_vec()))
            })
            .unwrap();
        assert_eq!(loads, 1);
        assert_eq!(first.as_slice(), b"data");
        assert_eq!(second.as_slice(), b"data");

        let changed = meta(false, 5);
        assert!(caches.cached_bytes(path, &changed).is_none());

        for i in 0..=BYTE_CACHE_MAX_ENTRIES {
            let p = PathBuf::from(format!("webdav://nas/dav/{i}.jpg"));
            caches.store_bytes(&p, &meta(false, 1), Arc::new(vec![i as u8]));
        }
        assert!(caches.cached_bytes(path, &m).is_none());
        let newest = PathBuf::from(format!("webdav://nas/dav/{BYTE_CACHE_MAX_ENTRIES}.jpg"));
        assert!(caches.cached_bytes(&newest, &meta(false, 1)).is_some());
    }
}
