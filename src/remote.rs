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
use crate::paths::AppDirKind;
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
    smb::is_smb_path(p) || webdav::is_webdav_path(p) || sftp::is_sftp_path(p)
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

pub(crate) fn forget_saved_password(conn: &RemoteConnection) {
    conn.forget_saved_password();
}

pub(crate) fn is_connected_path(conn: &RemoteConnection) -> bool {
    conn.is_connected()
}

pub(crate) fn conn_contains_path(conn: &RemoteConnection, path: &Path) -> bool {
    conn.contains_path(path)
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
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::parent(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::parent(p)
    } else if s.starts_with("sftp://") {
        sftp::parent(p)
    } else {
        None
    }
}

pub(crate) fn session_path_components(p: &Path) -> Vec<PathBuf> {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::session_path_components(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::session_path_components(p)
    } else if s.starts_with("sftp://") {
        sftp::session_path_components(p)
    } else {
        Vec::new()
    }
}

pub(crate) fn has_session_for(p: &Path) -> bool {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::has_session_for(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::has_session_for(p)
    } else if s.starts_with("sftp://") {
        sftp::has_session_for(p)
    } else {
        false
    }
}

pub(crate) fn is_session_root(p: &Path) -> bool {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::is_session_root(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::is_session_root(p)
    } else if s.starts_with("sftp://") {
        sftp::is_session_root(p)
    } else {
        false
    }
}

pub(crate) fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::display_path(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::display_path(p)
    } else if s.starts_with("sftp://") {
        sftp::display_path(p)
    } else {
        crate::paths::key_text(p)
    }
}

pub(crate) fn crumb_label(p: &Path) -> String {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::crumb_label(p)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::crumb_label(p)
    } else if s.starts_with("sftp://") {
        sftp::crumb_label(p)
    } else {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    }
}

pub(crate) fn metadata(p: &Path) -> Option<RemoteMeta> {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::metadata(p).map(RemoteMeta::from)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::metadata(p)
    } else if s.starts_with("sftp://") {
        sftp::metadata(p)
    } else {
        None
    }
}

pub(crate) fn cached_metadata(p: &Path) -> Option<RemoteMeta> {
    let s = p.to_string_lossy();
    if s.starts_with("smb://") {
        smb::cached_metadata(p).map(RemoteMeta::from)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::cached_metadata(p)
    } else if s.starts_with("sftp://") {
        sftp::cached_metadata(p)
    } else {
        None
    }
}

pub(crate) fn is_dir(p: &Path) -> bool {
    metadata(p).is_some_and(|m| m.is_dir)
}

pub(crate) fn list_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    let s = dir.to_string_lossy();
    if s.starts_with("smb://") {
        smb::list_dir(dir, show_unsupported)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::list_dir(dir, show_unsupported)
    } else if s.starts_with("sftp://") {
        sftp::list_dir(dir, show_unsupported)
    } else {
        Err(crate::i18n::t("远程路径协议不受支持").to_string())
    }
}

pub(crate) fn list_subdirs(path: &Path) -> Vec<PathBuf> {
    let s = path.to_string_lossy();
    if s.starts_with("smb://") {
        smb::list_subdirs(path)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::list_subdirs(path)
    } else if s.starts_with("sftp://") {
        sftp::list_subdirs(path)
    } else {
        Vec::new()
    }
}

pub(crate) fn read_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    let s = path.to_string_lossy();
    if s.starts_with("smb://") {
        smb::read_file(path)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::read_file(path)
    } else if s.starts_with("sftp://") {
        sftp::read_file(path)
    } else {
        None
    }
}

pub(crate) fn materialize(path: &Path) -> Option<PathBuf> {
    let s = path.to_string_lossy();
    if s.starts_with("smb://") {
        smb::materialize(path)
    } else if s.starts_with("webdav://") || s.starts_with("webdavs://") {
        webdav::materialize(path)
    } else if s.starts_with("sftp://") {
        sftp::materialize(path)
    } else {
        None
    }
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
            path.to_string_lossy().to_lowercase(),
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
    let tmp = dir.join(format!("{}.tmp", hash));
    std::fs::write(&tmp, data.as_slice()).ok()?;
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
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
    path.to_string_lossy().to_lowercase()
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
