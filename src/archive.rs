//! Reading and listing zip/7z archives through virtual paths.
//!
//! All archive I/O runs on a single service thread. Callers send requests and
//! wait for a reply, so open zip handles are never shared across threads.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek};
use std::path::{Path, PathBuf};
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

#[derive(Clone)]
pub(crate) struct ArchiveService {
    tx: Sender<ArchiveReq>,
}

impl ArchiveService {
    pub(crate) fn new() -> Self {
        let (tx, rx) = unbounded::<ArchiveReq>();
        thread::Builder::new()
            .name("archive-service".into())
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
            })
            .ok();
        Self { tx }
    }

    pub(crate) fn list_archive_dir(&self, archive: &Path, inner: &str) -> ListResult {
        let (tx, rx) = channel();
        if self
            .tx
            .send(ArchiveReq::List {
                archive: archive.to_path_buf(),
                inner: inner.to_string(),
                reply: tx,
            })
            .is_ok()
            && let Ok(r) = rx.recv_timeout(Duration::from_secs(20))
        {
            return r;
        }
        (
            Vec::new(),
            HashSet::new(),
            Some("读取压缩包超时".to_string()),
        )
    }

    pub(crate) fn read_entry_bytes_of_path(&self, path: &Path) -> Option<Vec<u8>> {
        let (tx, rx) = channel();
        if self
            .tx
            .send(ArchiveReq::ReadPath {
                path: path.to_path_buf(),
                reply: tx,
            })
            .is_ok()
        {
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
const MAX_7Z_ENTRY_CACHE: usize = 64 * 1024 * 1024;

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
        let list: Option<ZipEntries> = if archive.to_string_lossy().contains("!/") {
            let Some(bytes) = self.read_archive_bytes(archive) else {
                return (
                    Vec::new(),
                    HashSet::new(),
                    Some("无法读取嵌套压缩包".to_string()),
                );
            };
            let lossy = archive.to_string_lossy();
            let format_path = Path::new(lossy.rsplit("!/").next().unwrap_or(""));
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
                Some("无法打开压缩包（可能已损坏或格式不受支持）".to_string()),
            );
        };
        if encrypted {
            return (
                Vec::new(),
                HashSet::new(),
                Some("压缩包已加密，暂不支持浏览".to_string()),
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
        if archive.to_string_lossy().contains("!/") {
            let bytes = self.read_archive_bytes(archive)?;
            let lossy = archive.to_string_lossy();
            let format_path = Path::new(lossy.rsplit("!/").next().unwrap_or(""));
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
                fs::read(io_path(&outer)).ok()
            } else {
                let meta = fs::metadata(io_path(&outer)).ok()?;
                if meta.len() > MAX_NESTED_BYTES {
                    return None;
                }
                self.read_entry_bytes(&outer, &inner)
            }
        } else {
            fs::read(io_path(archive)).ok()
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

fn collect_zip_entries(
    mut entries: impl Iterator<Item = (String, bool, u64, bool)>,
    prefix: &str,
) -> ZipEntries {
    let mut map: HashMap<String, (bool, u64)> = HashMap::new();
    let mut encrypted = false;
    for (raw_name, is_dir, size, is_encrypted) in entries.by_ref() {
        encrypted |= is_encrypted;
        let name = raw_name.replace('\\', "/");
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
        raw.push((e.name().to_string(), e.is_dir(), e.size(), e.encrypted()));
    }
    Some(collect_zip_entries(raw.into_iter(), prefix))
}

pub(crate) fn list_zip_entries<R: Read + Seek>(mut source: R, prefix: &str) -> Option<ZipEntries> {
    let mut z = zip::ZipArchive::new(&mut source).ok()?;
    let mut raw = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let e = z.by_index(i).ok()?;
        raw.push((e.name().to_string(), e.is_dir(), e.size(), e.encrypted()));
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

fn read_zip_entry(z: &mut zip::ZipArchive<File>, entry: &str) -> Option<Vec<u8>> {
    let direct = z.by_name(entry).ok().map(|_| ());
    if direct.is_some() {
        let mut f = z.by_name(entry).ok()?;
        let mut out = Vec::new();
        f.read_to_end(&mut out).ok()?;
        return Some(out);
    }
    let alt = entry.replace('/', "\\");
    let mut f = z.by_name(&alt).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).ok()?;
    Some(out)
}

fn read_zip_entry_from_bytes(bytes: Vec<u8>, entry: &str) -> Option<Vec<u8>> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let alt = entry.replace('/', "\\");
    for name in [entry.to_string(), alt] {
        if let Ok(mut f) = z.by_name(&name) {
            let mut out = Vec::new();
            f.read_to_end(&mut out).ok()?;
            return Some(out);
        }
    }
    None
}

fn read_7z_entry(reader: &mut sevenz_rust::SevenZReader<File>, entry: &str) -> Option<Vec<u8>> {
    let mut out: Option<Vec<u8>> = None;
    reader
        .for_each_entries(|e, rd| {
            if e.name == entry && !e.is_directory {
                let mut v = Vec::new();
                let _ = rd.read_to_end(&mut v);
                out = Some(v);
                Ok(false)
            } else {
                Ok(true)
            }
        })
        .ok()?;
    out
}

fn read_7z_file(bytes: &[u8], entry: &str) -> Option<Vec<u8>> {
    use sevenz_rust::{Password, SevenZReader};
    let mut r =
        SevenZReader::new(Cursor::new(bytes), bytes.len() as u64, Password::empty()).ok()?;
    let mut out: Option<Vec<u8>> = None;
    r.for_each_entries(|e, rd| {
        if e.name == entry && !e.is_directory {
            let mut v = Vec::new();
            let _ = rd.read_to_end(&mut v);
            out = Some(v);
            Ok(false)
        } else {
            Ok(true)
        }
    })
    .ok()?;
    out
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
        let nested_root = PathBuf::from(format!("{}!/sub/inner.zip!/", outer_path.display()));
        let svc = ArchiveService::new();
        let (files, dirs, _err) = svc.list_archive_dir(
            &PathBuf::from(format!("{}!/sub/inner.zip", outer_path.display())),
            "",
        );
        assert!(dirs.iter().any(|p| p.to_string_lossy().ends_with("pics")));
        assert!(files.is_empty());
        let (files, _, _err) = svc.list_archive_dir(
            &PathBuf::from(format!("{}!/sub/inner.zip", outer_path.display())),
            "pics",
        );
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("img.png"))
        );
        let entry = archive_entry_path(
            &PathBuf::from(format!("{}!/sub/inner.zip", outer_path.display())),
            "pics",
            "img.png",
        );
        assert!(entry.starts_with(&nested_root));
        assert_eq!(svc.read_entry_bytes_of_path(&entry).unwrap(), b"nested");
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
