//! SQLite-backed thumbnail cache and decode worker pool.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender};
use egui::ColorImage;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

use crate::decode::{THUMB_SIZE, decode_preview, decode_thumb};
use crate::model::{Work, WorkResult};

pub(crate) const MAX_THUMB_CACHE: usize = 300;

pub(crate) fn db_path() -> PathBuf {
    if let Some(p) = std::env::var_os("APPDATA") {
        let mut d = PathBuf::from(p);
        d.push("rImageViewer");
        d.push("thumb_cache.db");
        d
    } else {
        let mut d = crate::fs_scan::home_dir();
        d.push(".rImageViewer");
        d.push("thumb_cache.db");
        d
    }
}

pub(crate) fn path_hash(p: &Path) -> String {
    let canon = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let s = canon.to_string_lossy();
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{:02x}", b);
    }
    hex
}

pub(crate) struct ThumbDb {
    conn: Mutex<Connection>,
}

impl ThumbDb {
    pub(crate) fn open(path: &Path) -> Option<ThumbDb> {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let conn = Connection::open(path).ok()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS thumb_cache (
                hash TEXT PRIMARY KEY,
                path TEXT NOT NULL UNIQUE,
                data BLOB NOT NULL,
                mtime INTEGER NOT NULL,
                size INTEGER NOT NULL,
                tsize INTEGER NOT NULL DEFAULT 0
            );",
        )
        .ok()?;
        let _ = conn
            .execute_batch("ALTER TABLE thumb_cache ADD COLUMN tsize INTEGER NOT NULL DEFAULT 0");
        Some(ThumbDb {
            conn: Mutex::new(conn),
        })
    }

    pub(crate) fn lookup(&self, hash: &str) -> Option<(Vec<u8>, i64, i64, i64)> {
        let conn = self.conn.lock().ok()?;
        conn.query_row(
            "SELECT data, mtime, size, tsize FROM thumb_cache WHERE hash = ?1",
            params![hash],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .ok()
    }

    pub(crate) fn upsert(
        &self,
        hash: &str,
        path: &str,
        data: &[u8],
        mtime: i64,
        size: i64,
        tsize: i64,
    ) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute(
                "INSERT INTO thumb_cache (hash, path, data, mtime, size, tsize)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(hash) DO UPDATE SET data = ?3, mtime = ?4, size = ?5, tsize = ?6",
                params![hash, path, data, mtime, size, tsize],
            );
        }
    }
}

pub(crate) fn thumb_to_png(ci: &ColorImage) -> Option<Vec<u8>> {
    let (w, h) = (ci.width(), ci.height());
    let raw: Vec<u8> = ci
        .pixels()
        .iter()
        .flat_map(|c| c.to_srgba_unmultiplied())
        .collect();
    let img = image::RgbaImage::from_raw(w as u32, h as u32, raw)?;
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

pub(crate) fn cache_or_decode_thumb(path: &Path, db: &ThumbDb) -> Option<ColorImage> {
    if crate::paths::is_archive_entry(path) {
        return decode_thumb(path);
    }
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_nanos() as i64;
    let size = meta.len() as i64;
    let hash = path_hash(path);

    if let Some((data, cm, cs, cts)) = db.lookup(&hash)
        && cm == mtime
        && cs == size
        && cts == THUMB_SIZE as i64
        && let Ok(img) = image::load_from_memory(&data)
    {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if w > 0 && h > 0 {
            return Some(ColorImage::from_rgba_unmultiplied(
                [w as usize, h as usize],
                rgba.as_raw(),
            ));
        }
    }

    let ci = decode_thumb(path)?;
    if let Some(png) = thumb_to_png(&ci) {
        db.upsert(
            &hash,
            &path.to_string_lossy(),
            &png,
            mtime,
            size,
            THUMB_SIZE as i64,
        );
    }
    Some(ci)
}

pub(crate) fn spawn_workers(
    req: XReceiver<Work>,
    res: XSender<WorkResult>,
    n: usize,
    db: Option<Arc<ThumbDb>>,
) {
    for _ in 0..n {
        let req = req.clone();
        let res = res.clone();
        let db = db.clone();
        std::thread::Builder::new()
            .name("img-worker".into())
            .spawn(move || {
                while let Ok(work) = req.recv() {
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match work {
                        Work::Thumb(path) => {
                            let img = match &db {
                                Some(d) => cache_or_decode_thumb(&path, d),
                                None => decode_thumb(&path),
                            };
                            WorkResult::Thumb { path, img }
                        }
                        Work::Full(path) => {
                            let r = crate::decode::decode_full(&path);
                            let (img, w, h) = match r {
                                Some((i, w, h)) => (Some(i), w, h),
                                None => (None, 0, 0),
                            };
                            WorkResult::Full { path, img, w, h }
                        }
                        Work::Gif(path) => {
                            let frames = crate::media::gif::decode_gif(&path);
                            WorkResult::Gif { path, frames }
                        }
                    }));
                    match r {
                        Ok(result) => {
                            let _ = res.send(result);
                        }
                        Err(p) => {
                            let msg = p
                                .downcast_ref::<&str>()
                                .map(|s| s.to_string())
                                .or_else(|| p.downcast_ref::<String>().cloned())
                                .unwrap_or_else(|| "unknown panic".to_string());
                            crate::dbg_log(&format!("DBG worker panic: {}", msg));
                        }
                    }
                }
            })
            .ok();
    }
}

pub(crate) fn spawn_preview_worker(req: XReceiver<PathBuf>, res: XSender<WorkResult>) {
    std::thread::Builder::new()
        .name("prev-worker".into())
        .spawn(move || {
            while let Ok(path) = req.recv() {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    (path.clone(), decode_preview(&path))
                }));
                match r {
                    Ok((path, img)) => {
                        let _ = res.send(WorkResult::Preview { path, img });
                    }
                    Err(p) => {
                        let msg = p
                            .downcast_ref::<&str>()
                            .map(|s| s.to_string())
                            .or_else(|| p.downcast_ref::<String>().cloned())
                            .unwrap_or_else(|| "unknown panic".to_string());
                        crate::dbg_log(&format!("DBG preview panic: {}", msg));
                    }
                }
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_db_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let db = ThumbDb::open(&dir.path().join("t.db")).unwrap();
        db.upsert("h", "C:\\a.jpg", b"png", 1, 2, 224);
        let (data, mtime, size, tsize) = db.lookup("h").unwrap();
        assert_eq!(data, b"png");
        assert_eq!((mtime, size, tsize), (1, 2, 224));
    }

    #[test]
    fn thumb_png_preserves_alpha() {
        let ci = ColorImage::new(
            [1, 1],
            vec![egui::Color32::from_rgba_unmultiplied(255, 0, 0, 128)],
        );
        let png = thumb_to_png(&ci).unwrap();
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(img.get_pixel(0, 0).0, [255, 0, 0, 128]);
    }
}
