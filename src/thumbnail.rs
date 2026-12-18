//! SQLite-backed thumbnail cache and decode worker pool.

use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender};
use egui::ColorImage;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

use crate::archive::ArchiveService;
use crate::decode::{decode_preview, decode_thumb};
use crate::model::{DecodeError, Work, WorkResult};

pub(crate) const MAX_THUMB_CACHE: usize = 300;
pub(crate) const MAX_DB_ROWS: i64 = 20_000;
pub(crate) const MAX_DB_BYTES: i64 = 512 * 1024 * 1024;

pub(crate) fn db_path() -> PathBuf {
    crate::paths::app_data_dir(crate::paths::AppDirKind::Cache).join("thumb_cache.db")
}

pub(crate) fn path_key(p: &Path) -> String {
    crate::paths::key_text(&crate::paths::normalize_path(p))
}

fn hash_text(s: &str) -> String {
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

/// Cache key includes the target pixel bucket so 1x/1.5x/2x thumbnails coexist.
pub(crate) fn path_hash_for(p: &Path, tsize: u32) -> String {
    let canon = crate::paths::normalize_path(p);
    hash_text(&format!("{}#{}", crate::paths::key_text(&canon), tsize))
}

pub(crate) struct ThumbDb {
    conn: Mutex<Connection>,
    writes: AtomicU64,
}

const EVICT_EVERY_WRITES: u64 = 64;

impl ThumbDb {
    pub(crate) fn open(path: &Path) -> Option<ThumbDb> {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let conn = Connection::open(path).ok()?;
        let _ = conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;");
        let schema = "CREATE TABLE IF NOT EXISTS thumb_cache (
                hash TEXT PRIMARY KEY,
                path TEXT NOT NULL,
                data BLOB NOT NULL,
                mtime INTEGER NOT NULL,
                size INTEGER NOT NULL,
                tsize INTEGER NOT NULL DEFAULT 0,
                last_used INTEGER NOT NULL DEFAULT 0
            );";
        conn.execute_batch(schema).ok()?;
        // Older databases had a UNIQUE(path) constraint which prevented storing
        // multiple DPI buckets per file; rebuild that table when detected.
        let old_unique: bool = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='thumb_cache'",
                [],
                |r| r.get::<_, Option<String>>(0),
            )
            .ok()
            .flatten()
            .map(|sql| {
                let compact: String = sql
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .to_lowercase();
                compact.contains("pathtextnotnullunique")
            })
            .unwrap_or(false);
        if old_unique {
            let _ = conn.execute_batch(
                "DROP TABLE thumb_cache;
                 CREATE TABLE thumb_cache (
                    hash TEXT PRIMARY KEY,
                    path TEXT NOT NULL,
                    data BLOB NOT NULL,
                    mtime INTEGER NOT NULL,
                    size INTEGER NOT NULL,
                    tsize INTEGER NOT NULL DEFAULT 0,
                    last_used INTEGER NOT NULL DEFAULT 0
                 );",
            );
        }
        let _ = conn
            .execute_batch("ALTER TABLE thumb_cache ADD COLUMN tsize INTEGER NOT NULL DEFAULT 0");
        let _ = conn.execute_batch(
            "ALTER TABLE thumb_cache ADD COLUMN last_used INTEGER NOT NULL DEFAULT 0",
        );
        let _ = conn
            .execute_batch("CREATE INDEX IF NOT EXISTS idx_thumb_cache_path ON thumb_cache(path);");
        let db = ThumbDb {
            conn: Mutex::new(conn),
            writes: AtomicU64::new(0),
        };
        db.evict(MAX_DB_ROWS, MAX_DB_BYTES);
        Some(db)
    }

    pub(crate) fn lookup(&self, hash: &str) -> Option<(Vec<u8>, i64, i64, i64)> {
        let conn = self.conn.lock().ok()?;
        let _ = conn.execute(
            "UPDATE thumb_cache SET last_used = ?2 WHERE hash = ?1",
            params![hash, now_secs()],
        );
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
                "INSERT INTO thumb_cache (hash, path, data, mtime, size, tsize, last_used)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(hash) DO UPDATE SET data = ?3, mtime = ?4, size = ?5, tsize = ?6, last_used = ?7",
                params![hash, path, data, mtime, size, tsize, now_secs()],
            );
            let writes = self
                .writes
                .fetch_add(1, AtomicOrdering::Relaxed)
                .saturating_add(1);
            if writes.is_multiple_of(EVICT_EVERY_WRITES) {
                evict_locked(&conn, MAX_DB_ROWS, MAX_DB_BYTES);
            }
        }
    }

    pub(crate) fn delete_path(&self, path: &str) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute("DELETE FROM thumb_cache WHERE path = ?1", params![path]);
        }
    }

    pub(crate) fn clear(&self) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute("DELETE FROM thumb_cache", []);
        }
    }

    /// Remove rows whose backing file no longer exists and return the number removed.
    pub(crate) fn prune_orphans(&self) -> usize {
        let rows: Vec<(String, String)> = match self.conn.lock() {
            Ok(conn) => conn
                .prepare("SELECT hash, path FROM thumb_cache")
                .and_then(|mut st| {
                    st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                        .and_then(|it| it.collect::<Result<Vec<_>, _>>())
                })
                .unwrap_or_default(),
            Err(_) => return 0,
        };
        let missing: Vec<String> = rows
            .into_iter()
            .filter(|(_, path)| {
                // Remote thumbnails cannot be checked without an active SMB
                // session; keep them and let the size quota evict old entries.
                let p = Path::new(path);
                !crate::remote::is_remote_path(p) && !matches!(p.try_exists(), Ok(true))
            })
            .map(|(hash, _)| hash)
            .collect();
        if missing.is_empty() {
            return 0;
        }
        let Ok(mut conn) = self.conn.lock() else {
            return 0;
        };
        let Ok(tx) = conn.transaction() else {
            return 0;
        };
        let mut removed = 0;
        for hash in &missing {
            if let Ok(n) = tx.execute("DELETE FROM thumb_cache WHERE hash = ?1", params![hash]) {
                removed += n;
            }
        }
        let _ = tx.commit();
        removed
    }

    pub(crate) fn evict(&self, max_rows: i64, max_bytes: i64) {
        if let Ok(conn) = self.conn.lock() {
            evict_locked(&conn, max_rows, max_bytes);
        }
    }

    #[cfg(test)]
    fn row_count(&self) -> i64 {
        self.conn
            .lock()
            .ok()
            .and_then(|c| {
                c.query_row("SELECT COUNT(*) FROM thumb_cache", [], |r| r.get(0))
                    .ok()
            })
            .unwrap_or(0)
    }
}

fn evict_locked(conn: &Connection, max_rows: i64, max_bytes: i64) {
    let Ok(mut stmt) = conn
        .prepare("SELECT hash, LENGTH(data) FROM thumb_cache ORDER BY last_used ASC, rowid ASC")
    else {
        return;
    };
    let rows: Vec<(String, i64)> = match stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .and_then(|it| it.collect::<Result<Vec<_>, _>>())
    {
        Ok(v) => v,
        Err(_) => return,
    };
    drop(stmt);
    let mut count = rows.len() as i64;
    let mut bytes: i64 = rows.iter().map(|(_, len)| *len).sum();
    let mut doomed: Vec<String> = Vec::new();
    for (hash, len) in rows {
        if count <= max_rows && bytes <= max_bytes {
            break;
        }
        doomed.push(hash);
        count -= 1;
        bytes -= len;
    }
    if doomed.is_empty() {
        return;
    }
    let _ = conn.execute_batch("BEGIN IMMEDIATE");
    for hash in &doomed {
        let _ = conn.execute("DELETE FROM thumb_cache WHERE hash = ?1", params![hash]);
    }
    let _ = conn.execute_batch("COMMIT");
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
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

pub(crate) fn should_skip_failed(
    failed: &HashMap<PathBuf, (Instant, u64, u64)>,
    path: &Path,
    stamp: (u64, u64),
    now: Instant,
) -> bool {
    failed
        .get(path)
        .map(|(when, mtime, size)| {
            now.duration_since(*when) < Duration::from_secs(30) && (*mtime, *size) == stamp
        })
        .unwrap_or(false)
}

pub(crate) fn cache_or_decode_thumb(
    path: &Path,
    db: &ThumbDb,
    archive: &ArchiveService,
    target: u32,
) -> Option<ColorImage> {
    if crate::paths::is_archive_entry(path) {
        return decode_thumb(path, archive, target);
    }
    let meta = crate::paths::file_stat(path)?;
    let mtime = meta
        .modified
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0);
    let size = meta.len as i64;
    let hash = path_hash_for(path, target);

    if let Some((data, cm, cs, cts)) = db.lookup(&hash)
        && cm == mtime
        && cs == size
        && cts == target as i64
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

    let ci = decode_thumb(path, archive, target)?;
    if let Some(png) = thumb_to_png(&ci) {
        db.upsert(&hash, &path_key(path), &png, mtime, size, target as i64);
    }
    Some(ci)
}

pub(crate) fn spawn_workers(
    req: XReceiver<Work>,
    res: XSender<WorkResult>,
    n: usize,
    db: Option<Arc<ThumbDb>>,
    archive: ArchiveService,
) {
    for _ in 0..n {
        let req = req.clone();
        let res = res.clone();
        let db = db.clone();
        let archive = archive.clone();
        std::thread::Builder::new()
            .name("img-worker".into())
            .spawn(move || {
                while let Ok(work) = req.recv() {
                    let failure = match &work {
                        Work::Thumb {
                            path,
                            request_id,
                            generation,
                            ..
                        } => WorkResult::Thumb {
                            path: path.clone(),
                            request_id: *request_id,
                            generation: *generation,
                            img: Err(DecodeError::Decode),
                        },
                        Work::Gif { path, request_id } => WorkResult::Gif {
                            path: path.clone(),
                            request_id: *request_id,
                            frames: Err(DecodeError::Decode),
                        },
                    };
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match work {
                        Work::Thumb {
                            path,
                            request_id,
                            generation,
                            size,
                        } => {
                            let img = match &db {
                                Some(d) => cache_or_decode_thumb(&path, d, &archive, size),
                                None => decode_thumb(&path, &archive, size),
                            }
                            .ok_or(DecodeError::Decode);
                            WorkResult::Thumb {
                                path,
                                request_id,
                                generation,
                                img,
                            }
                        }
                        Work::Gif { path, request_id } => {
                            let frames = crate::media::gif::decode_gif(&path, &archive)
                                .ok_or(DecodeError::Decode);
                            WorkResult::Gif {
                                path,
                                request_id,
                                frames,
                            }
                        }
                    }));
                    match r {
                        Ok(result) => {
                            let _ = res.send(result);
                        }
                        Err(p) => {
                            let msg = crate::panic_message(p.as_ref());
                            crate::dbg_log(&format!("DBG worker panic: {}", msg));
                            let _ = res.send(failure);
                        }
                    }
                }
            })
            .ok();
    }
}

pub(crate) fn spawn_preview_worker(
    req: XReceiver<(PathBuf, u64)>,
    res: XSender<WorkResult>,
    archive: ArchiveService,
) {
    std::thread::Builder::new()
        .name("prev-worker".into())
        .spawn(move || {
            while let Ok((path, request_id)) = req.recv() {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    decode_preview(&path, &archive)
                }));
                match r {
                    Ok(img) => {
                        let _ = res.send(WorkResult::Preview {
                            path,
                            request_id,
                            img: img.ok_or(DecodeError::Decode),
                        });
                    }
                    Err(p) => {
                        let msg = crate::panic_message(p.as_ref());
                        crate::dbg_log(&format!("DBG preview panic: {}", msg));
                        let _ = res.send(WorkResult::Preview {
                            path,
                            request_id,
                            img: Err(DecodeError::Decode),
                        });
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

    #[test]
    fn thumb_db_evicts_above_limit() {
        let dir = tempfile::tempdir().unwrap();
        let db = ThumbDb::open(&dir.path().join("t.db")).unwrap();
        db.upsert("h1", "C:\\a.jpg", b"1", 1, 1, 224);
        db.upsert("h2", "C:\\b.jpg", b"2", 1, 1, 224);
        db.upsert("h3", "C:\\c.jpg", b"3", 1, 1, 224);
        db.evict(2, MAX_DB_BYTES);
        assert_eq!(db.row_count(), 2);
        assert!(db.lookup("h1").is_none());
        assert!(db.lookup("h3").is_some());
    }

    #[test]
    fn thumb_db_evicts_by_byte_quota() {
        let dir = tempfile::tempdir().unwrap();
        let db = ThumbDb::open(&dir.path().join("t.db")).unwrap();
        db.upsert("h1", "C:\\a.jpg", b"12345", 1, 1, 224);
        db.upsert("h2", "C:\\b.jpg", b"12345", 1, 1, 224);
        db.evict(100, 6);
        assert_eq!(db.row_count(), 1);
        assert!(db.lookup("h1").is_none());
        assert!(db.lookup("h2").is_some());
    }

    #[test]
    fn thumb_db_delete_and_prune_orphans() {
        let dir = tempfile::tempdir().unwrap();
        let db = ThumbDb::open(&dir.path().join("t.db")).unwrap();
        let alive = dir.path().join("alive.jpg");
        fs::write(&alive, b"x").unwrap();
        let gone1 = dir.path().join("gone1.jpg");
        let gone2 = dir.path().join("gone2.jpg");
        let alive_key = path_key(&alive);
        db.upsert("h1", &alive_key, b"1", 1, 1, 224);
        db.upsert("h2", &path_key(&gone1), b"2", 1, 1, 224);
        db.upsert("h3", &path_key(&gone2), b"3", 1, 1, 224);
        assert_eq!(db.prune_orphans(), 2);
        assert!(db.lookup("h1").is_some());
        assert!(db.lookup("h2").is_none());
        db.delete_path(&alive_key);
        assert!(db.lookup("h1").is_none());
        assert_eq!(db.row_count(), 0);
    }

    #[test]
    fn thumb_db_supports_multiple_dpi_buckets_per_path() {
        let dir = tempfile::tempdir().unwrap();
        let db = ThumbDb::open(&dir.path().join("t.db")).unwrap();
        let alive = dir.path().join("alive.jpg");
        fs::write(&alive, b"x").unwrap();
        let key = path_key(&alive);
        let h224 = path_hash_for(&alive, 224);
        let h448 = path_hash_for(&alive, 448);
        assert_ne!(h224, h448);
        db.upsert(&h224, &key, b"small", 1, 1, 224);
        db.upsert(&h448, &key, b"large", 1, 1, 448);
        assert_eq!(db.row_count(), 2);
        assert_eq!(db.lookup(&h224).unwrap().3, 224);
        assert_eq!(db.lookup(&h448).unwrap().3, 448);
        db.delete_path(&key);
        assert_eq!(db.row_count(), 0);
    }

    #[test]
    fn failed_thumb_backs_off_until_file_changes() {
        let now = Instant::now();
        let path = PathBuf::from("C:\\x\\bad.jpg");
        let mut failed = HashMap::new();
        failed.insert(path.clone(), (now, 10, 100));
        assert!(should_skip_failed(
            &failed,
            &path,
            (10, 100),
            now + Duration::from_secs(5)
        ));
        assert!(!should_skip_failed(
            &failed,
            &path,
            (11, 100),
            now + Duration::from_secs(5)
        ));
        assert!(!should_skip_failed(
            &failed,
            &path,
            (10, 100),
            now + Duration::from_secs(31)
        ));
    }
}
