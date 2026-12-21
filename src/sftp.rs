//! SFTP (SSH File Transfer Protocol) client and virtual `sftp://user@host:port/path`
//! path helpers.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::Duration;

use russh::client::Config as SshConfig;
use russh::keys::PrivateKeyWithHashAlg;
use russh_sftp::client::SftpSession;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::sync::Mutex as AsyncMutex;

use crate::remote::{
    MAX_REMOTE_READ_BYTES, RemoteCaches, RemoteMeta, classify_dir_entries, materialize_cached,
    path_within_root, remote_runtime,
};

pub(crate) const PREFIX: &str = "sftp://";
const SECRET_SERVICE: &str = "PikoViewer.SFTP";

fn default_port() -> u16 {
    22
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct SftpConnection {
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    /// Remote directory root; empty means `/`.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub username: String,
    /// Optional private key path; when set, password is used as key passphrase.
    #[serde(default)]
    pub key_path: String,
    /// Runtime-only password / key passphrase; saved secrets live in the OS keyring.
    #[serde(default, skip_serializing)]
    pub password: String,
    #[serde(default)]
    pub password_saved: bool,
}

impl Default for SftpConnection {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: default_port(),
            path: String::new(),
            username: String::new(),
            key_path: String::new(),
            password: String::new(),
            password_saved: false,
        }
    }
}

impl SftpConnection {
    pub(crate) fn normalized(&self) -> Self {
        let host = self
            .host
            .trim()
            .trim_start_matches("sftp://")
            .trim_end_matches('/')
            .to_string();
        let port = if self.port == 0 {
            default_port()
        } else {
            self.port
        };
        let raw_path = self.path.trim().replace('\\', "/");
        let trimmed = raw_path.trim_matches('/');
        let path = if trimmed.is_empty() {
            "/".to_string()
        } else {
            format!("/{trimmed}")
        };
        let key_path = self.key_path.trim().to_string();
        Self {
            host,
            port,
            path,
            username: self.username.trim().to_string(),
            key_path: if key_path.is_empty() {
                String::new()
            } else {
                key_path
            },
            password: self.password.clone(),
            password_saved: self.password_saved,
        }
    }

    pub(crate) fn key(&self) -> String {
        let c = self.normalized();
        format!(
            "sftp|{}@{}:{}{}",
            c.username,
            c.host.to_lowercase(),
            c.port,
            c.path
        )
    }

    fn authority(&self) -> String {
        authority_string(&self.username, &self.host, self.port)
    }

    fn virtual_for_remote(&self, remote_path: &str) -> PathBuf {
        virtual_path_for(&self.authority(), remote_path)
    }

    pub(crate) fn root_path(&self) -> PathBuf {
        let c = self.normalized();
        c.virtual_for_remote(&c.path)
    }

    pub(crate) fn display_path(&self) -> String {
        let c = self.normalized();
        let authority = c.authority();
        if c.path == "/" {
            format!("{PREFIX}{authority}/")
        } else {
            format!("{PREFIX}{authority}{}", c.path)
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let c = self.normalized();
        if c.host.is_empty() {
            return Err(crate::i18n::t("请填写 SFTP 主机地址").to_string());
        }
        if c.host.contains(char::is_whitespace) || c.host.contains('/') {
            return Err(crate::i18n::t("主机地址格式不正确").to_string());
        }
        if c.username.is_empty() {
            return Err(crate::i18n::t("请填写 SFTP 用户名").to_string());
        }
        if c.key_path.is_empty() && c.password.is_empty() && !c.password_saved {
            return Err(crate::i18n::t("请填写密码或选择私钥文件").to_string());
        }
        if c.path.split('/').any(|p| p == ".." || p == ".") {
            return Err(crate::i18n::t("路径格式不正确").to_string());
        }
        Ok(())
    }

    pub(crate) fn with_persisted_credentials(&self) -> Result<Self, String> {
        let mut c = self.normalized();
        crate::secrets::persist_password(
            SECRET_SERVICE,
            &c.key(),
            &mut c.password,
            &mut c.password_saved,
        )?;
        Ok(c)
    }

    fn effective_password(&self) -> Result<String, String> {
        let c = self.normalized();
        crate::secrets::effective_password(SECRET_SERVICE, &c.key(), &c.password, c.password_saved)
    }
}

#[derive(Clone, Debug)]
struct SftpPath {
    user: String,
    host: String,
    port: u16,
    /// Absolute POSIX path, `/` for root, no trailing slash otherwise.
    path: String,
}

fn authority_string(user: &str, host: &str, port: u16) -> String {
    format!("{user}@{host}:{port}")
}

fn virtual_path_for(authority: &str, remote_path: &str) -> PathBuf {
    if remote_path == "/" || remote_path.is_empty() {
        PathBuf::from(format!("{PREFIX}{authority}"))
    } else {
        PathBuf::from(format!("{PREFIX}{authority}{remote_path}"))
    }
}

impl SftpPath {
    fn authority(&self) -> String {
        authority_string(&self.user, &self.host, self.port)
    }

    fn virtual_path(&self, remote_path: &str) -> PathBuf {
        virtual_path_for(&self.authority(), remote_path)
    }
}

fn parse_path(p: &Path) -> Option<SftpPath> {
    let s = p.to_string_lossy();
    let rest = s.strip_prefix(PREFIX)?.trim_end_matches('/');
    let (authority, path_part) = match rest.split_once('/') {
        Some((authority, path_part)) => (authority, path_part),
        None => (rest, ""),
    };
    let (user, host_port) = authority.split_once('@')?;
    if user.is_empty() || host_port.is_empty() {
        return None;
    }
    let (host, port) = match host_port.rsplit_once(':') {
        Some((host, port)) if port.parse::<u16>().is_ok() => (host, port.parse().ok()?),
        _ => (host_port, 22),
    };
    if host.is_empty() {
        return None;
    }
    let trimmed = path_part.trim_matches('/');
    let path = if trimmed.is_empty() {
        "/".to_string()
    } else {
        format!("/{trimmed}")
    };
    Some(SftpPath {
        user: user.to_string(),
        host: host.to_string(),
        port,
        path,
    })
}

pub(crate) fn is_sftp_path(p: &Path) -> bool {
    p.to_string_lossy().starts_with(PREFIX)
}

#[derive(Debug, PartialEq, Eq)]
enum HostKeyStatus {
    Matched,
    Learned,
}

fn default_known_hosts_path() -> PathBuf {
    crate::fs_scan::home_dir().join(".ssh").join("known_hosts")
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pi, mut ti, mut star, mut star_ti) = (0usize, 0usize, None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn host_field_matches(host_field: &str, target: &str) -> bool {
    let mut matched = false;
    for pattern in host_field.split(',').filter(|p| !p.is_empty()) {
        if let Some(negated) = pattern.strip_prefix('!') {
            if wildcard_match(negated, target) {
                return false;
            }
        } else if wildcard_match(pattern, target) {
            matched = true;
        }
    }
    matched
}

fn host_pattern_may_match(pattern: &str, target: &str) -> bool {
    pattern.split(',').filter(|p| !p.is_empty()).any(|p| {
        p.starts_with("|1|")
            || p.strip_prefix('!')
                .map(|negated| wildcard_match(negated, target))
                .unwrap_or_else(|| wildcard_match(p, target))
    })
}

fn verify_host_key(
    host: &str,
    port: u16,
    key: &russh::keys::PublicKey,
    known_hosts_path: &Path,
) -> Result<HostKeyStatus, String> {
    let verify_error = |e: &dyn std::fmt::Display| {
        crate::i18n::tf("无法校验 SFTP 主机密钥：{}", &[&e.to_string()])
    };
    let target = if port == 22 {
        host.to_string()
    } else {
        format!("[{host}]:{port}")
    };
    let contents = match std::fs::read_to_string(known_hosts_path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(verify_error(&e)),
    };
    let mut recorded = false;
    let mut matched = false;
    let mut has_hashed = false;
    if let Some(text) = &contents {
        for (index, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut tokens = line.split_whitespace();
            let mut host_field = tokens.next().unwrap_or("");
            if host_field.starts_with('@') {
                host_field = tokens.next().unwrap_or("");
            }
            let key_type = tokens.next();
            let key_b64 = tokens.next();
            let hashed = host_field
                .split(',')
                .any(|pattern| pattern.starts_with("|1|"));
            has_hashed |= hashed;
            if hashed && raw_line.contains('\t') {
                return Err(verify_error(&format!(
                    "known_hosts line {} uses unsupported tab-separated hashed entry",
                    index + 1
                )));
            }
            let literal_match = host_field_matches(host_field, &target);
            if key_b64.is_none() {
                if literal_match || hashed || host_pattern_may_match(host_field, &target) {
                    return Err(verify_error(&format!(
                        "known_hosts line {} is malformed",
                        index + 1
                    )));
                }
                continue;
            }
            if !literal_match {
                continue;
            }
            let key_text = format!("{} {}", key_type.unwrap_or(""), key_b64.unwrap());
            match russh::keys::PublicKey::from_openssh(&key_text) {
                Ok(parsed) => {
                    recorded = true;
                    if &parsed == key {
                        matched = true;
                    }
                }
                Err(e) => return Err(verify_error(&e)),
            }
        }
        if has_hashed {
            let hashed_keys =
                russh::keys::known_hosts::known_host_keys_path(host, port, known_hosts_path)
                    .map_err(|e| verify_error(&e))?;
            for (_, recorded_key) in hashed_keys {
                recorded = true;
                if &recorded_key == key {
                    matched = true;
                }
            }
        }
    }
    if matched {
        return Ok(HostKeyStatus::Matched);
    }
    if recorded {
        return Err(crate::i18n::t(
            "SFTP 主机密钥与 ~/.ssh/known_hosts 中记录不一致，已拒绝连接（可能是服务器密钥变更或中间人攻击）",
        )
        .to_string());
    }
    russh::keys::known_hosts::learn_known_hosts_path(host, port, key, known_hosts_path)
        .map_err(|e| crate::i18n::tf("无法写入 ~/.ssh/known_hosts：{}", &[&e.to_string()]))?;
    Ok(HostKeyStatus::Learned)
}

struct ClientHandler {
    host: String,
    port: u16,
    known_hosts_path: PathBuf,
    error: Arc<StdMutex<Option<String>>>,
}

impl russh::client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let key = server_public_key.public_key();
        match verify_host_key(&self.host, self.port, &key, &self.known_hosts_path) {
            Ok(_) => Ok(true),
            Err(message) => {
                if let Ok(mut slot) = self.error.lock() {
                    *slot = Some(message);
                }
                Ok(false)
            }
        }
    }
}

struct SessionInner {
    _handle: russh::client::Handle<ClientHandler>,
    sftp: SftpSession,
}

struct Session {
    conn: SftpConnection,
    inner: AsyncMutex<SessionInner>,
}

struct SftpManager {
    sessions: StdMutex<HashMap<String, Arc<Session>>>,
    caches: RemoteCaches,
}

static MANAGER: OnceLock<SftpManager> = OnceLock::new();

fn manager() -> &'static SftpManager {
    MANAGER.get_or_init(|| SftpManager {
        sessions: StdMutex::new(HashMap::new()),
        caches: RemoteCaches::new(),
    })
}

fn session_for_path(path: &Path) -> Option<(SftpPath, Arc<Session>)> {
    let sp = parse_path(path)?;
    let sessions = manager().sessions.lock().ok()?;
    let mut best: Option<(usize, Arc<Session>)> = None;
    for session in sessions.values() {
        let c = &session.conn;
        if !c.username.eq(&sp.user) || !c.host.eq_ignore_ascii_case(&sp.host) || c.port != sp.port {
            continue;
        }
        let inside = if c.path == "/" {
            true
        } else {
            sp.path == c.path || sp.path.starts_with(&format!("{}/", c.path))
        };
        if inside && best.as_ref().is_none_or(|(len, _)| c.path.len() > *len) {
            best = Some((c.path.len(), session.clone()));
        }
    }
    best.map(|(_, s)| (sp, s))
}

fn session_for_conn(conn: &SftpConnection) -> Option<Arc<Session>> {
    manager()
        .sessions
        .lock()
        .ok()?
        .get(&conn.normalized().key())
        .cloned()
}

fn expand_tilde(path: &str) -> PathBuf {
    if path == "~" {
        return crate::fs_scan::home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        return crate::fs_scan::home_dir().join(rest);
    }
    PathBuf::from(path)
}

fn friendly_error(e: impl std::fmt::Display) -> String {
    let msg = e.to_string();
    let lower = msg.to_lowercase();
    if lower.contains("auth") || lower.contains("password") || lower.contains("publickey") {
        crate::i18n::t("SFTP 认证失败，请检查用户名、密码或私钥").to_string()
    } else if lower.contains("timed out") || lower.contains("timeout") {
        crate::i18n::t("连接超时，请检查主机地址和网络").to_string()
    } else if lower.contains("refused") || lower.contains("connect") {
        crate::i18n::tf("无法连接到 SFTP 主机：{}", &[&msg])
    } else if lower.contains("no such file") || lower.contains("not found") {
        crate::i18n::t("找不到 SFTP 路径").to_string()
    } else {
        crate::i18n::tf("SFTP 错误：{}", &[&msg])
    }
}

fn connect_error<E: std::fmt::Display>(e: E, handler_errors: &StdMutex<Option<String>>) -> String {
    if let Some(message) = handler_errors.lock().ok().and_then(|slot| slot.clone()) {
        message
    } else {
        friendly_error(e)
    }
}

async fn authenticate(
    handle: &mut russh::client::Handle<ClientHandler>,
    conn: &SftpConnection,
    password: &str,
) -> Result<(), String> {
    let auth = if !conn.key_path.is_empty() {
        let pass = if password.is_empty() {
            None
        } else {
            Some(password)
        };
        let key_path = expand_tilde(&conn.key_path);
        let key_pair = russh::keys::load_secret_key(&key_path, pass)
            .map_err(|e| crate::i18n::tf("无法读取私钥文件：{}", &[&e.to_string()]))?;
        let hash_alg = handle
            .best_supported_rsa_hash()
            .await
            .map_err(friendly_error)?
            .flatten();
        handle
            .authenticate_publickey(
                &conn.username,
                PrivateKeyWithHashAlg::new(Arc::new(key_pair), hash_alg),
            )
            .await
            .map_err(friendly_error)?
    } else {
        handle
            .authenticate_password(&conn.username, password)
            .await
            .map_err(friendly_error)?
    };
    if !auth.success() {
        return Err(crate::i18n::t("SFTP 认证失败，请检查用户名、密码或私钥").to_string());
    }
    Ok(())
}

async fn open_sftp(
    handle: &russh::client::Handle<ClientHandler>,
    root: &str,
) -> Result<SftpSession, String> {
    let channel = handle
        .channel_open_session()
        .await
        .map_err(friendly_error)?;
    channel
        .request_subsystem(true, "sftp")
        .await
        .map_err(friendly_error)?;
    let sftp = SftpSession::new(channel.into_stream())
        .await
        .map_err(friendly_error)?;
    let root_meta = sftp
        .metadata(root)
        .await
        .map_err(|_| crate::i18n::t("找不到 SFTP 路径").to_string())?;
    if !root_meta.is_dir() {
        return Err(crate::i18n::t("SFTP 路径不是文件夹").to_string());
    }
    Ok(sftp)
}

pub(crate) fn connect(conn: &SftpConnection) -> Result<(), String> {
    conn.validate()?;
    let c = conn.normalized();
    let key = c.key();
    if manager()
        .sessions
        .lock()
        .ok()
        .is_some_and(|m| m.contains_key(&key))
    {
        return Ok(());
    }
    let password = c.effective_password()?;
    let handler_errors = Arc::new(StdMutex::new(None::<String>));
    let handler = ClientHandler {
        host: c.host.clone(),
        port: c.port,
        known_hosts_path: default_known_hosts_path(),
        error: Arc::clone(&handler_errors),
    };
    let session = remote_runtime().block_on(async {
        let config = SshConfig {
            inactivity_timeout: Some(Duration::from_secs(60)),
            keepalive_interval: Some(Duration::from_secs(20)),
            ..Default::default()
        };
        let connect_result = tokio::time::timeout(
            Duration::from_secs(10),
            russh::client::connect(Arc::new(config), (c.host.as_str(), c.port), handler),
        )
        .await
        .map_err(|_| crate::i18n::t("连接超时，请检查主机地址和网络").to_string())?;
        let mut handle = match connect_result {
            Ok(handle) => handle,
            Err(e) => return Err(connect_error(e, &handler_errors)),
        };
        authenticate(&mut handle, &c, &password).await?;
        let sftp = open_sftp(&handle, c.path.as_str()).await?;
        Ok::<_, String>(Session {
            conn: c.clone(),
            inner: AsyncMutex::new(SessionInner {
                _handle: handle,
                sftp,
            }),
        })
    })?;
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.insert(key, Arc::new(session));
    }
    Ok(())
}

pub(crate) fn disconnect(conn: &SftpConnection) {
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.remove(&conn.normalized().key());
    }
    manager().caches.clear();
}

pub(crate) fn forget_saved_password(conn: &SftpConnection) {
    crate::secrets::delete_password_for(SECRET_SERVICE, &conn.normalized().key());
}

pub(crate) fn clear_caches() {
    manager().caches.clear();
}

pub(crate) fn is_connected_path(conn: &SftpConnection) -> bool {
    session_for_conn(conn).is_some()
}

pub(crate) fn connected_paths() -> Vec<SftpConnection> {
    let mut v: Vec<SftpConnection> = manager()
        .sessions
        .lock()
        .ok()
        .map(|m| m.values().map(|s| s.conn.clone()).collect())
        .unwrap_or_default();
    v.sort_by_key(|a| a.display_path());
    v
}

pub(crate) fn conn_contains_path(conn: &SftpConnection, path: &Path) -> bool {
    path_within_root(&conn.root_path(), path)
}

pub(crate) fn parent(p: &Path) -> Option<PathBuf> {
    let sp = parse_path(p)?;
    if sp.path == "/" {
        return None;
    }
    if let Some(session) = session_for_path(p).map(|(_, s)| s)
        && sp.path == session.conn.path
    {
        return None;
    }
    let (parent_part, _) = sp.path.rsplit_once('/')?;
    let parent_path = if parent_part.is_empty() {
        "/"
    } else {
        parent_part
    };
    Some(sp.virtual_path(parent_path))
}

pub(crate) fn has_session_for(path: &Path) -> bool {
    session_for_path(path).is_some()
}

pub(crate) fn is_session_root(path: &Path) -> bool {
    session_for_path(path).is_some_and(|(sp, s)| sp.path == s.conn.path)
}

pub(crate) fn path_components(p: &Path) -> Vec<PathBuf> {
    let Some(sp) = parse_path(p) else {
        return Vec::new();
    };
    let root = sp.virtual_path("/");
    let mut parts = vec![root];
    let mut acc = String::new();
    for comp in sp.path.split('/').filter(|c| !c.is_empty()) {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(sp.virtual_path(&format!("/{acc}")));
    }
    parts
}

pub(crate) fn session_path_components(p: &Path) -> Vec<PathBuf> {
    let Some((sp, session)) = session_for_path(p) else {
        return path_components(p);
    };
    let root = session.conn.root_path();
    let mut parts = vec![root];
    let root_path = session.conn.path.trim_end_matches('/');
    let rest = sp
        .path
        .strip_prefix(root_path)
        .unwrap_or("")
        .trim_matches('/');
    let mut acc = session.conn.path.trim_end_matches('/').to_string();
    for comp in rest.split('/').filter(|c| !c.is_empty()) {
        if acc.is_empty() || !acc.ends_with('/') {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(sp.virtual_path(&acc));
    }
    parts
}

pub(crate) fn display_path(p: &Path) -> String {
    let Some(sp) = parse_path(p) else {
        return p.to_string_lossy().to_string();
    };
    let authority = sp.authority();
    if sp.path == "/" {
        format!("{PREFIX}{authority}/")
    } else {
        format!("{PREFIX}{authority}{}", sp.path)
    }
}

pub(crate) fn crumb_label(p: &Path) -> String {
    if is_session_root(p) {
        return display_path(p);
    }
    let Some(sp) = parse_path(p) else {
        return p.to_string_lossy().to_string();
    };
    if sp.path == "/" {
        return format!("{PREFIX}{}/", sp.authority());
    }
    sp.path
        .rsplit('/')
        .next()
        .unwrap_or(sp.path.as_str())
        .to_string()
}

pub(crate) fn cached_metadata(path: &Path) -> Option<RemoteMeta> {
    manager().caches.raw_cached_meta(path)
}

fn meta_from_attrs(attrs: &russh_sftp::protocol::FileAttributes) -> RemoteMeta {
    RemoteMeta {
        len: attrs.size.unwrap_or(0),
        modified: attrs.modified().ok(),
        created: None,
        is_dir: attrs.is_dir(),
    }
}

pub(crate) fn metadata(path: &Path) -> Option<RemoteMeta> {
    let caches = &manager().caches;
    if let Some(meta) = caches.cached_meta(path) {
        return Some(meta);
    }
    let (sp, session) = session_for_path(path)?;
    if sp.path == session.conn.path {
        let meta = RemoteMeta {
            len: 0,
            modified: None,
            created: None,
            is_dir: true,
        };
        caches.store_meta(path, meta.clone());
        return Some(meta);
    }
    let remote = sp.path.clone();
    let meta = remote_runtime()
        .block_on(async {
            let guard = session.inner.lock().await;
            guard.sftp.metadata(remote.as_str()).await
        })
        .ok()?;
    let meta = meta_from_attrs(&meta);
    caches.store_meta(path, meta.clone());
    Some(meta)
}

pub(crate) fn list_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    let (sp, session) =
        session_for_path(dir).ok_or_else(|| crate::i18n::t("SFTP 连接未建立").to_string())?;
    let remote = sp.path.clone();
    let entries = remote_runtime().block_on(async {
        let guard = session.inner.lock().await;
        let rd = guard
            .sftp
            .read_dir(remote.as_str())
            .await
            .map_err(friendly_error)?;
        let mut out: Vec<(String, bool, bool, RemoteMeta)> = Vec::new();
        for entry in rd {
            let name = entry.file_name();
            let attrs = entry.metadata();
            let file_type = attrs.file_type();
            out.push((
                name.to_string(),
                file_type.is_dir(),
                file_type.is_symlink(),
                meta_from_attrs(&attrs),
            ));
        }
        Ok::<_, String>(out)
    })?;
    let entries = entries
        .into_iter()
        .filter_map(|(name, _is_dir, is_link, meta)| {
            if name.is_empty() || name == "." || name == ".." || is_link {
                return None;
            }
            Some((join(dir, &name), meta))
        });
    Ok(classify_dir_entries(
        entries,
        &manager().caches,
        show_unsupported,
    ))
}

pub(crate) fn join(parent: &Path, name: &str) -> PathBuf {
    let base = parent.to_string_lossy();
    if base.ends_with('/') {
        PathBuf::from(format!("{base}{name}"))
    } else {
        PathBuf::from(format!(
            "{}/{}",
            base.trim_end_matches('/'),
            name.trim_matches('/')
        ))
    }
}

async fn read_limited(sftp: &SftpSession, remote: &str, max: u64) -> Option<Vec<u8>> {
    let file = sftp.open(remote).await.ok()?;
    let mut out = Vec::new();
    file.take(max.saturating_add(1))
        .read_to_end(&mut out)
        .await
        .ok()?;
    (out.len() as u64 <= max).then_some(out)
}

pub(crate) fn read_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    let meta = metadata(path)?;
    if meta.is_dir || meta.len > MAX_REMOTE_READ_BYTES {
        return None;
    }
    manager().caches.cached_or_load_bytes(path, &meta, || {
        let (sp, session) = session_for_path(path)?;
        let remote = sp.path.clone();
        let data = remote_runtime().block_on(async {
            let guard = session.inner.lock().await;
            read_limited(&guard.sftp, remote.as_str(), MAX_REMOTE_READ_BYTES).await
        })?;
        Some(Arc::new(data))
    })
}

pub(crate) fn materialize(path: &Path) -> Option<PathBuf> {
    let meta = metadata(path)?;
    materialize_cached(path, &meta, || read_file(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_joins_sftp_paths() {
        let conn = SftpConnection {
            host: "nas.local".into(),
            port: 2222,
            path: "home/alice/".into(),
            username: "alice".into(),
            key_path: String::new(),
            password: "secret".into(),
            password_saved: false,
        };
        let n = conn.normalized();
        assert_eq!(n.path, "/home/alice");
        assert_eq!(
            n.root_path(),
            PathBuf::from("sftp://alice@nas.local:2222/home/alice")
        );
        assert_eq!(n.display_path(), "sftp://alice@nas.local:2222/home/alice");
        assert!(n.key().starts_with("sftp|alice@nas.local:2222/"));
        let root = n.root_path();
        let child = join(&root, "a.jpg");
        assert_eq!(
            child,
            PathBuf::from("sftp://alice@nas.local:2222/home/alice/a.jpg")
        );
        let sp = parse_path(&child).unwrap();
        assert_eq!(sp.user, "alice");
        assert_eq!(sp.host, "nas.local");
        assert_eq!(sp.port, 2222);
        assert_eq!(sp.path, "/home/alice/a.jpg");
        assert_eq!(parent(&child), Some(root));
        assert_eq!(
            path_components(&child),
            vec![
                PathBuf::from("sftp://alice@nas.local:2222"),
                PathBuf::from("sftp://alice@nas.local:2222/home"),
                PathBuf::from("sftp://alice@nas.local:2222/home/alice"),
                child.clone(),
            ]
        );
        assert_eq!(crumb_label(&child), "a.jpg");
        assert_eq!(
            display_path(Path::new("sftp://alice@nas.local:2222")),
            "sftp://alice@nas.local:2222/"
        );
    }

    #[test]
    fn sftp_root_defaults_to_slash_and_normalizes_validation() {
        let c = SftpConnection {
            host: " sftp://nas.local/ ".into(),
            username: "bob".into(),
            password: "x".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(c.host, "nas.local");
        assert_eq!(c.port, 22);
        assert_eq!(c.path, "/");
        assert_eq!(c.root_path(), PathBuf::from("sftp://bob@nas.local:22"));
        assert_eq!(c.display_path(), "sftp://bob@nas.local:22/");
        assert!(c.validate().is_ok());
        let bad = SftpConnection {
            host: "nas".into(),
            path: "../etc".into(),
            username: "bob".into(),
            password: "x".into(),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
        let missing_auth = SftpConnection {
            host: "nas".into(),
            username: "bob".into(),
            ..Default::default()
        };
        assert!(missing_auth.validate().is_err());
        let zero_port = SftpConnection {
            port: 0,
            ..Default::default()
        }
        .normalized();
        assert_eq!(zero_port.port, 22);
    }

    #[test]
    fn sftp_path_helpers_reject_bad_paths_and_handle_roots() {
        assert!(parse_path(Path::new("sftp://host/path")).is_none());
        assert!(parse_path(Path::new("sftp://@host:22/path")).is_none());
        assert!(parse_path(Path::new("sftp://user@/path")).is_none());

        let conn = SftpConnection {
            host: "nas.local".into(),
            port: 2222,
            path: "home/alice".into(),
            username: "alice".into(),
            password: "secret".into(),
            ..Default::default()
        };
        let root = conn.root_path();
        let child = join(&root, "a.jpg");
        assert!(conn_contains_path(&conn, &child));
        assert!(!conn_contains_path(
            &conn,
            Path::new("sftp://alice@nas.local:2222/home/alice2/a.jpg")
        ));

        // Without a live session, `parent` uses the path structure and
        // breadcrumbs fall back to the virtual root.
        assert_eq!(parent(&child), Some(root.clone()));
        assert_eq!(parent(Path::new("sftp://alice@nas.local:2222")), None);
        assert_eq!(session_path_components(&child), path_components(&child));
        assert!(!is_session_root(&root));
        assert!(list_dir(&root, false).is_err());
        assert!(metadata(&root).is_none());
        assert_eq!(
            crumb_label(Path::new("sftp://alice@nas.local:2222")),
            "sftp://alice@nas.local:2222/"
        );
    }

    const TEST_ED25519_A: &str =
        "AAAAC3NzaC1lZDI1NTE5AAAAIJdD7y3aLq454yWBdwLWbieU1ebz9/cu7/QEXn9OIeZJ";
    const TEST_ED25519_B: &str =
        "AAAAC3NzaC1lZDI1NTE5AAAAIA6rWI3G2sz07DnfFlrouTcysQlj2P+jpNSOEWD9OJ3X";
    const TEST_ECDSA_P256: &str = "AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBMxBTpMIGvo7CnordO7wP0QQRqpBwUjOLl4eMhfucfE1sjTYyK5wmTl1UqoSDS1PtRVTBdl+0+9pquFb46U7fwg=";

    fn test_key(b64: &str) -> russh::keys::PublicKey {
        russh::keys::parse_public_key_base64(b64).unwrap()
    }

    #[test]
    fn sftp_host_key_first_use_learns_then_matches() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let key = test_key(TEST_ED25519_A);

        assert_eq!(
            verify_host_key("nas.local", 2222, &key, &path).unwrap(),
            HostKeyStatus::Learned
        );
        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(contents.contains("[nas.local]:2222 "));
        assert_eq!(
            verify_host_key("nas.local", 2222, &key, &path).unwrap(),
            HostKeyStatus::Matched
        );
        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents.lines().filter(|l| !l.is_empty()).count(), 1);
    }

    #[test]
    fn sftp_host_key_rejects_changed_key_without_rewriting() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let original = format!("[nas.local]:2222 ssh-ed25519 {TEST_ED25519_A}\n");
        std::fs::write(&path, &original).unwrap();

        let err = verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_B), &path).unwrap_err();
        assert!(err.contains("known_hosts"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn sftp_host_key_rejects_different_algorithm_when_host_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let original = format!("[nas.local]:2222 ssh-ed25519 {TEST_ED25519_A}\n");
        std::fs::write(&path, &original).unwrap();

        let err =
            verify_host_key("nas.local", 2222, &test_key(TEST_ECDSA_P256), &path).unwrap_err();
        assert!(err.contains("known_hosts"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn sftp_host_key_learn_failure_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let not_a_dir = dir.path().join("not-a-dir");
        std::fs::write(&not_a_dir, b"x").unwrap();
        let path = not_a_dir.join("known_hosts");

        let err = verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_A), &path).unwrap_err();
        assert!(
            err.contains("known_hosts") || err.contains("SFTP 主机密钥"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn sftp_host_key_malformed_known_hosts_is_not_learned() {
        let dir = tempfile::tempdir().unwrap();
        for original in [
            "[nas.local]:2222 ssh-ed25519 not-base64\n",
            "[nas.local]:2222 ssh-ed25519\n",
            "[nas.local]:2222\n",
            "[nas.local]:2222\tssh-ed25519\n",
        ] {
            let path = dir.path().join("known_hosts");
            std::fs::write(&path, original).unwrap();

            let result = verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_A), &path);
            let err = result.unwrap_err();
            assert!(err.contains("SFTP 主机密钥"), "unexpected error: {err}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        }
    }

    #[test]
    fn sftp_host_key_tab_separated_record_is_matched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let original = format!("[nas.local]:2222\tssh-ed25519\t{TEST_ED25519_A}\n");
        std::fs::write(&path, &original).unwrap();

        assert_eq!(
            verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_A), &path).unwrap(),
            HostKeyStatus::Matched
        );
        assert!(verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_B), &path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn sftp_host_key_unreadable_file_is_reported_without_learning() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        std::fs::create_dir(&path).unwrap();

        let err = verify_host_key("nas.local", 2222, &test_key(TEST_ED25519_A), &path).unwrap_err();
        assert!(
            err.contains("无法校验 SFTP 主机密钥"),
            "unexpected error: {err}"
        );
        assert!(path.is_dir());
    }

    #[test]
    fn sftp_connect_error_prefers_handler_message() {
        let slot = StdMutex::new(Some("host key changed".to_string()));
        assert_eq!(
            connect_error("generic russh error", &slot),
            "host key changed"
        );
        let empty = StdMutex::new(None);
        assert_eq!(
            connect_error("connection refused", &empty),
            friendly_error("connection refused")
        );
    }

    #[test]
    fn sftp_host_key_supports_wildcard_host_patterns() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let original = format!("*.example.com ssh-ed25519 {TEST_ED25519_A}\n");
        std::fs::write(&path, &original).unwrap();

        assert_eq!(
            verify_host_key("nas.example.com", 22, &test_key(TEST_ED25519_A), &path).unwrap(),
            HostKeyStatus::Matched
        );
        let err =
            verify_host_key("nas.example.com", 22, &test_key(TEST_ED25519_B), &path).unwrap_err();
        assert!(err.contains("known_hosts"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn sftp_host_key_fails_closed_on_tab_separated_hashed_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        let original = format!("|1|c2FsdA==|aGFzaA==\tssh-ed25519\t{TEST_ED25519_A}\n");
        std::fs::write(&path, &original).unwrap();

        let err = verify_host_key("nas.local", 22, &test_key(TEST_ED25519_A), &path).unwrap_err();
        assert!(err.contains("SFTP 主机密钥"), "unexpected error: {err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn sftp_client_handler_records_host_key_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("known_hosts");
        std::fs::write(
            &path,
            format!("[nas.local]:2222 ssh-ed25519 {TEST_ED25519_A}\n"),
        )
        .unwrap();

        let errors = Arc::new(StdMutex::new(None::<String>));
        let mut handler = ClientHandler {
            host: "nas.local".into(),
            port: 2222,
            known_hosts_path: path.clone(),
            error: Arc::clone(&errors),
        };

        let ok = remote_runtime().block_on(async {
            use russh::client::Handler as _;
            handler
                .check_server_key(&test_key(TEST_ED25519_A).into())
                .await
                .unwrap()
        });
        assert!(ok);
        assert!(errors.lock().unwrap().is_none());

        let ok = remote_runtime().block_on(async {
            use russh::client::Handler as _;
            handler
                .check_server_key(&test_key(TEST_ED25519_B).into())
                .await
                .unwrap()
        });
        assert!(!ok);
        let message = errors.lock().unwrap().clone().unwrap();
        assert!(message.contains("known_hosts"));
    }

    #[test]
    fn sftp_client_handler_rejects_unwritable_known_hosts() {
        let dir = tempfile::tempdir().unwrap();
        let not_a_dir = dir.path().join("not-a-dir");
        std::fs::write(&not_a_dir, b"x").unwrap();
        let path = not_a_dir.join("known_hosts");
        let errors = Arc::new(StdMutex::new(None::<String>));
        let mut handler = ClientHandler {
            host: "nas.local".into(),
            port: 2222,
            known_hosts_path: path,
            error: Arc::clone(&errors),
        };

        let ok = remote_runtime().block_on(async {
            use russh::client::Handler as _;
            handler
                .check_server_key(&test_key(TEST_ED25519_A).into())
                .await
                .unwrap()
        });
        assert!(!ok);
        let message = errors.lock().unwrap().clone().unwrap();
        assert!(
            message.contains("known_hosts") || message.contains("SFTP 主机密钥"),
            "unexpected error: {message}"
        );
    }
}
