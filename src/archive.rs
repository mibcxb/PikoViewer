//! Reading and listing zip/7z archives through virtual paths.
//!
//! All archive I/O runs on a single service thread. Callers send requests and
//! wait for a reply, so open zip handles are never shared across threads.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::sync::mpsc::{Sender as StdSender, channel};
use std::thread;
use std::time::{Duration, SystemTime};

use crossbeam_channel::{Sender, unbounded};

use crate::media::is_media_ext;
use crate::paths::{
    ArcFormat, arc_format, archive_entry_path, io_path, is_archive_ext, split_archive,
};

type ListResult = (Vec<PathBuf>, HashSet<PathBuf>, Option<String>);
type ZipEntries = (Vec<(String, bool, u64)>, bool);

enum ArchiveReq {
    List {
        archive: PathBuf,
        inner: String,
        reply: StdSender<ListResult>,
    },
    ReadPath {
        path: PathBuf,
        reply: StdSender<Option<Vec<u8>>>,
    },
}

const ARCHIVE_WORKERS: usize = 3;

#[derive(Clone)]
pub(crate) struct ArchiveService {
    txs: Arc<Vec<Sender<ArchiveReq>>>,
    next: Arc<AtomicUsize>,
}

impl ArchiveService {
    pub(crate) fn new() -> Self {
        let mut txs = Vec::with_capacity(ARCHIVE_WORKERS);
        for i in 0..ARCHIVE_WORKERS {
            let (tx, rx) = unbounded::<ArchiveReq>();
            let _ = thread::Builder::new()
                .name(format!("archive-service-{i}"))
                .spawn(move || {
                    let mut store = Store::default();
                    while let Ok(req) = rx.recv() {
                        match req {
                            ArchiveReq::List {
                                archive,
                                inner,
                                reply,
                            } => {
                                let r = store.list_archive_dir(&archive, &inner);
                                let _ = reply.send(r);
                            }
                            ArchiveReq::ReadPath { path, reply } => {
                                let r = store.read_entry_bytes_of_path(&path);
                                let _ = reply.send(r);
                            }
                        }
                    }
                });
            txs.push(tx);
        }
        Self {
            txs: Arc::new(txs),
            next: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn send(&self, req: ArchiveReq) -> bool {
        let len = self.txs.len();
        if len == 0 {
            return false;
        }
        let idx = self.next.fetch_add(1, AtomicOrdering::Relaxed) % len;
        self.txs[idx].send(req).is_ok()
    }

    pub(crate) fn list_archive_dir(&self, archive: &Path, inner: &str) -> ListResult {
        let (tx, rx) = channel();
        if self.send(ArchiveReq::List {
            archive: archive.to_path_buf(),
            inner: inner.to_string(),
            reply: tx,
        }) && let Ok(r) = rx.recv_timeout(Duration::from_secs(20))
        {
            return r;
        }
        (
            Vec::new(),
            HashSet::new(),
            Some(crate::i18n::t("读取压缩包超时").to_string()),
        )
    }

    pub(crate) fn read_entry_bytes_of_path(&self, path: &Path) -> Option<Vec<u8>> {
        let (tx, rx) = channel();
        if self.send(ArchiveReq::ReadPath {
            path: path.to_path_buf(),
            reply: tx,
        }) {
            return rx.recv_timeout(Duration::from_secs(20)).ok().flatten();
        }
        None
    }
}

struct CachedZip {
    len: u64,
    mtime: u64,
    zip: zip::ZipArchive<File>,
}

#[derive(Default)]
struct Store {
    /// Real filesystem zips only. Nested archives are parsed from bytes per request.
    zips: HashMap<PathBuf, CachedZip>,
    order: VecDeque<PathBuf>,
    /// Last decoded 7z entry. Solid 7z blocks cannot be randomly accessed with
    /// `sevenz-rust`; this cache avoids re-decompressing the same entry for
    /// thumbnail/preview/full-view requests. Different entries in the same solid
    /// block still decode from the block start (documented limitation).
    last_7z: Option<Cached7zEntry>,
}

struct Cached7zEntry {
    archive: PathBuf,
    stamp: (u64, u64),
    entry: String,
    data: Vec<u8>,
}

const MAX_NESTED_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
const MAX_7Z_ENTRY_CACHE: usize = 64 * 1024 * 1024;

/// Read at most `max` bytes; return `None` if the source is larger or unreadable.
fn read_capped<R: Read + ?Sized>(reader: &mut R, max: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut limited = (&mut *reader).take(max.saturating_add(1));
    limited.read_to_end(&mut out).ok()?;
    if out.len() as u64 > max {
        None
    } else {
        Some(out)
    }
}

fn read_file_capped(path: &Path, max: u64) -> Option<Vec<u8>> {
    let mut file = File::open(io_path(path)).ok()?;
    if file.metadata().ok()?.len() > max {
        return None;
    }
    read_capped(&mut file, max)
}

impl Store {
    fn file_stamp(path: &Path) -> Option<(u64, u64)> {
        let meta = fs::metadata(io_path(path)).ok()?;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Some((meta.len(), mtime))
    }

    fn list_archive_dir(&mut self, archive: &Path, inner: &str) -> ListResult {
        let prefix = if inner.is_empty() {
            String::new()
        } else {
            format!("{}/", inner.trim_end_matches('/'))
        };
        let list: Option<ZipEntries> =
            if let Some((_outer, nested_archive)) = split_archive(archive) {
                let Some(bytes) = self.read_archive_bytes(archive) else {
                    return (
                        Vec::new(),
                        HashSet::new(),
                        Some(crate::i18n::t("无法读取嵌套压缩包").to_string()),
                    );
                };
                let format_path = Path::new(&nested_archive);
                match arc_format(format_path) {
                    Some(ArcFormat::Zip) => list_zip_entries(Cursor::new(bytes), &prefix),
                    Some(ArcFormat::SevenZ) => {
                        list_7z_entries_from_bytes(&bytes, &prefix).map(|l| (l, false))
                    }
                    None => None,
                }
            } else {
                match arc_format(archive) {
                    Some(ArcFormat::Zip) => self
                        .with_zip(archive, |z| list_zip_entries_archive(z, &prefix))
                        .flatten(),
                    Some(ArcFormat::SevenZ) => self
                        .with_7z(archive, |r| {
                            Some((list_7z_entries(&r.archive().files, &prefix), false))
                        })
                        .flatten(),
                    None => None,
                }
            };

        let Some((list, encrypted)) = list else {
            return (
                Vec::new(),
                HashSet::new(),
                Some(crate::i18n::t("无法打开压缩包（可能已损坏或格式不受支持）").to_string()),
            );
        };
        if encrypted {
            return (
                Vec::new(),
                HashSet::new(),
                Some(crate::i18n::t("压缩包已加密，暂不支持浏览").to_string()),
            );
        }
        let mut files: Vec<PathBuf> = Vec::new();
        let mut dirs: HashSet<PathBuf> = HashSet::new();
        for (name, is_dir, _size) in list {
            let p = archive_entry_path(archive, inner, &name);
            if is_dir {
                dirs.insert(p);
            } else if is_media_ext(&p) || is_archive_ext(&p) {
                files.push(p);
            }
        }
        (files, dirs, None)
    }

    fn read_entry_bytes(&mut self, archive: &Path, entry: &str) -> Option<Vec<u8>> {
        if let Some((_outer, nested_archive)) = split_archive(archive) {
            let bytes = self.read_archive_bytes(archive)?;
            let format_path = Path::new(&nested_archive);
            return match arc_format(format_path)? {
                ArcFormat::Zip => read_zip_entry_from_bytes(bytes, entry),
                ArcFormat::SevenZ => read_7z_file(&bytes, entry),
            };
        }
        match arc_format(archive)? {
            ArcFormat::Zip => self
                .with_zip(archive, |z| read_zip_entry(z, entry))
                .flatten(),
            ArcFormat::SevenZ => self.read_7z_entry_cached(archive, entry),
        }
    }

    fn read_entry_bytes_of_path(&mut self, path: &Path) -> Option<Vec<u8>> {
        let (archive, inner) = split_archive(path)?;
        if inner.is_empty() {
            None
        } else {
            self.read_entry_bytes(&archive, &inner)
        }
    }

    fn read_archive_bytes(&mut self, archive: &Path) -> Option<Vec<u8>> {
        if let Some((outer, inner)) = split_archive(archive) {
            if inner.is_empty() {
                read_file_capped(&outer, MAX_NESTED_BYTES)
            } else {
                let meta = fs::metadata(io_path(&outer)).ok()?;
                if meta.len() > MAX_NESTED_BYTES {
                    return None;
                }
                let bytes = self.read_entry_bytes(&outer, &inner)?;
                (bytes.len() as u64 <= MAX_NESTED_BYTES).then_some(bytes)
            }
        } else {
            read_file_capped(archive, MAX_NESTED_BYTES)
        }
    }

    fn read_7z_entry_cached(&mut self, archive: &Path, entry: &str) -> Option<Vec<u8>> {
        let stamp = Self::file_stamp(archive)?;
        if let Some(c) = &self.last_7z
            && c.archive == archive
            && c.stamp == stamp
            && c.entry == entry
        {
            return Some(c.data.clone());
        }
        let data = self
            .with_7z(archive, |r| read_7z_entry(r, entry))
            .flatten()?;
        if data.len() <= MAX_7Z_ENTRY_CACHE {
            self.last_7z = Some(Cached7zEntry {
                archive: archive.to_path_buf(),
                stamp,
                entry: entry.to_string(),
                data: data.clone(),
            });
        }
        Some(data)
    }

    fn with_zip<R>(
        &mut self,
        archive: &Path,
        f: impl FnOnce(&mut zip::ZipArchive<File>) -> R,
    ) -> Option<R> {
        let (len, mtime) = Self::file_stamp(archive)?;
        let need_open = match self.zips.get(archive) {
            Some(c) => c.len != len || c.mtime != mtime,
            None => true,
        };
        if need_open {
            let file = File::open(io_path(archive)).ok()?;
            let zip = zip::ZipArchive::new(file).ok()?;
            self.zips
                .insert(archive.to_path_buf(), CachedZip { len, mtime, zip });
            self.order.retain(|p| p != archive);
            self.order.push_back(archive.to_path_buf());
            while self.order.len() > 4 {
                if let Some(old) = self.order.pop_front() {
                    self.zips.remove(&old);
                }
            }
        } else {
            // Refresh LRU position.
            self.order.retain(|p| p != archive);
            self.order.push_back(archive.to_path_buf());
        }
        let cached = self.zips.get_mut(archive)?;
        Some(f(&mut cached.zip))
    }

    fn with_7z<R>(
        &mut self,
        archive: &Path,
        f: impl FnOnce(&mut sevenz_rust::SevenZReader<File>) -> R,
    ) -> Option<R> {
        use sevenz_rust::{Password, SevenZReader};
        let file = File::open(io_path(archive)).ok()?;
        let len = file.metadata().ok()?.len();
        let mut reader = SevenZReader::new(file, len, Password::empty()).ok()?;
        Some(f(&mut reader))
    }
}

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c as u32,
            0x3400..=0x4DBF
                | 0x4E00..=0x9FFF
                | 0x3040..=0x30FF
                | 0xAC00..=0xD7AF
                | 0x20000..=0x2FA1F
        )
    })
}

fn suspicious_non_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c as u32,
            0x0250..=0x036F | 0x0370..=0x052F | 0x0590..=0x08FF
        )
    })
}

/// Decode a raw ZIP filename.
/// - Flagged UTF-8 is always decoded as UTF-8.
/// - Unflagged bytes that are valid UTF-8 are kept as UTF-8 unless they look
///   like GBK bytes that accidentally form valid UTF-8 (Greek/Cyrillic glyphs
///   where GBK yields CJK).
/// - Other legacy bytes use GBK (strict, Windows) and fall back to CP437.
///
/// Backslashes are normalized to `/`.
pub(crate) fn decode_zip_name(raw: &[u8], utf8_flag: bool) -> String {
    let decoded = if utf8_flag {
        String::from_utf8_lossy(raw).into_owned()
    } else if let Ok(utf8) = std::str::from_utf8(raw) {
        if utf8.is_ascii() || has_cjk(utf8) {
            utf8.to_string()
        } else if let Some(gbk) = decode_legacy_gbk(raw)
            && has_cjk(&gbk)
            && suspicious_non_cjk(utf8)
        {
            gbk
        } else {
            utf8.to_string()
        }
    } else if let Some(s) = decode_legacy_gbk(raw) {
        s
    } else {
        decode_cp437(raw)
    };
    decoded.replace('\\', "/").replace('\0', "")
}

fn decoded_zip_entry_name(e: &zip::read::ZipFile<'_>) -> String {
    let raw = e.name_raw();
    // The zip crate decodes flagged UTF-8 directly and unflagged names as
    // CP437, so equality with `name()` tells us whether the UTF-8 flag is set.
    let utf8_flag = std::str::from_utf8(raw)
        .map(|s| e.name() == s)
        .unwrap_or(false);
    decode_zip_name(raw, utf8_flag)
}

fn decode_legacy_gbk(raw: &[u8]) -> Option<String> {
    let (text, _, had_errors) = encoding_rs::GBK.decode(raw);
    if had_errors {
        None
    } else {
        Some(text.into_owned())
    }
}

fn decode_cp437(raw: &[u8]) -> String {
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";
    let chars: Vec<char> = HIGH.chars().collect();
    let mut out = String::with_capacity(raw.len());
    for &b in raw {
        if b < 0x80 {
            out.push(b as char);
        } else {
            out.push(
                chars
                    .get((b - 0x80) as usize)
                    .copied()
                    .unwrap_or('\u{FFFD}'),
            );
        }
    }
    out
}

fn collect_zip_entries(
    mut entries: impl Iterator<Item = (String, bool, u64, bool)>,
    prefix: &str,
) -> ZipEntries {
    let mut map: HashMap<String, (bool, u64)> = HashMap::new();
    let mut encrypted = false;
    for (raw_name, is_dir, size, is_encrypted) in entries.by_ref() {
        encrypted |= is_encrypted;
        let name = raw_name;
        if !name.starts_with(prefix) {
            continue;
        }
        let rest = &name[prefix.len()..];
        if rest.is_empty() {
            continue;
        }
        let comp = rest.split('/').next().unwrap_or("").to_string();
        if comp.is_empty() {
            continue;
        }
        let comp_is_dir = rest.contains('/') || rest.ends_with('/') || is_dir;
        map.entry(comp).or_insert((comp_is_dir, size));
    }
    (
        map.into_iter().map(|(n, (d, s))| (n, d, s)).collect(),
        encrypted,
    )
}

fn list_zip_entries_archive(z: &mut zip::ZipArchive<File>, prefix: &str) -> Option<ZipEntries> {
    let mut raw = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let e = z.by_index(i).ok()?;
        raw.push((
            decoded_zip_entry_name(&e),
            e.is_dir(),
            e.size(),
            e.encrypted(),
        ));
    }
    Some(collect_zip_entries(raw.into_iter(), prefix))
}

pub(crate) fn list_zip_entries<R: Read + Seek>(mut source: R, prefix: &str) -> Option<ZipEntries> {
    let mut z = zip::ZipArchive::new(&mut source).ok()?;
    let mut raw = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let e = z.by_index(i).ok()?;
        raw.push((
            decoded_zip_entry_name(&e),
            e.is_dir(),
            e.size(),
            e.encrypted(),
        ));
    }
    Some(collect_zip_entries(raw.into_iter(), prefix))
}

pub(crate) fn list_7z_entries(
    entries: &[sevenz_rust::SevenZArchiveEntry],
    prefix: &str,
) -> Vec<(String, bool, u64)> {
    let mut map: HashMap<String, (bool, u64)> = HashMap::new();
    for e in entries {
        let name = e.name.trim_start_matches('/').to_string();
        if !name.starts_with(prefix) {
            continue;
        }
        let rest = &name[prefix.len()..];
        if rest.is_empty() {
            continue;
        }
        let comp = rest.split('/').next().unwrap_or("").to_string();
        if comp.is_empty() {
            continue;
        }
        let comp_is_dir = rest.contains('/') || rest.ends_with('/') || e.is_directory;
        map.entry(comp).or_insert((comp_is_dir, e.size));
    }
    map.into_iter().map(|(n, (d, s))| (n, d, s)).collect()
}

fn list_7z_entries_from_bytes(bytes: &[u8], prefix: &str) -> Option<Vec<(String, bool, u64)>> {
    use sevenz_rust::{Password, SevenZReader};
    let r = SevenZReader::new(Cursor::new(bytes), bytes.len() as u64, Password::empty()).ok()?;
    Some(list_7z_entries(&r.archive().files, prefix))
}

/// Find the first entry whose decoded/normalized name matches `entry`.
/// Duplicate names in a ZIP are listed once; reads pick the first matching entry.
fn find_zip_index<R: Read + Seek>(z: &mut zip::ZipArchive<R>, entry: &str) -> Option<usize> {
    let want = entry.replace('\\', "/");
    for i in 0..z.len() {
        let Ok(e) = z.by_index(i) else { continue };
        if decoded_zip_entry_name(&e) == want {
            return Some(i);
        }
    }
    None
}

fn read_zip_entry(z: &mut zip::ZipArchive<File>, entry: &str) -> Option<Vec<u8>> {
    let idx = find_zip_index(z, entry)?;
    let mut f = z.by_index(idx).ok()?;
    if f.size() > MAX_ENTRY_BYTES {
        return None;
    }
    read_capped(&mut f, MAX_ENTRY_BYTES)
}

fn read_zip_entry_from_bytes(bytes: Vec<u8>, entry: &str) -> Option<Vec<u8>> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let idx = find_zip_index(&mut z, entry)?;
    let mut f = z.by_index(idx).ok()?;
    if f.size() > MAX_ENTRY_BYTES {
        return None;
    }
    read_capped(&mut f, MAX_ENTRY_BYTES)
}

fn read_7z_entry(reader: &mut sevenz_rust::SevenZReader<File>, entry: &str) -> Option<Vec<u8>> {
    let mut out: Option<Vec<u8>> = None;
    let mut rejected = false;
    reader
        .for_each_entries(|e, rd| {
            if e.name == entry && !e.is_directory {
                match read_capped(rd, MAX_ENTRY_BYTES) {
                    Some(v) => out = Some(v),
                    None => rejected = true,
                }
                Ok(false)
            } else {
                Ok(true)
            }
        })
        .ok()?;
    if rejected { None } else { out }
}

fn read_7z_file(bytes: &[u8], entry: &str) -> Option<Vec<u8>> {
    use sevenz_rust::{Password, SevenZReader};
    let mut r =
        SevenZReader::new(Cursor::new(bytes), bytes.len() as u64, Password::empty()).ok()?;
    let mut out: Option<Vec<u8>> = None;
    let mut rejected = false;
    r.for_each_entries(|e, rd| {
        if e.name == entry && !e.is_directory {
            match read_capped(rd, MAX_ENTRY_BYTES) {
                Some(v) => out = Some(v),
                None => rejected = true,
            }
            Ok(false)
        } else {
            Ok(true)
        }
    })
    .ok()?;
    if rejected { None } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn zip_roundtrip_lists_and_reads() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("a.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.add_directory("sub/", opts).unwrap();
            zw.start_file("sub/img.png", opts).unwrap();
            zw.write_all(b"hello").unwrap();
            zw.start_file("root.jpg", opts).unwrap();
            zw.write_all(b"root").unwrap();
            zw.finish().unwrap();
        }

        let svc = ArchiveService::new();
        let (files, dirs, _err) = svc.list_archive_dir(&zip_path, "");
        assert!(dirs.iter().any(|p| p.to_string_lossy().contains("sub")));
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("root.jpg"))
        );
        assert_eq!(
            svc.read_entry_bytes_of_path(&archive_entry_path(&zip_path, "sub", "img.png"))
                .unwrap(),
            b"hello"
        );

        let (inner_files, inner_dirs, _err) = svc.list_archive_dir(&zip_path, "sub");
        assert!(inner_dirs.is_empty());
        assert!(
            inner_files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("img.png"))
        );
        assert_eq!(
            svc.read_entry_bytes_of_path(&archive_entry_path(&zip_path, "sub", "img.png"))
                .unwrap(),
            b"hello"
        );
    }

    #[test]
    fn nested_zip_lists_and_reads() {
        let dir = tempfile::tempdir().unwrap();
        let inner_bytes = {
            let mut buf = std::io::Cursor::new(Vec::new());
            {
                let mut zw = zip::ZipWriter::new(&mut buf);
                let opts = zip::write::SimpleFileOptions::default();
                zw.add_directory("pics/", opts).unwrap();
                zw.start_file("pics/img.png", opts).unwrap();
                zw.write_all(b"nested").unwrap();
                zw.finish().unwrap();
            }
            buf.into_inner()
        };
        let outer_path = dir.path().join("outer.zip");
        {
            let file = std::fs::File::create(&outer_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("sub/inner.zip", opts).unwrap();
            zw.write_all(&inner_bytes).unwrap();
            zw.finish().unwrap();
        }
        let nested_archive = archive_entry_path(&outer_path, "sub", "inner.zip");
        let nested_root = crate::paths::archive_root_dir(&nested_archive);
        let svc = ArchiveService::new();
        let (files, dirs, _err) = svc.list_archive_dir(&nested_archive, "");
        assert!(dirs.iter().any(|p| p.to_string_lossy().ends_with("pics")));
        assert!(files.is_empty());
        let (files, _, _err) = svc.list_archive_dir(&nested_archive, "pics");
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("img.png"))
        );
        let entry = archive_entry_path(&nested_archive, "pics", "img.png");
        assert!(entry.starts_with(&nested_root));
        assert_eq!(svc.read_entry_bytes_of_path(&entry).unwrap(), b"nested");
    }

    #[test]
    fn archive_entries_with_bang_slash_components_work() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("weird!.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.add_directory("dir!/", opts).unwrap();
            zw.start_file("dir!/img.png", opts).unwrap();
            zw.write_all(b"bang").unwrap();
            zw.finish().unwrap();
        }
        let svc = ArchiveService::new();
        let (files, dirs, err) = svc.list_archive_dir(&zip_path, "");
        assert!(err.is_none());
        assert!(files.is_empty());
        let dir_entry = dirs
            .iter()
            .find(|p| crate::paths::display_path(p).ends_with("dir!"))
            .cloned()
            .unwrap();
        let (files, _, err) = svc.list_archive_dir(&zip_path, "dir!");
        assert!(err.is_none());
        assert!(files.iter().any(|p| p.ends_with("img.png")));
        let entry = archive_entry_path(&zip_path, "dir!", "img.png");
        assert_eq!(svc.read_entry_bytes_of_path(&entry).unwrap(), b"bang");
        assert_eq!(
            crate::paths::display_path(&entry),
            format!("{}!/dir!/img.png", zip_path.display())
        );
        assert_eq!(
            dir_entry,
            crate::paths::archive_join_inner(&zip_path, "dir!")
        );
    }

    #[test]
    fn zip_backslash_names_are_normalized() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("bs.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("sub\\img.png", opts).unwrap();
            zw.write_all(b"slash").unwrap();
            zw.finish().unwrap();
        }
        let svc = ArchiveService::new();
        let (files, dirs, _err) = svc.list_archive_dir(&zip_path, "");
        assert!(dirs.iter().any(|p| p.to_string_lossy().ends_with("sub")));
        assert!(files.is_empty());
        let (files, _, _err) = svc.list_archive_dir(&zip_path, "sub");
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("img.png"))
        );
        let entry = archive_entry_path(&zip_path, "sub", "img.png");
        assert_eq!(svc.read_entry_bytes_of_path(&entry).unwrap(), b"slash");
    }

    #[test]
    fn utf8_zip_names_list_and_read() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("utf8.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.add_directory("图片/", opts).unwrap();
            zw.start_file("图片/猫咪.png", opts).unwrap();
            zw.write_all(b"utf8-data").unwrap();
            zw.finish().unwrap();
        }
        let svc = ArchiveService::new();
        let (files, dirs, err) = svc.list_archive_dir(&zip_path, "");
        assert!(err.is_none());
        assert!(files.is_empty());
        assert!(dirs.iter().any(|p| p.to_string_lossy().ends_with("图片")));
        let (files, _, err) = svc.list_archive_dir(&zip_path, "图片");
        assert!(err.is_none());
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("猫咪.png"))
        );
        let entry = archive_entry_path(&zip_path, "图片", "猫咪.png");
        assert_eq!(svc.read_entry_bytes_of_path(&entry).unwrap(), b"utf8-data");
    }

    #[test]
    fn decode_zip_name_prefers_utf8_then_legacy() {
        assert_eq!(
            decode_zip_name("中文/文件.txt".as_bytes(), false),
            "中文/文件.txt"
        );
        assert_eq!(
            decode_zip_name("中文/文件.txt".as_bytes(), true),
            "中文/文件.txt"
        );
        assert_eq!(decode_zip_name(b"dir\\sub\\a.png", false), "dir/sub/a.png");
        assert_eq!(
            decode_zip_name(&[0x82, b'.', b't', b'x', b't'], false),
            "é.txt"
        );
        assert_eq!(
            decode_zip_name(&[0xCD, 0xBC, 0xC6, 0xAC, b'.', b'j', b'p', b'g'], false),
            "图片.jpg"
        );
    }

    #[test]
    fn duplicate_zip_entries_are_deduped_first_wins() {
        let entries = vec![
            ("dup.txt".to_string(), false, 10u64, false),
            ("dup.txt".to_string(), false, 20u64, false),
            ("sub/a.png".to_string(), false, 5u64, false),
        ];
        let (list, encrypted) = collect_zip_entries(entries.into_iter(), "");
        assert!(!encrypted);
        let dup = list.iter().find(|(n, _, _)| n == "dup.txt").unwrap();
        assert_eq!(dup.2, 10);
        let sub = list.iter().find(|(n, _, _)| n == "sub").unwrap();
        assert!(sub.1);
    }

    #[test]
    fn capped_reads_reject_oversized_entries() {
        let mut over = Cursor::new(vec![7u8; 11]);
        assert!(read_capped(&mut over, 10).is_none());
        let mut exact = Cursor::new(vec![7u8; 10]);
        assert_eq!(read_capped(&mut exact, 10).unwrap().len(), 10);

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("entry.bin");
        fs::write(&path, vec![1u8; 11]).unwrap();
        assert!(read_file_capped(&path, 10).is_none());
        fs::write(&path, vec![1u8; 10]).unwrap();
        assert_eq!(read_file_capped(&path, 10).unwrap().len(), 10);
    }

    #[test]
    fn corrupt_or_missing_7z_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.7z");
        fs::write(&bad, b"not a 7z archive").unwrap();
        let svc = ArchiveService::new();
        assert!(
            svc.read_entry_bytes_of_path(&archive_entry_path(&bad, "", "a.png"))
                .is_none()
        );
        let (files, dirs, err) = svc.list_archive_dir(&bad, "");
        assert!(files.is_empty() && dirs.is_empty());
        assert!(err.as_deref().unwrap_or("").contains("无法打开压缩包"));
    }
}
