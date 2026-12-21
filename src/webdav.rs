//! WebDAV client and virtual `webdav://` / `webdavs://` path helpers.
//!
//! WebDAV paths mirror the server URL path with the scheme mapped to
//! `webdav://` (HTTP) or `webdavs://` (HTTPS), e.g.
//! `https://nas.local:5006/dav/photos/2024/a.jpg` becomes
//! `webdavs://nas.local:5006/dav/photos/2024/a.jpg`.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::{Duration, SystemTime};

use percent_encoding::percent_decode_str;
use reqwest::Method;
use reqwest::blocking::{Client, RequestBuilder};
use roxmltree::Document;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::remote::{
    MAX_REMOTE_READ_BYTES, RemoteCaches, RemoteMeta, classify_dir_entries, materialize_cached,
    path_within_root,
};

pub(crate) const PREFIX_HTTP: &str = "webdav://";
pub(crate) const PREFIX_HTTPS: &str = "webdavs://";
const SECRET_SERVICE: &str = "PikoViewer.WebDAV";
const MAX_PROPFIND_BODY_BYTES: u64 = 16 * 1024 * 1024;
const PROPFIND_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:">
  <d:prop>
    <d:resourcetype/>
    <d:getcontentlength/>
    <d:getlastmodified/>
  </d:prop>
</d:propfind>"#;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WebDavConnection {
    /// Base URL, e.g. `https://nas.local:5006/dav`.
    pub url: String,
    /// Optional subdirectory below the URL path; acts as the tree root.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub username: String,
    /// Runtime-only password; saved passwords live in the OS keyring.
    #[serde(default, skip_serializing)]
    pub password: String,
    #[serde(default)]
    pub password_saved: bool,
    /// Opt-in for self-signed HTTPS certificates on local NAS devices.
    #[serde(default)]
    pub insecure_tls: bool,
}

fn normalize_url_string(raw: &str) -> Result<String, String> {
    let mut s = raw.trim().to_string();
    if let Some(rest) = s.strip_prefix("webdavs://") {
        s = format!("https://{rest}");
    } else if let Some(rest) = s.strip_prefix("webdav://") {
        s = format!("http://{rest}");
    } else if !s.contains("://") {
        s = format!("http://{s}");
    }
    s = s.trim_end_matches('/').to_string();
    let url = Url::parse(&s).map_err(|_| crate::i18n::t("请填写有效的 WebDAV 地址").to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(crate::i18n::t("WebDAV 地址必须以 http:// 或 https:// 开头").to_string());
    }
    if url.host_str().is_none() {
        return Err(crate::i18n::t("请填写有效的 WebDAV 主机地址").to_string());
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(crate::i18n::t("WebDAV 地址不能包含查询参数或片段").to_string());
    }
    Ok(url.to_string().trim_end_matches('/').to_string())
}

fn normalized_url(conn: &WebDavConnection) -> Result<Url, String> {
    let s = normalize_url_string(&conn.url)?;
    Url::parse(&s).map_err(|_| crate::i18n::t("请填写有效的 WebDAV 地址").to_string())
}

fn virtual_root_for_url(url: &Url) -> String {
    let scheme = if url.scheme() == "https" {
        PREFIX_HTTPS
    } else {
        PREFIX_HTTP
    };
    let mut host = url.host_str().unwrap_or_default().to_string();
    if host.contains(':') && !host.starts_with('[') {
        host = format!("[{host}]");
    }
    if let Some(port) = url.port() {
        host.push(':');
        host.push_str(&port.to_string());
    }
    let mut out = format!("{scheme}{host}");
    for seg in url.path().split('/').filter(|s| !s.is_empty()) {
        out.push('/');
        out.push_str(&percent_decode_str(seg).decode_utf8_lossy());
    }
    out
}

fn join_virtual(base: &str, rel: &str) -> PathBuf {
    let rel = rel.trim_matches('/');
    let base = base.trim_end_matches('/');
    if rel.is_empty() {
        PathBuf::from(base)
    } else {
        PathBuf::from(format!("{base}/{rel}"))
    }
}

impl WebDavConnection {
    pub(crate) fn normalized(&self) -> Self {
        let url = normalize_url_string(&self.url).unwrap_or_else(|_| {
            self.url
                .trim()
                .trim_start_matches("webdavs://")
                .trim_start_matches("webdav://")
                .trim_end_matches('/')
                .to_string()
        });
        Self {
            url,
            path: self
                .path
                .trim()
                .replace('\\', "/")
                .trim_matches('/')
                .to_string(),
            username: self.username.trim().to_string(),
            password: self.password.clone(),
            password_saved: self.password_saved,
            insecure_tls: self.insecure_tls,
        }
    }

    pub(crate) fn key(&self) -> String {
        let c = self.normalized();
        format!("webdav|{}|{}|{}", c.url, c.path, c.username)
    }

    pub(crate) fn root_path(&self) -> PathBuf {
        let c = self.normalized();
        match normalized_url(&c) {
            Ok(url) => {
                let root = virtual_root_for_url(&url);
                join_virtual(&root, &c.path)
            }
            Err(_) => PathBuf::from(format!("webdav://{}", c.url)),
        }
    }

    pub(crate) fn display_path(&self) -> String {
        let c = self.normalized();
        match normalized_url(&c) {
            Ok(url) => {
                let root = join_virtual(&virtual_root_for_url(&url), &c.path);
                display_path(&root)
            }
            Err(_) => c.url,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let c = self.normalized();
        normalized_url(&c)?;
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

    fn client(&self) -> Result<Client, String> {
        Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(30))
            .danger_accept_invalid_certs(self.insecure_tls)
            .user_agent(format!("PikoViewer/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| crate::i18n::tf("无法创建 WebDAV 客户端：{}", &[&e.to_string()]))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct WebDavEntry {
    pub(crate) is_dir: bool,
    pub(crate) len: u64,
    pub(crate) modified: Option<SystemTime>,
}

struct Session {
    conn: WebDavConnection,
    base_url: Url,
    root_virtual: String,
    root_rel: String,
    password: String,
    client: Client,
}

struct WebDavManager {
    sessions: StdMutex<HashMap<String, Arc<Session>>>,
    caches: RemoteCaches,
}

static MANAGER: OnceLock<WebDavManager> = OnceLock::new();

fn manager() -> &'static WebDavManager {
    MANAGER.get_or_init(|| WebDavManager {
        sessions: StdMutex::new(HashMap::new()),
        caches: RemoteCaches::new(),
    })
}

pub(crate) fn is_webdav_path(p: &Path) -> bool {
    let s = p.to_string_lossy();
    s.starts_with(PREFIX_HTTP) || s.starts_with(PREFIX_HTTPS)
}

pub(crate) fn parse_path_parts(p: &Path) -> Option<(String, bool, String)> {
    let s = p.to_string_lossy();
    let (tls, rest) = if let Some(r) = s.strip_prefix(PREFIX_HTTPS) {
        (true, r)
    } else {
        (false, s.strip_prefix(PREFIX_HTTP)?)
    };
    let rest = rest.trim_end_matches('/');
    let (host, path) = match rest.split_once('/') {
        Some((host, path)) => (host, path),
        None => (rest, ""),
    };
    if host.is_empty() {
        return None;
    }
    Some((host.to_string(), tls, path.to_string()))
}

fn session_for_path(path: &Path) -> Option<(String, Arc<Session>)> {
    let raw = path.to_string_lossy();
    let trimmed = raw.trim_end_matches('/');
    let sessions = manager().sessions.lock().ok()?;
    let mut best: Option<(usize, String, Arc<Session>)> = None;
    for session in sessions.values() {
        let root = session.root_virtual.as_str();
        let inside = trimmed == root
            || trimmed
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('/'));
        if !inside {
            continue;
        }
        let rel = trimmed
            .strip_prefix(root)
            .unwrap_or("")
            .trim_start_matches('/')
            .to_string();
        if best.as_ref().is_none_or(|(len, _, _)| root.len() > *len) {
            best = Some((root.len(), rel, session.clone()));
        }
    }
    best.map(|(_, rel, session)| (rel, session))
}

fn session_for_conn(conn: &WebDavConnection) -> Option<Arc<Session>> {
    manager()
        .sessions
        .lock()
        .ok()?
        .get(&conn.normalized().key())
        .cloned()
}

fn build_url(base: &Url, rel: &str) -> Result<Url, String> {
    let mut url = base.clone();
    {
        let mut segs = url
            .path_segments_mut()
            .map_err(|_| crate::i18n::t("请填写有效的 WebDAV 地址").to_string())?;
        for seg in rel.split('/').filter(|s| !s.is_empty()) {
            segs.push(seg);
        }
    }
    Ok(url)
}

fn request_url(session: &Session, rel_virtual: &str) -> Result<Url, String> {
    let mut rel = String::new();
    if !session.root_rel.is_empty() {
        rel.push_str(&session.root_rel);
    }
    let extra = rel_virtual.trim_matches('/');
    if !extra.is_empty() {
        if !rel.is_empty() {
            rel.push('/');
        }
        rel.push_str(extra);
    }
    build_url(&session.base_url, &rel)
}

fn apply_auth(session: &Session, req: RequestBuilder) -> RequestBuilder {
    if session.conn.username.is_empty() && session.password.is_empty() {
        req
    } else if session.password.is_empty() {
        req.basic_auth(&session.conn.username, None::<&str>)
    } else {
        req.basic_auth(&session.conn.username, Some(session.password.as_str()))
    }
}

fn friendly_error(e: impl std::fmt::Display) -> String {
    let msg = e.to_string();
    let lower = msg.to_lowercase();
    if lower.contains("timed out") || lower.contains("timeout") {
        crate::i18n::t("连接超时，请检查主机地址和网络").to_string()
    } else if lower.contains("certificate") || lower.contains("tls") || lower.contains("ssl") {
        crate::i18n::tf("WebDAV TLS 证书校验失败：{}", &[&msg])
    } else if lower.contains("connect") || lower.contains("refused") {
        crate::i18n::tf("无法连接到 WebDAV 服务器：{}", &[&msg])
    } else {
        crate::i18n::tf("WebDAV 错误：{}", &[&msg])
    }
}

fn friendly_status(status: u16) -> String {
    match status {
        401 | 403 => crate::i18n::t("WebDAV 认证失败，请检查用户名和密码").to_string(),
        404 => crate::i18n::t("找不到 WebDAV 路径").to_string(),
        405 => crate::i18n::t("服务器不支持 WebDAV PROPFIND 请求").to_string(),
        _ => crate::i18n::tf("WebDAV 服务器返回错误：HTTP {}", &[&status.to_string()]),
    }
}

fn decoded_url_path(url: &Url) -> String {
    let mut out = String::new();
    for seg in url.path().split('/').filter(|s| !s.is_empty()) {
        out.push('/');
        out.push_str(&percent_decode_str(seg).decode_utf8_lossy());
    }
    if out.is_empty() {
        out.push('/');
    }
    out
}

fn resolve_href_url(request_url: &Url, href: &str) -> Option<Url> {
    let href = href.trim();
    if href.starts_with("http://") || href.starts_with("https://") {
        return Url::parse(href).ok();
    }
    let base = format!("{}/", request_url.as_str().trim_end_matches('/'));
    Url::parse(&base).ok()?.join(href).ok()
}

fn href_relative_to(request_url: &Url, href: &str) -> Option<String> {
    let resolved = resolve_href_url(request_url, href)?;
    let req_path = decoded_url_path(request_url);
    let got_path = decoded_url_path(&resolved);
    if got_path == req_path {
        return None;
    }
    let rest = if req_path == "/" {
        got_path.trim_start_matches('/').to_string()
    } else {
        got_path.strip_prefix(&format!("{req_path}/"))?.to_string()
    };
    if rest.is_empty() || rest.contains('/') {
        return None;
    }
    Some(rest)
}

fn href_is_self(request_url: &Url, href: &str) -> bool {
    resolve_href_url(request_url, href)
        .is_some_and(|url| decoded_url_path(&url) == decoded_url_path(request_url))
}

fn response_href(response: roxmltree::Node<'_, '_>) -> String {
    response
        .children()
        .find(|n| n.has_tag_name("href"))
        .and_then(|n| n.text())
        .or_else(|| {
            response
                .descendants()
                .find(|n| n.has_tag_name("href"))
                .and_then(|n| n.text())
        })
        .unwrap_or("")
        .trim()
        .to_string()
}

fn response_prop<'a, 'input>(
    response: roxmltree::Node<'a, 'input>,
) -> Option<roxmltree::Node<'a, 'input>> {
    let propstat = response
        .children()
        .filter(|n| n.has_tag_name("propstat"))
        .find(|n| {
            n.children()
                .find(|c| c.has_tag_name("status"))
                .and_then(|c| c.text())
                .is_some_and(|s| s.contains(" 200"))
        })
        .or_else(|| response.children().find(|n| n.has_tag_name("propstat")));
    propstat
        .and_then(|ps| ps.children().find(|n| n.has_tag_name("prop")))
        .or_else(|| response.children().find(|n| n.has_tag_name("prop")))
}

fn parse_propfind_entry(prop: roxmltree::Node<'_, '_>) -> WebDavEntry {
    let is_dir = prop.descendants().any(|n| {
        n.has_tag_name("resourcetype") && n.children().any(|c| c.has_tag_name("collection"))
    });
    let len = prop
        .children()
        .find(|n| n.has_tag_name("getcontentlength"))
        .and_then(|n| n.text())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let modified = prop
        .children()
        .find(|n| n.has_tag_name("getlastmodified"))
        .and_then(|n| n.text())
        .and_then(|s| httpdate::parse_http_date(s.trim()).ok());
    WebDavEntry {
        is_dir,
        len,
        modified,
    }
}

fn parse_propfind(xml: &str) -> Result<Vec<(String, WebDavEntry)>, String> {
    let doc = Document::parse(xml)
        .map_err(|e| crate::i18n::tf("无法解析 WebDAV 响应：{}", &[&e.to_string()]))?;
    let mut out = Vec::new();
    for response in doc
        .descendants()
        .filter(|n| n.is_element() && n.has_tag_name("response"))
    {
        let href = response_href(response);
        if href.is_empty() {
            continue;
        }
        let Some(prop) = response_prop(response) else {
            continue;
        };
        out.push((href, parse_propfind_entry(prop)));
    }
    Ok(out)
}

fn propfind(
    session: &Session,
    rel_virtual: &str,
    depth: &str,
) -> Result<(Url, Vec<(String, WebDavEntry)>), String> {
    let url = request_url(session, rel_virtual)?;
    let req = session
        .client
        .request(Method::from_bytes(b"PROPFIND").unwrap(), url.clone())
        .header("Depth", depth)
        .header("Content-Type", "application/xml; charset=utf-8")
        .body(PROPFIND_BODY.to_string());
    let resp = apply_auth(session, req).send().map_err(friendly_error)?;
    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        return Err(friendly_status(status));
    }
    let bytes = read_capped_body(resp, MAX_PROPFIND_BODY_BYTES)
        .ok_or_else(|| crate::i18n::t("WebDAV 响应过大或读取失败").to_string())?;
    let body = String::from_utf8_lossy(&bytes);
    let entries = parse_propfind(&body)?;
    Ok((url, entries))
}

fn metadata_from_entry(entry: &WebDavEntry) -> RemoteMeta {
    RemoteMeta {
        len: entry.len,
        modified: entry.modified,
        created: None,
        is_dir: entry.is_dir,
    }
}

fn entry_for_self(request_url: &Url, entries: &[(String, WebDavEntry)]) -> Option<WebDavEntry> {
    entries
        .iter()
        .find(|(href, _)| href_is_self(request_url, href))
        .or_else(|| entries.first())
        .map(|(_, e)| e.clone())
}

pub(crate) fn connect(conn: &WebDavConnection) -> Result<(), String> {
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
    let client = c.client()?;
    let base_url = normalized_url(&c)?;
    let root_virtual = join_virtual(&virtual_root_for_url(&base_url), &c.path)
        .to_string_lossy()
        .to_string();
    let session = Arc::new(Session {
        conn: c.clone(),
        base_url,
        root_virtual: root_virtual.trim_end_matches('/').to_string(),
        root_rel: c.path.clone(),
        password,
        client,
    });
    let (url, entries) = propfind(&session, "", "0")?;
    let Some(entry) = entry_for_self(&url, &entries) else {
        return Err(crate::i18n::t("找不到 WebDAV 路径").to_string());
    };
    if !entry.is_dir {
        return Err(crate::i18n::t("WebDAV 路径不是文件夹").to_string());
    }
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.insert(key, session);
    }
    Ok(())
}

pub(crate) fn disconnect(conn: &WebDavConnection) {
    if let Ok(mut sessions) = manager().sessions.lock() {
        sessions.remove(&conn.normalized().key());
    }
    manager().caches.clear();
}

pub(crate) fn forget_saved_password(conn: &WebDavConnection) {
    crate::secrets::delete_password_for(SECRET_SERVICE, &conn.normalized().key());
}

pub(crate) fn clear_caches() {
    manager().caches.clear();
}

pub(crate) fn is_connected_path(conn: &WebDavConnection) -> bool {
    session_for_conn(conn).is_some()
}

pub(crate) fn connected_paths() -> Vec<WebDavConnection> {
    let mut v: Vec<WebDavConnection> = manager()
        .sessions
        .lock()
        .ok()
        .map(|m| m.values().map(|s| s.conn.clone()).collect())
        .unwrap_or_default();
    v.sort_by_key(|a| a.display_path());
    v
}

pub(crate) fn conn_contains_path(conn: &WebDavConnection, path: &Path) -> bool {
    path_within_root(&conn.root_path(), path)
}

pub(crate) fn parent(p: &Path) -> Option<PathBuf> {
    let (rel, session) = session_for_path(p)?;
    if rel.is_empty() {
        return None;
    }
    let parent_rel = rel.rsplit_once('/').map(|(a, _)| a).unwrap_or("");
    Some(join_virtual(&session.root_virtual, parent_rel))
}

pub(crate) fn has_session_for(path: &Path) -> bool {
    session_for_path(path).is_some()
}

pub(crate) fn is_session_root(path: &Path) -> bool {
    session_for_path(path).is_some_and(|(rel, _)| rel.is_empty())
}

pub(crate) fn path_components(p: &Path) -> Vec<PathBuf> {
    let Some((host, tls, path)) = parse_path_parts(p) else {
        return Vec::new();
    };
    let scheme = if tls { PREFIX_HTTPS } else { PREFIX_HTTP };
    let mut parts = vec![PathBuf::from(format!("{scheme}{host}"))];
    let mut acc = String::new();
    for comp in path.split('/').filter(|c| !c.is_empty()) {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(join_virtual(&parts[0].to_string_lossy(), &acc));
    }
    parts
}

pub(crate) fn session_path_components(p: &Path) -> Vec<PathBuf> {
    let Some((rel, session)) = session_for_path(p) else {
        return path_components(p);
    };
    let mut parts = vec![PathBuf::from(&session.root_virtual)];
    let mut acc = String::new();
    for comp in rel.split('/').filter(|c| !c.is_empty()) {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(comp);
        parts.push(join_virtual(&session.root_virtual, &acc));
    }
    parts
}

pub(crate) fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(PREFIX_HTTPS) {
        format!("https://{rest}")
    } else if let Some(rest) = s.strip_prefix(PREFIX_HTTP) {
        format!("http://{rest}")
    } else {
        s.to_string()
    }
}

pub(crate) fn crumb_label(p: &Path) -> String {
    if is_session_root(p) {
        return display_path(p);
    }
    let s = p.to_string_lossy();
    let trimmed = s.trim_end_matches('/');
    if let Some((_, last)) = trimmed.rsplit_once('/')
        && !last.is_empty()
    {
        return last.to_string();
    }
    display_path(p)
}

pub(crate) fn cached_metadata(path: &Path) -> Option<RemoteMeta> {
    manager().caches.raw_cached_meta(path)
}

pub(crate) fn metadata(path: &Path) -> Option<RemoteMeta> {
    let caches = &manager().caches;
    if let Some(meta) = caches.cached_meta(path) {
        return Some(meta);
    }
    let (rel, session) = session_for_path(path)?;
    if rel.is_empty() {
        let meta = RemoteMeta {
            len: 0,
            modified: None,
            created: None,
            is_dir: true,
        };
        caches.store_meta(path, meta.clone());
        return Some(meta);
    }
    let (url, entries) = propfind(&session, &rel, "0").ok()?;
    let entry = entry_for_self(&url, &entries)?;
    let meta = metadata_from_entry(&entry);
    caches.store_meta(path, meta.clone());
    Some(meta)
}

pub(crate) fn list_dir(
    dir: &Path,
    show_unsupported: bool,
) -> Result<(Vec<PathBuf>, HashSet<PathBuf>, usize), String> {
    let (rel, session) =
        session_for_path(dir).ok_or_else(|| crate::i18n::t("WebDAV 连接未建立").to_string())?;
    let (url, entries) = propfind(&session, &rel, "1")?;
    let entries = entries.into_iter().filter_map(|(href, entry)| {
        let name = href_relative_to(&url, &href)?;
        if name.is_empty() || name == "." || name == ".." || name.contains('/') {
            return None;
        }
        let full = join_virtual(&dir.to_string_lossy(), &name);
        Some((full, metadata_from_entry(&entry)))
    });
    Ok(classify_dir_entries(
        entries,
        &manager().caches,
        show_unsupported,
    ))
}

fn read_capped_body<R: Read>(reader: R, max: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    reader
        .take(max.saturating_add(1))
        .read_to_end(&mut out)
        .ok()?;
    (out.len() as u64 <= max).then_some(out)
}

pub(crate) fn read_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    let meta = metadata(path)?;
    if meta.is_dir || meta.len > MAX_REMOTE_READ_BYTES {
        return None;
    }
    manager().caches.cached_or_load_bytes(path, &meta, || {
        let (rel, session) = session_for_path(path)?;
        let url = request_url(&session, &rel).ok()?;
        let req = session.client.get(url).header("Accept", "*/*");
        let resp = apply_auth(&session, req).send().ok()?;
        if !resp.status().is_success() {
            return None;
        }
        if resp
            .content_length()
            .is_some_and(|n| n > MAX_REMOTE_READ_BYTES)
        {
            return None;
        }
        read_capped_body(resp, MAX_REMOTE_READ_BYTES).map(Arc::new)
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
    fn parses_and_joins_webdav_paths() {
        let conn = WebDavConnection {
            url: "https://nas.local:5006/dav/".into(),
            path: "photos/2024".into(),
            username: "alice".into(),
            password: "secret".into(),
            password_saved: false,
            insecure_tls: false,
        };
        let n = conn.normalized();
        assert_eq!(n.url, "https://nas.local:5006/dav");
        assert_eq!(
            n.root_path(),
            PathBuf::from("webdavs://nas.local:5006/dav/photos/2024")
        );
        assert_eq!(n.display_path(), "https://nas.local:5006/dav/photos/2024");
        assert_eq!(
            n.key(),
            "webdav|https://nas.local:5006/dav|photos/2024|alice"
        );
        let root = n.root_path();
        let child = join_virtual(&root.to_string_lossy(), "a.jpg");
        assert_eq!(
            child,
            PathBuf::from("webdavs://nas.local:5006/dav/photos/2024/a.jpg")
        );
        let (host, tls, path) = parse_path_parts(&child).unwrap();
        assert_eq!(host, "nas.local:5006");
        assert!(tls);
        assert_eq!(path, "dav/photos/2024/a.jpg");
        assert_eq!(
            display_path(&child),
            "https://nas.local:5006/dav/photos/2024/a.jpg"
        );
        assert_eq!(crumb_label(&child), "a.jpg");
    }

    #[test]
    fn webdav_url_normalization_supports_http_and_webdav_prefix() {
        let a = WebDavConnection {
            url: "webdav://nas.local/dav/".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(a.url, "http://nas.local/dav");
        let b = WebDavConnection {
            url: "nas.local/dav".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(b.url, "http://nas.local/dav");
        assert!(
            WebDavConnection {
                url: "https://nas.local/dav?x=1".into(),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn builds_encoded_request_urls() {
        let base = Url::parse("https://nas.local/dav").unwrap();
        let url = build_url(&base, "photos/2024/旅行/图 1.jpg").unwrap();
        assert_eq!(
            url.as_str(),
            "https://nas.local/dav/photos/2024/%E6%97%85%E8%A1%8C/%E5%9B%BE%201.jpg"
        );
    }

    #[test]
    fn parses_propfind_response() {
        let xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response>
    <D:href>/dav/photos/</D:href>
    <D:propstat>
      <D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop>
      <D:status>HTTP/1.1 200 OK</D:status>
    </D:propstat>
  </D:response>
  <D:response>
    <D:href>/dav/photos/a%20b.jpg</D:href>
    <D:propstat>
      <D:prop>
        <D:resourcetype/>
        <D:getcontentlength>1234</D:getcontentlength>
        <D:getlastmodified>Wed, 16 Dec 2026 10:00:00 GMT</D:getlastmodified>
      </D:prop>
      <D:status>HTTP/1.1 200 OK</D:status>
    </D:propstat>
  </D:response>
</D:multistatus>"#;
        let entries = parse_propfind(xml).unwrap();
        assert_eq!(entries.len(), 2);
        let req = Url::parse("https://nas.local/dav/photos/").unwrap();
        assert!(href_is_self(&req, &entries[0].0));
        assert_eq!(
            href_relative_to(&req, &entries[1].0).as_deref(),
            Some("a b.jpg")
        );
        assert_eq!(href_relative_to(&req, &entries[0].0), None);
        assert_eq!(href_relative_to(&req, "/dav/photos/sub/deep.jpg"), None);
        assert_eq!(href_relative_to(&req, "/dav/other.jpg"), None);
        let e = &entries[1].1;
        assert!(!e.is_dir);
        assert_eq!(e.len, 1234);
        assert!(e.modified.is_some());
        assert!(parse_propfind("<D:multistatus>").is_err());
    }

    #[test]
    fn webdav_validation_rejects_parent_segments_and_bad_scheme() {
        let bad_path = WebDavConnection {
            url: "https://nas.local/dav".into(),
            path: "photos/../secret".into(),
            ..Default::default()
        };
        assert!(bad_path.validate().is_err());
        let bad_scheme = WebDavConnection {
            url: "ftp://nas.local/dav".into(),
            ..Default::default()
        };
        assert!(bad_scheme.validate().is_err());
        let empty_url = WebDavConnection {
            url: "   ".into(),
            ..Default::default()
        };
        assert!(empty_url.validate().is_err());
    }

    #[test]
    fn webdav_client_roundtrip_against_mock_server() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let server = thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                let (mut stream, _) = match listener.accept() {
                    Ok(v) => v,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(_) => break,
                };
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                loop {
                    let n = stream.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..pos]).to_string();
                        let len = head
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|s| s.trim().parse::<usize>().unwrap_or(0))
                            })
                            .unwrap_or(0);
                        let total = pos + 4 + len;
                        while buf.len() < total {
                            let n = stream.read(&mut chunk).unwrap_or(0);
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                        }
                        let first = head.lines().next().unwrap_or("").to_string();
                        let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
                        let depth = head
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("depth:")
                                    .map(|s| s.trim().to_string())
                            })
                            .unwrap_or_default();
                        let dir_xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response><D:href>/dav/</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
  <D:response><D:href>/dav/sub/</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
  <D:response><D:href>/dav/%E5%9B%BE%201.jpg</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>8</D:getcontentlength><D:getlastmodified>Wed, 16 Dec 2026 10:00:00 GMT</D:getlastmodified></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
  <D:response><D:href>/dav/note.txt</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>4</D:getcontentlength></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
</D:multistatus>"#;
                        let self_xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response><D:href>/dav/</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
</D:multistatus>"#;
                        let file_xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response><D:href>/dav/%E5%9B%BE%201.jpg</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>8</D:getcontentlength></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
</D:multistatus>"#;
                        let (status, ctype, body): (&str, &str, Vec<u8>) =
                            if first.starts_with("PROPFIND") && path == "/dav" {
                                if depth == "1" {
                                    (
                                        "207 Multi-Status",
                                        "application/xml",
                                        dir_xml.as_bytes().to_vec(),
                                    )
                                } else {
                                    (
                                        "207 Multi-Status",
                                        "application/xml",
                                        self_xml.as_bytes().to_vec(),
                                    )
                                }
                            } else if first.starts_with("PROPFIND") && path.contains("%E5%9B%BE") {
                                (
                                    "207 Multi-Status",
                                    "application/xml",
                                    file_xml.as_bytes().to_vec(),
                                )
                            } else if first.starts_with("GET") && path == "/dav/%E5%9B%BE%201.jpg" {
                                ("200 OK", "image/jpeg", b"jpegdata".to_vec())
                            } else {
                                ("404 Not Found", "text/plain", b"missing".to_vec())
                            };
                        let resp = format!(
                            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            status,
                            ctype,
                            body.len()
                        );
                        stream.write_all(resp.as_bytes()).unwrap();
                        stream.write_all(&body).unwrap();
                        break;
                    }
                }
            }
        });

        let conn = WebDavConnection {
            url: format!("http://127.0.0.1:{port}/dav"),
            path: String::new(),
            username: "alice".into(),
            password: "secret".into(),
            password_saved: false,
            insecure_tls: false,
        };
        connect(&conn).unwrap();
        assert!(is_connected_path(&conn));
        let root = PathBuf::from(format!("webdav://127.0.0.1:{port}/dav"));
        let (files, dirs, hidden) = list_dir(&root, false).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(dirs.len(), 1);
        assert_eq!(hidden, 1);
        let file = files[0].clone();
        assert_eq!(file.file_name().unwrap(), "图 1.jpg");
        assert!(is_session_root(&root));
        assert!(!is_session_root(&file));
        assert_eq!(parent(&file), Some(root.clone()));
        assert_eq!(parent(&root), None);
        assert_eq!(
            session_path_components(&file),
            vec![root.clone(), file.clone()]
        );
        assert!(conn_contains_path(&conn, &file));
        assert!(!conn_contains_path(
            &conn,
            Path::new("webdav://127.0.0.1:1/dav2/a.jpg")
        ));
        let data = read_file(&file).unwrap();
        assert_eq!(data.as_slice(), b"jpegdata");
        assert_eq!(metadata(&file).unwrap().len, 8);
        disconnect(&conn);
        assert!(!is_connected_path(&conn));
        stop.store(true, Ordering::Relaxed);
        server.join().unwrap();
    }

    #[test]
    fn caps_webdav_response_body_reads() {
        let mut over = std::io::Cursor::new(vec![7u8; 11]);
        assert!(read_capped_body(&mut over, 10).is_none());
        let mut exact = std::io::Cursor::new(vec![7u8; 10]);
        assert_eq!(read_capped_body(&mut exact, 10).unwrap().len(), 10);
    }

    #[test]
    fn materializes_cached_remote_bytes() {
        let path = Path::new("webdav://test.local/dav/image.jpg");
        let meta = RemoteMeta {
            len: 4,
            modified: None,
            created: None,
            is_dir: false,
        };
        let out = materialize_cached(path, &meta, || Some(Arc::new(b"data".to_vec())));
        assert!(out.is_some());
        let out = out.unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"data");
        let _ = std::fs::remove_file(out);
    }
}
