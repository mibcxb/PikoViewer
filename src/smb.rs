//! SMB/Samba client and virtual `smb://host/share/...` path helpers.
//!
//! Remote paths are represented as `PathBuf` values with the `smb://` prefix so
//! the browser UI, thumbnail workers and viewer can share the existing path
//! based pipeline. All network I/O goes through a lazily created Tokio runtime
//! owned by this module.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};
use smb2::{ClientConfig, FileAttributes, SmbClient, Tree};
use tokio::sync::Mutex as AsyncMutex;

use crate::fs_scan::hidden_or_system;
use crate::media::is_media_ext;
use crate::paths::{AppDirKind, is_archive_ext};

pub(crate) const PREFIX: &str = "smb://";
const MAX_SMB_READ_BYTES: u64 = 512 * 1024 * 1024;
const BYTE_CACHE_MAX_ENTRIES: usize = 8;
const BYTE_CACHE_MAX_FILE_BYTES: u64 = 24 * 1024 * 1024;
const META_CACHE_TTL: Duration = Duration::from_secs(10);

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SmbConnection {
    pub host: String,
    pub share: String,
    /// Optional subdirectory within the share; acts as the root of a tree entry.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub username: String,
    /// Runtime-only password; legacy plaintext values can still be read from
    /// old settings.json files and are migrated to the OS credential store.
    #[serde(default, skip_serializing)]
    pub password: String,
    /// True when a password for this connection is stored in the OS
    /// credential store.
    #[serde(default)]
    pub password_saved: bool,
    #[serde(default)]
    pub guest: bool,
}

impl SmbConnection {
    pub(crate) fn normalized(&self) -> Self {
        let host = self
            .host
            .trim()
            .trim_start_matches("smb://")
            .trim_start_matches("//")
            .trim_end_matches('/')
            .to_string();
        let share = self.share.trim().trim_matches('/').to_string();
        let path = self
            .path
            .trim()
            .replace('\\', "/")
            .trim_matches('/')
            .to_string();
        Self {
            host,
            share,
            path,
            domain: self.domain.trim().to_string(),
            username: self.username.trim().to_string(),
            password: self.password.clone(),
            password_saved: self.password_saved,
            guest: self.guest,
        }
    }

    pub(crate) fn key(&self) -> String {
        let c = self.normalized();
        format!(
            "{}:{}:{}",
            c.host.to_lowercase(),
            c.share.to_lowercase(),
            c.path.to_lowercase()
        )
    }

    pub(crate) fn root_path(&self) -> PathBuf {
        let c = self.normalized();
        if c.path.is_empty() {
            smb_root(&c.host, &c.share)
        } else {
            PathBuf::from(format!("{PREFIX}{}/{}/{}", c.host, c.share, c.path))
        }
    }

    pub(crate) fn display_path(&self) -> String {
        let c = self.normalized();
        if c.path.is_empty() {
            format!("//{}/{}", c.host, c.share)
        } else {
            format!("//{}/{}/{}", c.host, c.share, c.path)
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let c = self.normalized();
        if c.host.is_empty() {
            return Err(crate::i18n::t("请填写主机地址"));
        }
        if c.share.is_empty() {
            return Err(crate::i18n::t("请填写共享名称"));
        }
        if !c.guest && c.username.is_empty() {
            return Err(crate::i18n::t("请填写用户名，或勾选访客访问"));
        }
        if c.host.contains(char::is_whitespace) || c.share.contains('/') {
            return Err(crate::i18n::t("主机或共享名称格式不正确"));
        }
        if c.path.split('/').any(|p| p == ".." || p == ".") {
            return Err(crate::i18n::t("路径格式不正确"));
        }
        Ok(())
    }

    /// Return a copy safe to persist in `settings.json` after moving any
    /// in-memory password into the OS credential store.
    pub(crate) fn with_persisted_credentials(&self) -> Result<Self, String> {
        let mut c = self.normalized();
        if c.guest {
            c.username.clear();
            c.password.clear();
            c.domain.clear();
            c.password_saved = false;
            return Ok(c);
        }
        if !c.password.is_empty() {
            crate::secrets::save_password(&c.key(), &c.password)?;
            c.password.clear();
            c.password_saved = true;
        }
        Ok(c)
    }

    /// Credentials passed to the SMB client; guest mode uses the named Guest
    /// account (more compatible with Samba/Windows than a null session).
    pub(crate) fn client_config(&self) -> ClientConfig {
        let c = self.normalized();
        ClientConfig {
            addr: smb_addr(&c.host),
            timeout: Duration::from_secs(8),
            response_timeout: Some(Duration::from_secs(30)),
            username: if c.guest {
                "Guest".to_string()
            } else {
                c.username
            },
            password: if c.guest { String::new() } else { c.password },
            domain: if c.guest { String::new() } else { c.domain },
            auto_reconnect: true,
            ..Default::default()
        }
    }
}

fn smb_addr(host: &str) -> String {
    let host = host.trim();
    if host.starts_with('[') {
        if host.contains("]:") {
            return host.to_string();
        }
        return format!("{host}:445");
    }
    let colon_count = host.matches(':').count();
    if colon_count == 1
        && host
            .rsplit_once(':')
            .is_some_and(|(h, p)| !h.is_empty() && p.parse::<u16>().is_ok())
    {
        return host.to_string();
    }
    if colon_count > 1 {
        return format!("[{host}]:445");
    }
    format!("{host}:445")
}

#[derive(Clone, Debug)]
pub(crate) struct SmbPath {
    pub(crate) host: String,
    pub(crate) share: String,
    /// Path relative to the share root, without leading or trailing `/`.
    pub(crate) path: String,
}

impl SmbPath {
    fn root(&self) -> PathBuf {
        smb_root(&self.host, &self.share)
    }
}

pub(crate) fn is_smb_path(p: &Path) -> bool {
    p.to_string_lossy().starts_with(PREFIX)
}

pub(crate) fn parse_path(p: &Path) -> Option<SmbPath> {
    let s = p.to_string_lossy();
    let rest = s.strip_prefix(PREFIX)?.trim_end_matches('/');
    let (host, rest) = rest.split_once('/')?;
    let (share, inner) = match rest.split_once('/') {
        Some((share, inner)) => (share, inner),
        None => (rest, ""),
    };
    if host.is_empty() || share.is_empty() {
        return None;
    }
    Some(SmbPath {
        host: host.to_string(),
        share: share.to_string(),
        path: inner.trim_matches('/').to_string(),
    })
}

pub(crate) fn smb_root(host: &str, share: &str) -> PathBuf {
    PathBuf::from(format!("{PREFIX}{host}/{share}"))
}

/// Full virtual path for a child name below `parent`.
pub(crate) fn join(parent: &Path, name: &str) -> PathBuf {
    let s = parent.to_string_lossy();
    PathBuf::from(format!(
        "{}/{}",
        s.trim_end_matches('/'),
        name.trim_matches('/')
    ))
}

/// Parent directory of a remote path; `None` at the share root.
pub(crate) fn parent(p: &Path) -> Option<PathBuf> {
    let sp = parse_path(p)?;
    if sp.path.is_empty() {
        return None;
    }
    let parent_inner = sp.path.rsplit_once('/').map(|(a, _)| a).unwrap_or("");
    if parent_inner.is_empty() {
        Some(sp.root())
    } else {
        Some(PathBuf::from(format!(
            "{PREFIX}{}/{}/{}",
            sp.host, sp.share, parent_inner
        )))
    }
}

/// Breadcrumb components from the share root to `p`.
pub(crate) fn path_components(p: &Path) -> Vec<PathBuf> {
    let Some(sp) = parse_path(p) else {
        return Vec::new();
    };
    let mut parts = vec![sp.root()];
    let mut acc = String::new();
    for comp in sp.path.split('/').filter(|c| !c.is_empty()) {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(PathBuf::from(format!(
            "{PREFIX}{}/{}/{}",
            sp.host, sp.share, acc
        )));
    }
    parts
}

pub(crate) fn display_path(p: &Path) -> String {
    match parse_path(p) {
        Some(sp) if sp.path.is_empty() => format!("//{}/{}", sp.host, sp.share),
        Some(sp) => format!("//{}/{}/{}", sp.host, sp.share, sp.path),
        None => p.to_string_lossy().to_string(),
    }
}

pub(crate) fn is_session_root(path: &Path) -> bool {
    let Some(sp) = parse_path(path) else {
        return false;
    };
    session_for(&sp).is_some_and(|s| s.conn.normalized().path == sp.path)
}

pub(crate) fn has_session_for(path: &Path) -> bool {
    parse_path(path).is_some_and(|sp| session_for(&sp).is_some())
}

/// Breadcrumb components starting from the connected path root; falls back to
/// the share root when no session is active.
pub(crate) fn session_path_components(p: &Path) -> Vec<PathBuf> {
    let Some(sp) = parse_path(p) else {
        return Vec::new();
    };
    let Some(session) = session_for(&sp) else {
        return path_components(p);
    };
    let c = session.conn.normalized();
    let root = c.root_path();
    let mut parts = vec![root];
    let rest = sp
        .path
        .strip_prefix(c.path.trim_end_matches('/'))
        .unwrap_or("")
        .trim_matches('/');
    let mut acc = c.path.clone();
    for comp in rest.split('/').filter(|c| !c.is_empty()) {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(PathBuf::from(format!(
            "{PREFIX}{}/{}/{}",
            c.host, c.share, acc
        )));
    }
    parts
}

pub(crate) fn crumb_label(p: &Path) -> String {
    if is_session_root(p) {
        return display_path(p);
    }
    match parse_path(p) {
        Some(sp) if sp.path.is_empty() => format!("//{}/{}", sp.host, sp.share),
        Some(sp) => sp
            .path
            .rsplit('/')
            .next()
            .unwrap_or(sp.path.as_str())
            .to_string(),
        None => p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SmbMeta {
    pub(crate) len: u64,
    pub(crate) modified: Option<SystemTime>,
    pub(crate) created: Option<SystemTime>,
    pub(crate) is_dir: bool,
}

struct SessionInner {
    client: SmbClient,
    tree: Tree,
}

struct Session {
    conn: SmbConnection,
    inner: AsyncMutex<SessionInner>,
}

struct CachedBytes {
    len: u64,
    modified: Option<SystemTime>,
    data: Arc<Vec<u8>>,
}

struct SmbManager {
    rt: tokio::runtime::Runtime,
    sessions: StdMutex<HashMap<String, Arc<Session>>>,
    meta: StdMutex<HashMap<String, (Instant, SmbMeta)>>,
    bytes: StdMutex<(HashMap<String, CachedBytes>, VecDeque<String>)>,
    fetch_lock: StdMutex<()>,
}

static MANAGER: OnceLock<SmbManager> = OnceLock::new();

fn manager() -> &'static SmbManager {
    MANAGER.get_or_init(|| SmbManager {
        rt: tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("smb-rt")
            .enable_all()
            .build()
            .expect("failed to create SMB runtime"),
        sessions: StdMutex::new(HashMap::new()),
        meta: StdMutex::new(HashMap::new()),
        bytes: StdMutex::new((HashMap::new(), VecDeque::new())),
        fetch_lock: StdMutex::new(()),
    })
}

fn key_of(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn cached_meta(path: &Path) -> Option<SmbMeta> {
    let m = manager().meta.lock().ok()?;
    let (at, meta) = m.get(&key_of(path))?;
    if at.elapsed() <= META_CACHE_TTL {
        Some(meta.clone())
    } else {
        None
    }
}

/// Non-blocking metadata lookup using only the cache populated by listings.
pub(crate) fn cached_metadata(path: &Path) -> Option<SmbMeta> {
    let m = manager().meta.lock().ok()?;
    m.get(&key_of(path)).map(|(_, meta)| meta.clone())
}

fn store_meta(path: &Path, meta: SmbMeta) {
    if let Ok(mut m) = manager().meta.lock() {
        m.insert(key_of(path), (Instant::now(), meta));
    }
}

fn session_for(sp: &SmbPath) -> Option<Arc<Session>> {
    let mgr = manager();
    let sessions = mgr.sessions.lock().ok()?;
    let mut best: Option<(usize, Arc<Session>)> = None;
    for session in sessions.values() {
        let c = &session.conn;
        if !c.host.eq_ignore_ascii_case(&sp.host) || !c.share.eq_ignore_ascii_case(&sp.share) {
            continue;
        }
        let root = c.path.as_str();
        let matches =
            root.is_empty() || sp.path == root || sp.path.starts_with(&format!("{root}/"));
        if matches && best.as_ref().is_none_or(|(len, _)| root.len() > *len) {
            best = Some((root.len(), session.clone()));
        }
    }
    best.map(|(_, session)| session)
}

fn session_for_path(path: &Path) -> Option<(SmbPath, Arc<Session>)> {
    let sp = parse_path(path)?;
    let session = session_for(&sp)?;
    Some((sp, session))
}

fn friendly_error(e: impl std::fmt::Display) -> String {
    let msg = e.to_string();
    let lower = msg.to_lowercase();
    if lower.contains("logon") || lower.contains("auth") || lower.contains("access denied") {
        crate::i18n::t("认证失败，请检查用户名、密码或访客设置").to_string()
    } else if lower.contains("timeout") || lower.contains("timed out") {
        crate::i18n::t("连接超时，请检查主机地址和网络").to_string()
    } else if lower.contains("network name") || lower.contains("not found") {
        crate::i18n::t("找不到共享或路径").to_string()
    } else if lower.contains("refused") || lower.contains("connect") {
        crate::i18n::tf("无法连接到 SMB 主机：{}", &[&msg])
    } else {
        crate::i18n::tf("SMB 错误：{}", &[&msg])
    }
}

/// Connect one SMB path root and keep the session alive for browsing.
pub(crate) fn connect(conn: &SmbConnection) -> Result<(), String> {
    conn.validate()?;
    let mut c = conn.normalized();
    if !c.guest && c.password.is_empty() && c.password_saved {
        match crate::secrets::load_password(&c.key()) {
            Some(password) => c.password = password,
            None => {
                return Err(crate::i18n::t(
                    "系统凭据库中未找到该连接的密码，请重新添加路径",
                ));
            }
        }
    }
    let key = c.key();
    {
        let mgr = manager();
        if mgr
            .sessions
            .lock()
            .ok()
            .is_some_and(|m| m.contains_key(&key))
        {
            return Ok(());
        }
    }
    let cfg = c.client_config();
    let (client, tree) = manager().rt.block_on(async {
        let mut client = SmbClient::connect(cfg).await.map_err(friendly_error)?;
        let mut tree = client
            .connect_share(&c.share)
            .await
            .map_err(friendly_error)?;
        if !c.path.is_empty() {
            let info = client
                .stat(&mut tree, &c.path)
                .await
                .map_err(|_| crate::i18n::t("找不到共享或路径").to_string())?;
            if !info.is_directory {
                return Err(crate::i18n::t("SMB 路径不是文件夹").to_string());
            }
        }
        Ok::<_, String>((client, tree))
    })?;
    let session = Arc::new(Session {
        conn: c,
        inner: AsyncMutex::new(SessionInner { client, tree }),
    });
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.insert(key, session);
    }
    Ok(())
}

/// Drop remote metadata/byte caches (connections stay open).
pub(crate) fn clear_caches() {
    let mgr = manager();
    if let Ok(mut m) = mgr.meta.lock() {
        m.clear();
    }
    if let Ok(mut b) = mgr.bytes.lock() {
        b.0.clear();
        b.1.clear();
    }
}

pub(crate) fn disconnect(conn: &SmbConnection) {
    let key = conn.key();
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.remove(&key);
    }
    // Drop cached metadata/bytes because saved credentials or share content may change.
    clear_caches();
}

/// Remove a saved connection's password from the OS credential store.
pub(crate) fn forget_saved_password(conn: &SmbConnection) {
    crate::secrets::delete_password(&conn.key());
}

pub(crate) fn is_connected_path(conn: &SmbConnection) -> bool {
    let key = conn.key();
    manager()
        .sessions
        .lock()
        .ok()
        .is_some_and(|m| m.contains_key(&key))
}

/// Connected path roots in a stable order.
pub(crate) fn connected_paths() -> Vec<SmbConnection> {
    let mut v: Vec<SmbConnection> = manager()
        .sessions
        .lock()
        .ok()
        .map(|m| m.values().map(|s| s.conn.clone()).collect())
        .unwrap_or_default();
    v.sort_by_key(|a| a.display_path());
    v
}

/// Check whether `path` is inside the root represented by `conn`.
pub(crate) fn conn_contains_path(conn: &SmbConnection, path: &Path) -> bool {
    let Some(sp) = parse_path(path) else {
        return false;
    };
    let c = conn.normalized();
    if !sp.host.eq_ignore_ascii_case(&c.host) || !sp.share.eq_ignore_ascii_case(&c.share) {
        return false;
    }
    c.path.is_empty() || sp.path == c.path || sp.path.starts_with(&format!("{}/", c.path))
}

/// Read metadata, using the short-lived cache populated by directory listings.
pub(crate) fn metadata(path: &Path) -> Option<SmbMeta> {
    if let Some(meta) = cached_meta(path) {
        return Some(meta);
    }
    let (sp, session) = session_for_path(path)?;
    if sp.path.is_empty() {
        let meta = SmbMeta {
            len: 0,
            modified: None,
            created: None,
            is_dir: true,
        };
        store_meta(path, meta.clone());
        return Some(meta);
    }
    let remote = sp.path.clone();
    let res = manager().rt.block_on(async {
        let mut guard = session.inner.lock().await;
        let s = &mut *guard;
        s.client.stat(&mut s.tree, &remote).await
    });
    match res {
        Ok(info) => {
            let meta = SmbMeta {
                len: info.size,
                modified: info.modified.to_system_time(),
                created: info.created.to_system_time(),
                is_dir: info.is_directory,
            };
            store_meta(path, meta.clone());
            Some(meta)
        }
        Err(_) => None,
    }
}

fn entry_meta(entry: &smb2::DirectoryEntry) -> SmbMeta {
    SmbMeta {
        len: entry.size,
        modified: entry.modified.to_system_time(),
        created: entry.created.to_system_time(),
        is_dir: entry.is_directory,
    }
}

/// List a remote directory in the same shape as `fs_scan::list_fs_dir`.
pub(crate) fn list_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    let (sp, session) =
        session_for_path(dir).ok_or_else(|| crate::i18n::t("SMB 共享未连接").to_string())?;
    let remote = sp.path.clone();
    let entries = manager()
        .rt
        .block_on(async {
            let mut guard = session.inner.lock().await;
            let s = &mut *guard;
            s.client.list_directory(&mut s.tree, &remote).await
        })
        .map_err(friendly_error)?;
    let mut files = Vec::new();
    let mut dirs = HashSet::new();
    let mut hidden_unsupported = 0usize;
    for e in entries {
        if e.name.is_empty() || e.name == "." || e.name == ".." {
            continue;
        }
        // Do not follow remote reparse points/junctions while browsing.
        if e.is_link() {
            continue;
        }
        let full = join(dir, &e.name);
        if hidden_or_system(&full) || e.attributes.contains(FileAttributes::HIDDEN) {
            continue;
        }
        store_meta(&full, entry_meta(&e));
        if e.is_directory {
            dirs.insert(full);
        } else if is_media_ext(&full) || is_archive_ext(&full) || show_unsupported {
            files.push(full);
        } else {
            hidden_unsupported += 1;
        }
    }
    Ok((files, dirs, hidden_unsupported))
}

/// Download a remote file into the in-memory cache (bounded by count and size).
pub(crate) fn read_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    let meta = metadata(path)?;
    if meta.is_dir || meta.len > MAX_SMB_READ_BYTES {
        return None;
    }
    let key = key_of(path);
    let cache_hit = |key: &str| -> Option<Arc<Vec<u8>>> {
        let guard = manager().bytes.lock().ok()?;
        let c = guard.0.get(key)?;
        (c.len == meta.len && c.modified == meta.modified).then(|| c.data.clone())
    };
    if let Some(data) = cache_hit(&key) {
        return Some(data);
    }
    // Serialize remote downloads so concurrent thumb/preview/meta workers share
    // one transfer instead of fetching the same file several times.
    let _fetch = manager().fetch_lock.lock().ok()?;
    if let Some(data) = cache_hit(&key) {
        return Some(data);
    }
    let (sp, session) = session_for_path(path)?;
    let remote = sp.path.clone();
    let data = manager()
        .rt
        .block_on(async {
            let mut guard = session.inner.lock().await;
            let s = &mut *guard;
            s.client.read_file_pipelined(&mut s.tree, &remote).await
        })
        .ok()?;
    let data = Arc::new(data);
    if data.len() as u64 <= BYTE_CACHE_MAX_FILE_BYTES
        && let Ok(mut guard) = manager().bytes.lock()
    {
        let (map, order) = &mut *guard;
        map.insert(
            key.clone(),
            CachedBytes {
                len: meta.len,
                modified: meta.modified,
                data: data.clone(),
            },
        );
        order.retain(|k| k != &key);
        order.push_back(key);
        while map.len() > BYTE_CACHE_MAX_ENTRIES {
            let Some(old) = order.pop_front() else {
                break;
            };
            map.remove(&old);
        }
    }
    Some(data)
}

/// Materialize a remote file into a local temp cache file for ffmpeg/audio
/// playback or other tools that only accept local paths.
pub(crate) fn materialize(path: &Path) -> Option<PathBuf> {
    let meta = metadata(path)?;
    if meta.is_dir {
        return None;
    }
    let dir = crate::paths::app_data_dir(AppDirKind::Cache).join("smb_cache");
    let _ = std::fs::create_dir_all(&dir);
    let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
    sha2::Digest::update(
        &mut hasher,
        format!(
            "{}:{}:{}",
            key_of(path),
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
    let data = read_file(path)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_joins_smb_paths() {
        let root = parse_path(Path::new("smb://nas/photos")).unwrap();
        assert_eq!(root.host, "nas");
        assert_eq!(root.share, "photos");
        assert_eq!(root.path, "");
        let normal = smb_root("nas", "photos");
        let child = join(&normal, "2024");
        assert_eq!(child, PathBuf::from("smb://nas/photos/2024"));
        let file = join(&child, "a.jpg");
        assert_eq!(file, PathBuf::from("smb://nas/photos/2024/a.jpg"));
        assert_eq!(parent(&file), Some(child.clone()));
        assert_eq!(parent(&child), Some(normal.clone()));
        assert_eq!(parent(&normal), None);
        assert_eq!(
            path_components(&file),
            vec![normal, PathBuf::from("smb://nas/photos/2024"), file]
        );
    }

    #[test]
    fn smb_addr_formats_ipv4_and_ipv6_hosts() {
        assert_eq!(smb_addr("nas"), "nas:445");
        assert_eq!(smb_addr("nas:1445"), "nas:1445");
        assert_eq!(smb_addr("::1"), "[::1]:445");
        assert_eq!(smb_addr("[::1]"), "[::1]:445");
        assert_eq!(smb_addr("[::1]:1445"), "[::1]:1445");
    }

    #[test]
    fn smb_detection_and_labels() {
        assert!(is_smb_path(Path::new("smb://nas/photos/a.jpg")));
        assert!(!is_smb_path(Path::new(r"C:\photos\a.jpg")));
        assert_eq!(display_path(Path::new("smb://nas/photos")), "//nas/photos");
        assert_eq!(
            display_path(Path::new("smb://nas/photos/a.jpg")),
            "//nas/photos/a.jpg"
        );
        assert_eq!(crumb_label(Path::new("smb://nas/photos/a.jpg")), "a.jpg");
        assert_eq!(crumb_label(Path::new("smb://nas/photos")), "//nas/photos");
        let file = Path::new("smb://nas/photos/2024/a.JPG");
        assert_eq!(file.file_name().unwrap(), "a.JPG");
        assert_eq!(
            file.extension()
                .and_then(|e| e.to_str())
                .unwrap()
                .to_lowercase(),
            "jpg"
        );
    }

    #[test]
    fn connection_config_normalizes_and_uses_guest() {
        let c = SmbConnection {
            host: " smb://NAS/ ".into(),
            share: "/photos/".into(),
            path: r"\2024\旅行".into(),
            domain: "WORKGROUP".into(),
            username: "alice".into(),
            password: "secret".into(),
            password_saved: false,
            guest: false,
        };
        let n = c.normalized();
        assert_eq!(n.host, "NAS");
        assert_eq!(n.share, "photos");
        assert_eq!(n.path, "2024/旅行");
        assert_eq!(n.key(), "nas:photos:2024/旅行");
        assert_eq!(n.display_path(), "//NAS/photos/2024/旅行");
        assert_eq!(n.root_path(), PathBuf::from("smb://NAS/photos/2024/旅行"));
        let root = SmbConnection {
            path: String::new(),
            ..c.clone()
        }
        .normalized();
        assert_eq!(root.key(), "nas:photos:");
        assert_eq!(root.display_path(), "//NAS/photos");
        assert_eq!(
            smb_root(&n.host, &n.share),
            PathBuf::from("smb://NAS/photos")
        );
        assert!(conn_contains_path(&root, &n.root_path()));
        assert!(conn_contains_path(
            &n,
            Path::new("smb://NAS/photos/2024/旅行/a.jpg")
        ));
        assert!(!conn_contains_path(
            &n,
            Path::new("smb://NAS/photos/2025/a.jpg")
        ));
        let cfg = n.client_config();
        assert_eq!(cfg.addr, "NAS:445");
        assert_eq!(cfg.username, "alice");
        assert_eq!(cfg.domain, "WORKGROUP");
        assert_eq!(cfg.password, "secret");
        assert!(cfg.auto_reconnect);

        let guest = SmbConnection {
            host: "192.168.1.5:1445".into(),
            share: "share".into(),
            username: "ignored".into(),
            password: "ignored".into(),
            guest: true,
            ..Default::default()
        };
        let cfg = guest.client_config();
        assert_eq!(cfg.addr, "192.168.1.5:1445");
        assert_eq!(cfg.username, "Guest");
        assert!(cfg.password.is_empty());
        assert!(cfg.domain.is_empty());
    }

    #[test]
    fn connect_refused_reports_error_without_registering_session() {
        let c = SmbConnection {
            host: "127.0.0.1:1".into(),
            share: "x".into(),
            guest: true,
            ..Default::default()
        };
        let err = connect(&c).unwrap_err();
        assert!(!err.is_empty());
        assert!(!is_connected_path(&c));
    }

    #[test]
    fn persisted_connection_strips_guest_and_empty_credentials() {
        let guest = SmbConnection {
            host: "nas".into(),
            share: "photos".into(),
            domain: "WORKGROUP".into(),
            username: "alice".into(),
            password: "secret".into(),
            password_saved: true,
            guest: true,
            ..Default::default()
        };
        let stored = guest.with_persisted_credentials().unwrap();
        assert!(stored.username.is_empty());
        assert!(stored.domain.is_empty());
        assert!(stored.password.is_empty());
        assert!(!stored.password_saved);

        let empty = SmbConnection {
            host: "nas".into(),
            share: "photos".into(),
            username: "alice".into(),
            ..Default::default()
        };
        let stored = empty.with_persisted_credentials().unwrap();
        assert!(stored.password.is_empty());
        assert!(!stored.password_saved);
    }

    #[test]
    fn validates_connection_fields() {
        let mut c = SmbConnection::default();
        assert!(c.validate().is_err());
        c.host = "nas".into();
        assert!(c.validate().is_err());
        c.share = "photos".into();
        assert!(c.validate().is_err());
        c.guest = true;
        assert!(c.validate().is_ok());
    }
}
