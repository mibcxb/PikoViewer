//! Reading and listing zip/7z archives through virtual paths.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use crate::media::is_media_ext;
use crate::paths::{ArcFormat, arc_format, archive_entry_path, is_archive_ext, split_archive};

pub(crate) fn read_archive_bytes(archive: &Path) -> Option<Vec<u8>> {
    if let Some((outer, inner)) = split_archive(archive) {
        if inner.is_empty() {
            fs::read(&outer).ok()
        } else {
            read_entry_bytes(&outer, &inner)
        }
    } else {
        fs::read(archive).ok()
    }
}

pub(crate) fn read_entry_bytes(archive: &Path, entry: &str) -> Option<Vec<u8>> {
    match arc_format(archive)? {
        ArcFormat::Zip => {
            let bytes = read_archive_bytes(archive)?;
            let mut z = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
            let variants = [entry.to_string(), entry.replace('/', "\\")];
            for v in variants.iter() {
                if let Ok(mut f) = z.by_name(v) {
                    let mut out = Vec::new();
                    f.read_to_end(&mut out).ok()?;
                    return Some(out);
                }
            }
            None
        }
        ArcFormat::SevenZ => {
            let bytes = read_archive_bytes(archive)?;
            read_7z_file(&bytes, entry)
        }
    }
}

pub(crate) fn read_7z_file(bytes: &[u8], entry: &str) -> Option<Vec<u8>> {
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

pub(crate) fn list_zip_entries<R: std::io::Read + std::io::Seek>(
    source: R,
    prefix: &str,
) -> Option<Vec<(String, bool, u64)>> {
    let mut z = zip::ZipArchive::new(source).ok()?;
    let mut map: HashMap<String, (bool, u64)> = HashMap::new();
    for i in 0..z.len() {
        let e = z.by_index(i).ok()?;
        let name = e.name().replace('\\', "/");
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
        let comp_is_dir = rest.contains('/') || rest.ends_with('/') || e.is_dir();
        map.entry(comp).or_insert((comp_is_dir, e.size()));
    }
    Some(map.into_iter().map(|(n, (d, s))| (n, d, s)).collect())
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

pub(crate) fn list_archive_dir(archive: &Path, inner: &str) -> (Vec<PathBuf>, HashSet<PathBuf>) {
    let prefix = if inner.is_empty() {
        String::new()
    } else {
        format!("{}/", inner.trim_end_matches('/'))
    };
    let list: Option<Vec<(String, bool, u64)>> = match arc_format(archive) {
        Some(ArcFormat::Zip) => {
            read_archive_bytes(archive).and_then(|b| list_zip_entries(Cursor::new(b), &prefix))
        }
        Some(ArcFormat::SevenZ) => read_archive_bytes(archive).and_then(|b| {
            use sevenz_rust::{Password, SevenZReader};
            let r = SevenZReader::new(Cursor::new(&b), b.len() as u64, Password::empty()).ok()?;
            Some(list_7z_entries(&r.archive().files, &prefix))
        }),
        None => None,
    };
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    if let Some(list) = list {
        for (name, is_dir, _size) in list {
            let p = archive_entry_path(archive, inner, &name);
            if is_dir {
                dirs.insert(p);
            } else if is_media_ext(&p) || is_archive_ext(&p) {
                files.push(p);
            }
        }
    }
    (files, dirs)
}

pub(crate) fn read_entry_bytes_of_path(path: &Path) -> Option<Vec<u8>> {
    let (archive, inner) = split_archive(path)?;
    if inner.is_empty() {
        None
    } else {
        read_entry_bytes(&archive, &inner)
    }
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

        let (files, dirs) = list_archive_dir(&zip_path, "");
        assert!(dirs.iter().any(|p| p.to_string_lossy().contains("sub")));
        assert!(
            files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("root.jpg"))
        );
        assert_eq!(
            read_entry_bytes(&zip_path, "sub/img.png").unwrap(),
            b"hello"
        );

        let (inner_files, inner_dirs) = list_archive_dir(&zip_path, "sub");
        assert!(inner_dirs.is_empty());
        assert!(
            inner_files
                .iter()
                .any(|p| p.to_string_lossy().ends_with("img.png"))
        );
    }
}
