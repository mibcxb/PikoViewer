#![allow(deprecated)]

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{BufReader, Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};
use eframe::egui;
use egui::{
    Align2, Color32, ColorImage, FontFamily, FontId, Key, Sense, TextEdit, TextureHandle,
    TextureOptions, Vec2,
};
use egui_extras::RetainedImage;
use image::imageops::FilterType;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

const THUMB_SIZE: u32 = 224;
const MAX_THUMB_CACHE: usize = 300;

static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);

fn log_time() -> String {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "?".to_string())
}

fn dbg_log(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::temp_dir().join("rImageViewer_debug.log"))
    {
        let _ = writeln!(f, "[{}] {}", log_time(), msg);
    }
}

fn dbg_fmt(args: std::fmt::Arguments) {
    if DEBUG_ENABLED.load(Ordering::Relaxed) {
        dbg_log(&format!("{}", args));
    }
}

macro_rules! dbg_info {
    ($($arg:tt)*) => {
        crate::dbg_fmt(format_args!($($arg)*))
    };
}

#[derive(Clone, Copy, PartialEq)]
enum SortType {
    FileName,
    FileLength,
    CreateTime,
    LastModified,
}

impl SortType {
    fn label(self) -> &'static str {
        match self {
            SortType::FileName => "Name",
            SortType::FileLength => "Size",
            SortType::CreateTime => "Created",
            SortType::LastModified => "Modified",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GridSize {
    Small,
    Middle,
    Large,
}

impl GridSize {
    fn width(self) -> f32 {
        match self {
            GridSize::Small => 96.0,
            GridSize::Middle => 120.0,
            GridSize::Large => 144.0,
        }
    }

    fn step(self, delta: i32) -> GridSize {
        match (self, delta) {
            (GridSize::Small, _) if delta < 0 => GridSize::Small,
            (GridSize::Large, _) if delta > 0 => GridSize::Large,
            (GridSize::Small, _) => GridSize::Middle,
            (GridSize::Middle, d) if d < 0 => GridSize::Small,
            (GridSize::Middle, _) => GridSize::Large,
            (GridSize::Large, _) => GridSize::Middle,
        }
    }
}

enum Work {
    Thumb(PathBuf),
    Full(PathBuf),
    Gif(PathBuf),
}

enum WorkResult {
    Thumb {
        path: PathBuf,
        img: Option<ColorImage>,
    },
    Full {
        path: PathBuf,
        img: Option<ColorImage>,
        w: usize,
        h: usize,
    },
    Preview {
        path: PathBuf,
        img: Option<ColorImage>,
    },
    Gif {
        path: PathBuf,
        frames: Option<Vec<(Duration, ColorImage)>>,
    },
}

struct GifAnim {
    frames: Vec<(Duration, ColorImage)>,
    idx: usize,
    since_start: Duration,
    last_tick: Instant,
    tex: Option<TextureHandle>,
}

fn is_image_ext(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tiff" | "tif"
    )
}

fn is_video_ext(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "mp4"
            | "mkv"
            | "avi"
            | "mov"
            | "webm"
            | "flv"
            | "wmv"
            | "m4v"
            | "ts"
            | "mpg"
            | "mpeg"
            | "3gp"
            | "ogv"
    )
}

fn is_media_ext(path: &Path) -> bool {
    is_image_ext(path) || is_video_ext(path)
}

fn ffmpeg_bin(name: &str) -> PathBuf {
    let exe = if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::var("FFMPEG_DIR") {
        candidates.push(PathBuf::from(&dir).join("bin").join(&exe));
    }
    candidates
        .push(PathBuf::from(r"C:\ffmpeg\ffmpeg-master-latest-win64-gpl-shared\bin").join(&exe));
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from(exe)
}

fn ffmpeg_exe() -> PathBuf {
    ffmpeg_bin("ffmpeg")
}

fn ffprobe_exe() -> PathBuf {
    ffmpeg_bin("ffprobe")
}

fn format_ts(ms: f64) -> String {
    let s = (ms / 1000.0).max(0.0);
    let secs = s as u64;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let sec = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

#[derive(Clone, Copy)]
enum ArcFormat {
    Zip,
    SevenZ,
}

fn is_archive_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "zip" | "7z"
    )
}

fn is_archive_entry(p: &Path) -> bool {
    p.to_string_lossy().contains("!/")
}

fn split_archive(p: &Path) -> Option<(PathBuf, String)> {
    let s = p.to_string_lossy().to_string();
    let idx = s.find("!/")?;
    let (a, b) = s.split_at(idx);
    let inner = b[1..].trim_start_matches('/').to_string();
    Some((PathBuf::from(a), inner))
}

fn archive_root_dir(archive: &Path) -> PathBuf {
    PathBuf::from(format!("{}!/", archive.display()))
}

fn archive_entry_path(archive: &Path, inner: &str, name: &str) -> PathBuf {
    if inner.is_empty() {
        PathBuf::from(format!("{}!/{}", archive.display(), name))
    } else {
        PathBuf::from(format!(
            "{}!/{}/{}",
            archive.display(),
            inner.trim_end_matches('/'),
            name
        ))
    }
}

fn arc_format(path: &Path) -> Option<ArcFormat> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "zip" => Some(ArcFormat::Zip),
        "7z" => Some(ArcFormat::SevenZ),
        _ => None,
    }
}

fn read_archive_bytes(archive: &Path) -> Option<Vec<u8>> {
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

fn read_entry_bytes(archive: &Path, entry: &str) -> Option<Vec<u8>> {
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

fn list_zip_entries<R: std::io::Read + std::io::Seek>(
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

fn list_7z_entries(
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

fn list_archive_dir(archive: &Path, inner: &str) -> (Vec<PathBuf>, HashSet<PathBuf>) {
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

fn read_entry_bytes_of_path(path: &Path) -> Option<Vec<u8>> {
    let (archive, inner) = split_archive(path)?;
    if inner.is_empty() {
        None
    } else {
        read_entry_bytes(&archive, &inner)
    }
}

fn load_image_from_path(path: &Path) -> Option<image::DynamicImage> {
    if is_archive_entry(path) {
        let bytes = read_entry_bytes_of_path(path)?;
        image::load_from_memory(&bytes).ok()
    } else {
        image::open(path).ok()
    }
}

fn thumb_from_image(img: image::DynamicImage) -> Option<ColorImage> {
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    let (tw, th) = thumb_target(w, h);
    let small = img.thumbnail(tw, th).to_rgba8();
    let (ow, oh) = small.dimensions();
    if ow == 0 || oh == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [ow as usize, oh as usize],
        &small,
    ))
}

#[cfg(windows)]
fn has_hidden_or_system_attr(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    fs::metadata(p)
        .map(|m| m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn has_hidden_or_system_attr(_p: &Path) -> bool {
    false
}

fn hidden_or_system(p: &Path) -> bool {
    if has_hidden_or_system_attr(p) {
        return true;
    }
    let name = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    if name.starts_with('.') {
        return true;
    }
    let upper = name.to_uppercase();
    const DENY: [&str; 22] = [
        "$RECYCLE.BIN",
        "SYSTEM VOLUME INFORMATION",
        "$WINREAGENT",
        "RECYCLER",
        "PAGEFILE.SYS",
        "HIBERFIL.SYS",
        "SWAPFILE.SYS",
        "DUMPSTACK.LOG.TMP",
        "DESKTOP.INI",
        "THUMBS.DB",
        "RECOVERY",
        "CONFIG.MSI",
        "SPOTLIGHT-V100",
        "TRASHES",
        "FSEVENTSD",
        "APDISK",
        "LOCALIZED",
        "DOCUMENTREVISIONS-V100",
        "TEMPORARYITEMS",
        "LOST+FOUND",
        "NETWORK TRASH FOLDER",
        "MOBILE COMPUTERS",
    ];
    DENY.contains(&upper.as_str())
}

fn home_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("USERPROFILE") {
        PathBuf::from(p)
    } else if let Some(p) = std::env::var_os("HOME") {
        PathBuf::from(p)
    } else if cfg!(windows) {
        PathBuf::from("C:\\")
    } else {
        PathBuf::from("/")
    }
}

fn list_fs_dir(dir: &Path) -> (Vec<PathBuf>, HashSet<PathBuf>) {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if hidden_or_system(&p) {
                continue;
            }
            if p.is_dir() {
                dirs.insert(p);
            } else if is_media_ext(&p) || is_archive_ext(&p) {
                files.push(p);
            }
        }
    }
    (files, dirs)
}

fn thumb_target(w: u32, h: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1, 1);
    }
    let (tw, th) = if w >= h {
        (THUMB_SIZE, (THUMB_SIZE * h) / w)
    } else {
        ((THUMB_SIZE * w) / h, THUMB_SIZE)
    };
    (tw.min(w).max(1), th.min(h).max(1))
}

fn is_gif(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "gif"
    )
}

fn decode_gif(path: &Path) -> Option<Vec<(Duration, ColorImage)>> {
    use image::AnimationDecoder;
    let file = fs::File::open(path).ok()?;
    let dec = image::codecs::gif::GifDecoder::new(BufReader::new(file)).ok()?;
    let mut frames: Vec<(Duration, ColorImage)> = Vec::new();
    let mut total_bytes = 0usize;
    for fr in dec.into_frames() {
        let f = match fr {
            Ok(f) => f,
            Err(_) => break,
        };
        let mut delay: Duration = f.delay().into();
        if delay.is_zero() {
            delay = Duration::from_millis(100);
        }
        let buffer = f.into_buffer();
        let (w, h) = buffer.dimensions();
        if w == 0 || h == 0 {
            continue;
        }
        let ci = if w > 1000 || h > 1000 {
            let (tw, th) = if w >= h {
                (1000u32, (1000 * h) / w)
            } else {
                ((1000 * w) / h, 1000u32)
            };
            let sm = image::imageops::thumbnail(&buffer, tw.max(1), th.max(1));
            let (sw, sh) = sm.dimensions();
            ColorImage::from_rgba_unmultiplied([sw as usize, sh as usize], sm.as_raw())
        } else {
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], buffer.as_raw())
        };
        total_bytes += ci.size[0] * ci.size[1] * 4;
        if total_bytes > 256 * 1024 * 1024 {
            break;
        }
        frames.push((delay, ci));
        if frames.len() >= 300 {
            break;
        }
    }
    if frames.is_empty() {
        None
    } else {
        Some(frames)
    }
}

fn decode_video_thumb(path: &Path) -> Option<ColorImage> {
    let out = Command::new(ffmpeg_exe())
        .args([
            "-loglevel",
            "error",
            "-y",
            "-ss",
            "0.5",
            "-i",
            &path.to_string_lossy().to_string(),
            "-vf",
            "scale='min(224,iw)':-2",
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }
    let img = image::load_from_memory(&out.stdout).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

fn probe_video(path: &Path) -> Option<(u32, u32, f64, f64)> {
    let out = Command::new(ffprobe_exe())
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,r_frame_rate",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
            &path.to_string_lossy().to_string(),
        ])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    fn num(s: &str, key: &str) -> Option<f64> {
        let pat = format!("\"{}\"", key);
        let idx = s.find(&pat)? + pat.len();
        let rest = &s[idx..];
        let start = rest.find(':')? + 1;
        let trimmed = rest[start..].trim_start().trim_start_matches('"');
        let val: String = trimmed
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '/' || *c == '-')
            .collect();
        if val.is_empty() {
            return None;
        }
        if let Some((a, b)) = val.split_once('/') {
            let an: f64 = a.parse().ok()?;
            let bn: f64 = b.parse().ok()?;
            if bn > 0.0 {
                return Some(an / bn);
            }
        }
        val.parse().ok()
    }
    let w = num(&s, "width")? as u32;
    let h = num(&s, "height")? as u32;
    let fps = num(&s, "r_frame_rate").unwrap_or(30.0).max(1.0);
    let dur = num(&s, "duration").unwrap_or(0.0);
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h, dur, fps))
}

fn spawn_ffmpeg(path: &Path, seek_sec: f64, w: u32, h: u32) -> Option<(Child, XReceiver<Vec<u8>>)> {
    let mut cmd = Command::new(ffmpeg_exe());
    cmd.args(["-loglevel", "error", "-y"]);
    if seek_sec > 0.0 {
        cmd.args(["-ss", &format!("{}", seek_sec)]);
    }
    cmd.arg("-i")
        .arg(path)
        .args([
            "-an",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-vf",
            &format!("scale={}:{}", w, h),
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = unbounded();
    thread::Builder::new()
        .name("video-reader".into())
        .spawn(move || {
            let mut buf = [0u8; 65536];
            loop {
                match stdout.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        })
        .ok();
    Some((child, rx))
}

fn kill_child(child: &mut Option<Child>) {
    if let Some(mut c) = child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

enum VideoCmd {
    Open(PathBuf),
    Play,
    Pause,
    Seek(f64),
    Close,
}

enum VideoEvent {
    Opened {
        w: u32,
        h: u32,
        duration_ms: f64,
        fps: f64,
    },
    Frame {
        img: ColorImage,
        pos_ms: f64,
    },
    End,
    Error(String),
}

struct VideoUiState {
    path: PathBuf,
    width: u32,
    height: u32,
    duration_ms: f64,
    fps: f64,
    playing: bool,
    pos_ms: f64,
    frame: Option<ColorImage>,
    tex: Option<TextureHandle>,
    failed: Option<String>,
}

#[allow(unused_assignments)]
fn video_worker(cmd_rx: XReceiver<VideoCmd>, ev_tx: XSender<VideoEvent>) {
    let mut child: Option<Child> = None;
    let mut frames_rx: Option<XReceiver<Vec<u8>>> = None;
    let mut current_path: Option<PathBuf> = None;
    let mut bytes: Vec<u8> = Vec::new();
    let mut w: u32 = 0;
    let mut h: u32 = 0;
    let mut fps: f64 = 30.0;
    let mut duration_ms: f64 = 0.0;
    let mut pos_ms: f64 = 0.0;
    let mut frame_idx: u64 = 0;
    let mut playing = false;

    fn read_one_frame(
        bytes: &mut Vec<u8>,
        frames_rx: &XReceiver<Vec<u8>>,
        frame_len: usize,
        ev_tx: &XSender<VideoEvent>,
        w: u32,
        h: u32,
        fps: f64,
        frame_idx: u64,
    ) {
        while bytes.len() < frame_len {
            match frames_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(chunk) => bytes.extend_from_slice(&chunk),
                Err(_) => break,
            }
        }
        if bytes.len() >= frame_len {
            let rgba: Vec<u8> = bytes.drain(..frame_len).collect();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let pos = frame_idx as f64 * 1000.0 / fps;
            let _ = ev_tx.send(VideoEvent::Frame {
                img: ci,
                pos_ms: pos,
            });
        }
    }

    loop {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                VideoCmd::Open(path) => {
                    kill_child(&mut child);
                    frames_rx = None;
                    bytes.clear();
                    current_path = Some(path.clone());
                    dbg_info!("video worker open {:?}", path);
                    match probe_video(&path) {
                        Some((pw, ph, pdur, pfps)) => {
                            let maxdim = 1280u32;
                            let scale = if pw.max(ph) > maxdim {
                                maxdim as f64 / pw.max(ph) as f64
                            } else {
                                1.0
                            };
                            w = ((pw as f64 * scale).round() as u32).max(2);
                            h = ((ph as f64 * scale).round() as u32).max(2);
                            fps = pfps;
                            duration_ms = pdur * 1000.0;
                            pos_ms = 0.0;
                            frame_idx = 0;
                            playing = false;
                            if let Some((c, rx)) = spawn_ffmpeg(&path, 0.0, w, h) {
                                child = Some(c);
                                frames_rx = Some(rx);
                            }
                            let _ = ev_tx.send(VideoEvent::Opened {
                                w,
                                h,
                                duration_ms,
                                fps,
                            });
                            if let Some(rx) = &frames_rx {
                                read_one_frame(
                                    &mut bytes,
                                    rx,
                                    (w * h * 4) as usize,
                                    &ev_tx,
                                    w,
                                    h,
                                    fps,
                                    frame_idx,
                                );
                            }
                        }
                        None => {
                            let _ = ev_tx.send(VideoEvent::Error("probe failed".into()));
                        }
                    }
                }
                VideoCmd::Play => playing = true,
                VideoCmd::Pause => playing = false,
                VideoCmd::Seek(ms) => {
                    if child.is_some() {
                        kill_child(&mut child);
                        frames_rx = None;
                        bytes.clear();
                        pos_ms = ms.max(0.0);
                        frame_idx = ((pos_ms / 1000.0) * fps) as u64;
                        if let Some(cp) = &current_path {
                            if let Some((c, rx)) = spawn_ffmpeg(cp, pos_ms / 1000.0, w, h) {
                                child = Some(c);
                                frames_rx = Some(rx);
                            }
                        }
                        if let Some(rx) = &frames_rx {
                            read_one_frame(
                                &mut bytes,
                                rx,
                                (w * h * 4) as usize,
                                &ev_tx,
                                w,
                                h,
                                fps,
                                frame_idx,
                            );
                        }
                    }
                }
                VideoCmd::Close => {
                    kill_child(&mut child);
                    frames_rx = None;
                    bytes.clear();
                }
            }
        }

        if playing {
            if let Some(rx) = &frames_rx {
                while let Ok(chunk) = rx.try_recv() {
                    bytes.extend_from_slice(&chunk);
                }
            }
            let frame_len = (w * h * 4) as usize;
            if bytes.len() >= frame_len {
                let rgba: Vec<u8> = bytes.drain(..frame_len).collect();
                let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                pos_ms = frame_idx as f64 * 1000.0 / fps;
                frame_idx += 1;
                let _ = ev_tx.send(VideoEvent::Frame { img: ci, pos_ms });
                let interval = 1000.0 / fps;
                thread::sleep(Duration::from_millis((interval / 2.0) as u64));
            } else if child
                .as_mut()
                .and_then(|c| c.try_wait().ok())
                .flatten()
                .is_some()
            {
                playing = false;
                let _ = ev_tx.send(VideoEvent::End);
            } else {
                thread::sleep(Duration::from_millis(2));
            }
        } else {
            thread::sleep(Duration::from_millis(15));
        }
    }
}

fn decode_thumb(path: &Path) -> Option<ColorImage> {
    if is_archive_entry(path) {
        let img = load_image_from_path(path)?;
        return thumb_from_image(img);
    }
    if is_video_ext(path) {
        return decode_video_thumb(path);
    }
    let img = image::open(path).ok()?;
    thumb_from_image(img)
}

fn decode_full(path: &Path) -> Option<(ColorImage, usize, usize)> {
    let img = load_image_from_path(path)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some((ci, w as usize, h as usize))
}

fn decode_preview(path: &Path) -> Option<ColorImage> {
    let img = load_image_from_path(path)?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    const MAX_PX: u32 = 900;
    let largest = w.max(h);
    let scale = if largest > MAX_PX {
        MAX_PX as f64 / largest as f64
    } else {
        1.0
    };
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let small = img.resize(tw, th, FilterType::Triangle).to_rgba8();
    let (ow, oh) = small.dimensions();
    if ow == 0 || oh == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [ow as usize, oh as usize],
        &small,
    ))
}

fn db_path() -> PathBuf {
    if let Some(p) = std::env::var_os("APPDATA") {
        let mut d = PathBuf::from(p);
        d.push("rImageViewer");
        d.push("thumb_cache.db");
        d
    } else {
        let mut d = home_dir();
        d.push(".rImageViewer");
        d.push("thumb_cache.db");
        d
    }
}

fn path_hash(p: &Path) -> String {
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

struct ThumbDb {
    conn: Mutex<Connection>,
}

impl ThumbDb {
    fn open(path: &Path) -> Option<ThumbDb> {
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

    fn lookup(&self, hash: &str) -> Option<(Vec<u8>, i64, i64, i64)> {
        let conn = self.conn.lock().ok()?;
        conn.query_row(
            "SELECT data, mtime, size, tsize FROM thumb_cache WHERE hash = ?1",
            params![hash],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .ok()
    }

    fn upsert(&self, hash: &str, path: &str, data: &[u8], mtime: i64, size: i64, tsize: i64) {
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

fn thumb_to_png(ci: &ColorImage) -> Option<Vec<u8>> {
    let (w, h) = (ci.size[0], ci.size[1]);
    let raw: Vec<u8> = ci.pixels.iter().flat_map(|c| c.to_array()).collect();
    let img = image::RgbaImage::from_raw(w as u32, h as u32, raw)?;
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

fn cache_or_decode_thumb(path: &Path, db: &ThumbDb) -> Option<ColorImage> {
    if is_archive_entry(path) {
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

    if let Some((data, cm, cs, cts)) = db.lookup(&hash) {
        if cm == mtime && cs == size && cts == THUMB_SIZE as i64 {
            if let Ok(img) = image::load_from_memory(&data) {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                if w > 0 && h > 0 {
                    return Some(ColorImage::from_rgba_unmultiplied(
                        [w as usize, h as usize],
                        rgba.as_raw(),
                    ));
                }
            }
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

fn spawn_workers(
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
                            let r = decode_full(&path);
                            let (img, w, h) = match r {
                                Some((i, w, h)) => (Some(i), w, h),
                                None => (None, 0, 0),
                            };
                            WorkResult::Full { path, img, w, h }
                        }
                        Work::Gif(path) => {
                            let frames = decode_gif(&path);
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
                            dbg_log(&format!("DBG worker panic: {}", msg));
                        }
                    }
                }
            })
            .ok();
    }
}

fn spawn_preview_worker(req: XReceiver<PathBuf>, res: XSender<WorkResult>) {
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
                        dbg_log(&format!("DBG preview panic: {}", msg));
                    }
                }
            }
        })
        .ok();
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "C:\\Windows\\Fonts\\simfang.ttf",
        "C:\\Windows\\Fonts\\simkai.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
        "/usr/share/fonts/opentype/source-han-sans/SourceHanSansCN-Regular.otf",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
    ];
    for c in candidates {
        if let Ok(bytes) = fs::read(c) {
            if ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok() {
                fonts
                    .font_data
                    .insert("cjk".into(), egui::FontData::from_owned(bytes));
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    fonts.families.entry(family).or_default().push("cjk".into());
                }
                break;
            }
        }
    }
    ctx.set_fonts(fonts);
}

fn install_theme(ctx: &egui::Context) {
    let accent = Color32::from_rgb(0, 122, 255);
    let fg = Color32::from_rgb(45, 45, 52);
    let border = Color32::from_rgb(226, 226, 233);
    let bg = Color32::from_rgb(247, 247, 250);
    let white = Color32::WHITE;

    let mut v = egui::Visuals::light();
    v.window_fill = bg;
    v.panel_fill = bg;
    v.faint_bg_color = Color32::from_rgb(241, 241, 245);
    v.extreme_bg_color = white;
    v.selection.bg_fill = accent;
    v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(0, 90, 200));
    v.hyperlink_color = accent;

    let w = |state: &mut egui::style::WidgetVisuals| {
        state.weak_bg_fill = white;
        state.bg_fill = white;
        state.fg_stroke = egui::Stroke::new(1.0_f32, fg);
        state.bg_stroke = egui::Stroke::new(1.0_f32, border);
        state.rounding = egui::Rounding::same(8.0);
    };
    w(&mut v.widgets.noninteractive);
    w(&mut v.widgets.inactive);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(236, 240, 248);
    v.widgets.hovered.bg_fill = Color32::from_rgb(236, 240, 248);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, fg);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(168, 188, 220));
    v.widgets.hovered.rounding = egui::Rounding::same(8.0);
    v.widgets.active.weak_bg_fill = accent;
    v.widgets.active.bg_fill = accent;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    v.widgets.active.rounding = egui::Rounding::same(8.0);
    v.widgets.open.bg_fill = accent;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.open.rounding = egui::Rounding::same(8.0);

    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.menu_margin = egui::Margin::same(6.0);
        s.animation_time = 0.12;
    });
}

fn install_icons(ctx: &egui::Context) -> HashMap<String, RetainedImage> {
    let names = [
        "ic_folder_upward",
        "ic_refresh",
        "ic_search",
        "ic_cancel",
        "ic_zoom_in",
        "ic_zoom_out",
        "ic_sort",
        "ic_copy",
        "ic_folder",
        "ic_file_image",
        "ic_arrow_circle_left",
        "ic_arrow_circle_right",
    ];
    let mut map = HashMap::new();
    for n in names {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("icons")
            .join(format!("{}.svg", n));
        if let Ok(bytes) = fs::read(&p) {
            if let Ok(img) = RetainedImage::from_svg_bytes(n, &bytes) {
                map.insert(n.to_string(), img);
            }
        }
    }
    ctx.request_repaint();
    map
}

struct ImageBrowser {
    current_dir: PathBuf,
    drives: Vec<PathBuf>,
    selected: Option<PathBuf>,
    view_image: Option<PathBuf>,
    view_files: Vec<PathBuf>,
    view_dirs: HashSet<PathBuf>,
    filter: String,
    sort_type: SortType,
    grid_size: GridSize,
    zoom: f32,
    last_fit: f32,
    thumbs: HashMap<PathBuf, TextureHandle>,
    full: Option<(PathBuf, TextureHandle, (usize, usize))>,
    icons: HashMap<String, RetainedImage>,
    subdirs: HashMap<PathBuf, Vec<PathBuf>>,
    work_tx: XSender<Work>,
    work_rx: XReceiver<WorkResult>,
    prev_tx: XSender<PathBuf>,
    prev_rx: XReceiver<WorkResult>,
    _db: Option<Arc<ThumbDb>>,
    thumb_pending: HashSet<PathBuf>,
    thumb_order: VecDeque<PathBuf>,
    full_pending: HashSet<PathBuf>,
    previews: HashMap<PathBuf, TextureHandle>,
    preview_pending: HashSet<PathBuf>,
    gif: Option<GifAnim>,
    gif_path: Option<PathBuf>,
    gif_pending: HashSet<PathBuf>,
    video: Option<VideoUiState>,
    video_open_pending: Option<PathBuf>,
    video_scrub: Option<f64>,
    video_cmd_tx: XSender<VideoCmd>,
    video_ev_rx: XReceiver<VideoEvent>,
}

impl ImageBrowser {
    fn new(cc: &eframe::CreationContext) -> Self {
        let ctx = &cc.egui_ctx;
        install_fonts(ctx);
        install_theme(ctx);
        let icons = install_icons(ctx);

        let (req_tx, req_rx) = unbounded();
        let (res_tx, res_rx) = unbounded();
        let db = ThumbDb::open(&db_path()).map(Arc::new);
        spawn_workers(req_rx, res_tx, 4, db.clone());

        let (prev_tx, prev_rx) = unbounded();
        let (prev_res_tx, prev_res_rx) = unbounded();
        spawn_preview_worker(prev_rx, prev_res_tx);

        let (video_cmd_tx, video_cmd_rx) = unbounded();
        let (video_ev_tx, video_ev_rx) = unbounded();
        thread::Builder::new()
            .name("video-worker".into())
            .spawn(move || video_worker(video_cmd_rx, video_ev_tx))
            .ok();

        let home = home_dir();
        let mut pics = home.clone();
        pics.push("Pictures");
        let start = if pics.is_dir() { pics } else { home };
        dbg_info!(
            "init: db={} cache_path={:?} start_dir={:?}",
            db.is_some(),
            db_path(),
            start
        );
        let mut b = Self {
            current_dir: start,
            drives: Vec::new(),
            selected: None,
            view_image: None,
            view_files: Vec::new(),
            view_dirs: HashSet::new(),
            filter: String::new(),
            sort_type: SortType::FileName,
            grid_size: GridSize::Middle,
            zoom: 1.0,
            last_fit: 1.0,
            thumbs: HashMap::new(),
            full: None,
            icons,
            subdirs: HashMap::new(),
            work_tx: req_tx,
            work_rx: res_rx,
            prev_tx,
            prev_rx: prev_res_rx,
            _db: db,
            thumb_pending: HashSet::new(),
            thumb_order: VecDeque::new(),
            full_pending: HashSet::new(),
            previews: HashMap::new(),
            preview_pending: HashSet::new(),
            gif: None,
            gif_path: None,
            gif_pending: HashSet::new(),
            video: None,
            video_open_pending: None,
            video_scrub: None,
            video_cmd_tx,
            video_ev_rx,
        };
        b.rebuild_drives();
        b.refresh_dir();
        b
    }

    fn rebuild_drives(&mut self) {
        self.drives.clear();
        if cfg!(windows) {
            for c in b'A'..=b'Z' {
                let p = format!("{}:\\", c as char);
                if Path::new(&p).exists() {
                    self.drives.push(PathBuf::from(p));
                }
            }
        } else {
            self.drives.push(PathBuf::from("/"));
        }
    }

    fn name_key(p: &Path) -> String {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    }

    fn time_key<F: Fn(&fs::Metadata) -> Option<SystemTime>>(p: &Path, f: F) -> u128 {
        fs::metadata(p)
            .ok()
            .and_then(|m| f(&m))
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }

    fn sort_files(&mut self) {
        let st = self.sort_type;
        self.view_files.sort_by(|a, b| match st {
            SortType::FileName => Self::name_key(a).cmp(&Self::name_key(b)),
            SortType::FileLength => {
                let la = fs::metadata(a).map(|m| m.len()).unwrap_or(0);
                let lb = fs::metadata(b).map(|m| m.len()).unwrap_or(0);
                la.cmp(&lb)
            }
            SortType::CreateTime => Self::time_key(a, |m| m.created().ok())
                .cmp(&Self::time_key(b, |m| m.created().ok())),
            SortType::LastModified => Self::time_key(a, |m| m.modified().ok())
                .cmp(&Self::time_key(b, |m| m.modified().ok())),
        });
    }

    fn refresh_dir(&mut self) {
        if let Some((archive, inner)) = split_archive(&self.current_dir) {
            let (files, dirs) = list_archive_dir(&archive, &inner);
            self.view_dirs = dirs;
            self.view_files = files;
        } else {
            let (files, dirs) = list_fs_dir(&self.current_dir);
            self.view_dirs = dirs;
            self.view_files = files;
        }
        for d in &self.view_dirs {
            self.view_files.push(d.clone());
        }
        self.sort_files();
        dbg_info!(
            "refresh: dir={:?} files={} dirs={}",
            self.current_dir,
            self.view_files.len(),
            self.view_dirs.len()
        );
        if let Some(sel) = &self.selected {
            if !self.view_files.contains(sel) {
                self.selected = None;
            }
        }
        self.full = None;
        self.full_pending.clear();
        self.preview_pending.clear();
        self.previews.clear();
        self.reset_gif();
        self.reset_video();
    }

    fn refresh_all(&mut self) {
        self.subdirs_clear();
        self.thumbs.clear();
        self.thumb_order.clear();
        self.thumb_pending.clear();
        self.full = None;
        self.full_pending.clear();
        self.preview_pending.clear();
        self.previews.clear();
        self.rebuild_drives();
        self.refresh_dir();
    }

    fn navigate(&mut self, path: &Path) {
        if path == &self.current_dir {
            return;
        }
        dbg_info!("navigate -> {:?}", path);
        self.current_dir = path.to_path_buf();
        self.selected = None;
        self.view_image = None;
        self.zoom = 1.0;
        self.thumb_pending.clear();
        self.reset_gif();
        self.refresh_dir();
    }

    fn go_up(&mut self) {
        if let Some((archive, inner)) = split_archive(&self.current_dir) {
            if inner.is_empty() {
                let fs_parent = archive
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or(archive.clone());
                self.navigate(&fs_parent);
            } else {
                let t = inner.trim_end_matches('/');
                let parent_inner = match t.rfind('/') {
                    Some(i) => t[..i].to_string(),
                    None => String::new(),
                };
                let target = if parent_inner.is_empty() {
                    archive_root_dir(&archive)
                } else {
                    PathBuf::from(format!("{}!/{}", archive.display(), parent_inner))
                };
                self.navigate(&target);
            }
        } else if let Some(parent) = self.current_dir.parent().map(|p| p.to_path_buf()) {
            self.navigate(&parent);
        }
    }

    fn enter_archive(&mut self, path: &Path) {
        dbg_info!("enter archive {:?}", path);
        self.navigate(&archive_root_dir(path));
    }

    fn subdirs_clear(&mut self) {
        self.subdirs.clear();
    }

    fn subdirs_of(&mut self, path: &Path) -> Vec<PathBuf> {
        if let Some(v) = self.subdirs.get(path) {
            return v.clone();
        }
        let mut v: Vec<PathBuf> = fs::read_dir(path)
            .ok()
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_dir() && !hidden_or_system(p))
                    .collect()
            })
            .unwrap_or_default();
        v.sort_by(|a, b| Self::name_key(a).cmp(&Self::name_key(b)));
        self.subdirs.insert(path.to_path_buf(), v.clone());
        v
    }

    fn filtered_files(&self) -> Vec<PathBuf> {
        let f = self.filter.trim().to_lowercase();
        if f.is_empty() {
            return self.view_files.clone();
        }
        self.view_files
            .iter()
            .filter(|p| {
                p.file_name()
                    .map(|s| s.to_string_lossy().to_lowercase().contains(&f))
                    .unwrap_or(false)
            })
            .cloned()
            .collect()
    }

    fn request_thumbs(&mut self, files: &[PathBuf], ctx: &egui::Context) {
        const MAX_OUT: usize = 24;
        let mut sent = 0;
        for f in files {
            if self.thumb_pending.len() >= MAX_OUT {
                break;
            }
            if !self.thumbs.contains_key(f) && !self.thumb_pending.contains(f) {
                self.thumb_pending.insert(f.clone());
                let _ = self.work_tx.send(Work::Thumb(f.clone()));
                sent += 1;
            }
        }
        if sent > 0 {
            ctx.request_repaint();
        }
    }

    fn parent_is_current(&self, path: &Path) -> bool {
        if let Some((cur_arc, cur_inner)) = split_archive(&self.current_dir) {
            if let Some((p_arc, p_inner)) = split_archive(path) {
                if cur_arc != p_arc {
                    return false;
                }
                let cur = cur_inner.trim_end_matches('/');
                let t = p_inner.trim_end_matches('/');
                let parent_inner = match t.rfind('/') {
                    Some(i) => &t[..i],
                    None => "",
                };
                parent_inner == cur
            } else {
                false
            }
        } else {
            path.parent() == Some(self.current_dir.as_path())
        }
    }

    fn handle_result(&mut self, ctx: &egui::Context, r: WorkResult) {
        match r {
            WorkResult::Thumb { path, img } => {
                self.thumb_pending.remove(&path);
                if let Some(ci) = img {
                    if self.parent_is_current(&path) {
                        if !self.thumbs.contains_key(&path) {
                            if self.thumbs.len() >= MAX_THUMB_CACHE {
                                if let Some(old) = self.thumb_order.pop_front() {
                                    self.thumbs.remove(&old);
                                }
                            }
                            let tex = ctx.load_texture(
                                path.to_string_lossy().to_string(),
                                ci,
                                TextureOptions::LINEAR,
                            );
                            self.thumbs.insert(path.clone(), tex);
                            self.thumb_order.push_back(path);
                        }
                    }
                }
            }
            WorkResult::Full { path, img, w, h } => {
                self.full_pending.remove(&path);
                if let Some(ci) = img {
                    let tex = ctx.load_texture(
                        format!("full:{}", path.to_string_lossy()),
                        ci,
                        TextureOptions::LINEAR,
                    );
                    self.full = Some((path, tex, (w, h)));
                }
            }
            WorkResult::Preview { path, img } => {
                self.preview_pending.remove(&path);
                if let Some(ci) = img {
                    if self.previews.len() >= 8 {
                        self.previews.clear();
                    }
                    let tex = ctx.load_texture(
                        format!("prev:{}", path.to_string_lossy()),
                        ci,
                        TextureOptions::LINEAR,
                    );
                    self.previews.insert(path, tex);
                }
            }
            WorkResult::Gif { path, frames } => {
                self.gif_pending.remove(&path);
                if let Some(frames) = frames {
                    self.gif_path = Some(path);
                    self.gif = Some(GifAnim {
                        frames,
                        idx: 0,
                        since_start: Duration::ZERO,
                        last_tick: Instant::now(),
                        tex: None,
                    });
                }
            }
        }
    }

    fn reset_gif(&mut self) {
        self.gif = None;
        self.gif_path = None;
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        let mut n = 0;
        while n < 16 {
            match self.work_rx.try_recv() {
                Ok(r) => {
                    n += 1;
                    self.handle_result(ctx, r);
                }
                Err(_) => break,
            }
        }
        let mut n = 0;
        while n < 8 {
            match self.prev_rx.try_recv() {
                Ok(r) => {
                    n += 1;
                    self.handle_result(ctx, r);
                }
                Err(_) => break,
            }
        }
        if !self.thumb_pending.is_empty()
            || !self.full_pending.is_empty()
            || !self.preview_pending.is_empty()
            || !self.gif_pending.is_empty()
        {
            ctx.request_repaint();
        }
    }

    fn poll_video(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.video_ev_rx.try_recv() {
            match ev {
                VideoEvent::Opened {
                    w,
                    h,
                    duration_ms,
                    fps,
                } => {
                    if let Some(v) = &mut self.video {
                        v.width = w;
                        v.height = h;
                        v.duration_ms = duration_ms;
                        v.fps = fps;
                        v.playing = false;
                        v.pos_ms = 0.0;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::Frame { img, pos_ms } => {
                    if let Some(v) = &mut self.video {
                        v.frame = Some(img);
                        v.pos_ms = pos_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::End => {
                    if let Some(v) = &mut self.video {
                        v.playing = false;
                        v.pos_ms = v.duration_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::Error(msg) => {
                    if let Some(v) = &mut self.video {
                        v.failed = Some(msg);
                        v.playing = false;
                    }
                    ctx.request_repaint();
                }
            }
        }
        if let Some(v) = &mut self.video {
            if v.duration_ms > 0.0 || v.failed.is_some() {
                self.video_open_pending = None;
            }
        }
    }

    fn reset_video(&mut self) {
        let _ = self.video_cmd_tx.send(VideoCmd::Close);
        self.video = None;
        self.video_open_pending = None;
    }

    fn next_image(&mut self, delta: isize) {
        let media: Vec<PathBuf> = self
            .view_files
            .iter()
            .filter(|f| !self.view_dirs.contains(*f))
            .cloned()
            .collect();
        if media.is_empty() {
            return;
        }
        let cur = self.view_image.clone().or_else(|| self.selected.clone());
        let pos = cur.and_then(|c| media.iter().position(|f| f == &c));
        let ni = match pos {
            Some(i) => ((i as isize + delta).rem_euclid(media.len() as isize)) as usize,
            None => 0,
        };
        self.view_image = Some(media[ni].clone());
        self.selected = Some(media[ni].clone());
        self.zoom = 1.0;
    }

    fn icon_button(&self, ui: &mut egui::Ui, name: &str, tip: &str) -> bool {
        if let Some(ri) = self.icons.get(name) {
            let img = egui::Image::new(egui::load::SizedTexture::new(
                ri.texture_id(ui.ctx()),
                ri.size_vec2(),
            ))
            .max_size(Vec2::splat(20.0));
            ui.add(egui::ImageButton::new(img))
                .on_hover_text(tip)
                .clicked()
        } else {
            ui.add(egui::Button::new(tip)).clicked()
        }
    }

    fn top_global(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("global")
            .frame(
                egui::Frame::default()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(
                        egui::RichText::new("rImageViewer").strong(),
                    ));
                    ui.separator();
                    if self.view_image.is_some() {
                        if self.icon_button(ui, "ic_arrow_circle_left", "Previous (Left)") {
                            self.next_image(-1);
                        }
                        if self.icon_button(ui, "ic_arrow_circle_right", "Next (Right)") {
                            self.next_image(1);
                        }
                        ui.separator();
                        if ui.button("-").clicked() {
                            self.zoom /= 1.25;
                        }
                        if ui.button("+").clicked() {
                            self.zoom *= 1.25;
                        }
                        if ui.button("100%").clicked() {
                            self.zoom = (1.0 / self.last_fit.max(0.01)).min(100.0);
                        }
                        if ui.button("Fit").clicked() {
                            self.zoom = 1.0;
                        }
                        ui.separator();
                        if ui.button("Back").clicked() {
                            self.reset_gif();
                            self.reset_video();
                            self.view_image = None;
                        }
                        if let Some(p) = &self.view_image {
                            ui.separator();
                            let fname = p
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            ui.add(egui::Label::new(fname).truncate());
                        }
                    } else {
                        if ui.button("Home").clicked() {
                            self.navigate(&home_dir());
                        }
                    }
                });
                ui.add_space(2.0);
            });
    }

    fn folder_tree(&mut self, ui: &mut egui::Ui) {
        let roots = self.drives.clone();
        for root in roots {
            self.folder_node(ui, &root, 0);
        }
    }

    fn folder_node(&mut self, ui: &mut egui::Ui, path: &Path, depth: usize) {
        if depth > 12 {
            return;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
        let subs = self.subdirs_of(path);
        if subs.is_empty() {
            let is_sel = self.current_dir == path;
            let resp = ui.selectable_label(is_sel, name);
            if resp.clicked() {
                self.navigate(path);
            }
            return;
        }
        let res = egui::CollapsingHeader::new(egui::RichText::new(name).color(
            if self.current_dir == path {
                Color32::from_rgb(0, 110, 255)
            } else {
                Color32::from_rgb(60, 60, 68)
            },
        ))
        .default_open(self.current_dir.starts_with(path))
        .show(ui, |ui| {
            let subs2 = subs.clone();
            for sub in &subs2 {
                self.folder_node(ui, sub, depth + 1);
            }
        });
        if res.header_response.clicked() {
            self.navigate(path);
        }
    }

    fn fs_path_components(p: &Path) -> Vec<PathBuf> {
        let mut parts: Vec<PathBuf> = Vec::new();
        #[cfg(windows)]
        let base: Option<PathBuf> = {
            let s = p.to_string_lossy().to_string();
            s.split(':')
                .next()
                .map(|d| PathBuf::from(format!("{}:\\", d)))
        };
        #[cfg(not(windows))]
        let base: Option<PathBuf> = Some(PathBuf::from("/"));
        if let Some(mut b) = base {
            parts.push(b.clone());
            for comp in p.components().skip(1) {
                if let std::path::Component::Normal(c) = comp {
                    b.push(c);
                    parts.push(b.clone());
                }
            }
        }
        parts
    }

    fn path_components(&self) -> Vec<PathBuf> {
        if let Some((archive, inner)) = split_archive(&self.current_dir) {
            let mut parts = Self::fs_path_components(&archive);
            if let Some(last) = parts.pop() {
                parts.push(archive_root_dir(&last));
            }
            let mut acc = String::new();
            for comp in inner.split('/').filter(|c| !c.is_empty()) {
                acc = if acc.is_empty() {
                    comp.to_string()
                } else {
                    format!("{}/{}", acc, comp)
                };
                parts.push(PathBuf::from(format!("{}!/{}", archive.display(), acc)));
            }
            parts
        } else {
            Self::fs_path_components(&self.current_dir)
        }
    }

    fn func_row(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            if self.icon_button(ui, "ic_folder_upward", "Up") {
                self.go_up();
            }
            if self.icon_button(ui, "ic_refresh", "Refresh") {
                self.refresh_all();
            }
            ui.separator();
            ui.add(
                TextEdit::singleline(&mut self.filter)
                    .hint_text("Search")
                    .desired_width(180.0),
            );
            if !self.filter.is_empty() && self.icon_button(ui, "ic_cancel", "Clear") {
                self.filter.clear();
            }
            ui.separator();
            if self.icon_button(ui, "ic_zoom_out", "Smaller tiles") {
                self.grid_size = self.grid_size.step(-1);
            }
            for (label, gs) in [
                ("SM", GridSize::Small),
                ("MD", GridSize::Middle),
                ("LG", GridSize::Large),
            ] {
                let sel = self.grid_size == gs;
                if ui.selectable_label(sel, label).clicked() {
                    self.grid_size = gs;
                }
            }
            if self.icon_button(ui, "ic_zoom_in", "Larger tiles") {
                self.grid_size = self.grid_size.step(1);
            }
            ui.separator();
            let st = self.sort_type;
            ui.menu_button(st.label(), |ui| {
                for t in [
                    SortType::FileName,
                    SortType::FileLength,
                    SortType::CreateTime,
                    SortType::LastModified,
                ] {
                    if ui.selectable_label(st == t, t.label()).clicked() {
                        self.sort_type = t;
                        self.sort_files();
                        ui.close_menu();
                    }
                }
            });
        });
        ui.add_space(2.0);
    }

    fn path_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let parts = self.path_components();
            for (i, p) in parts.iter().enumerate() {
                if i > 0 {
                    ui.add_space(3.0);
                    ui.label(egui::RichText::new("›").color(Color32::from_rgb(170, 170, 180)));
                    ui.add_space(3.0);
                }
                let is_sel = self.current_dir == *p;
                let label = {
                    let s = p.to_string_lossy().to_string();
                    if s.ends_with("!/") {
                        let name = s.trim_end_matches("!/");
                        std::path::Path::new(name)
                            .file_name()
                            .map(|f| f.to_string_lossy().to_string())
                            .unwrap_or(name.to_string())
                    } else {
                        p.file_name()
                            .and_then(|f| f.to_str())
                            .map(|f| f.to_string())
                            .unwrap_or_else(|| p.to_string_lossy().to_string())
                    }
                };
                let text = egui::RichText::new(label).color(if is_sel {
                    Color32::from_rgb(0, 110, 255)
                } else {
                    Color32::from_rgb(90, 90, 100)
                });
                if ui
                    .add(egui::SelectableLabel::new(is_sel, text))
                    .on_hover_text(format!("{}", p.display()))
                    .clicked()
                {
                    self.navigate(p);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.icon_button(ui, "ic_copy", "Copy path") {
                    ui.ctx()
                        .copy_text(self.current_dir.to_string_lossy().to_string());
                }
            });
        });
    }

    fn paint_badge(&self, ui: &egui::Ui, bottom_right: egui::Pos2, text: &str) {
        if text.is_empty() {
            return;
        }
        let w = text.chars().count() as f32 * 6.0 + 8.0;
        let h = 15.0;
        let rect = egui::Rect::from_min_max(
            bottom_right - Vec2::new(w + 3.0, h + 3.0),
            bottom_right - Vec2::new(3.0, 3.0),
        );
        ui.painter()
            .rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(9.0),
            Color32::WHITE,
        );
    }

    fn paint_play_icon(&self, ui: &egui::Ui, center: egui::Pos2, r: f32) {
        ui.painter()
            .circle_filled(center, r, Color32::from_rgba_unmultiplied(0, 0, 0, 130));
        let tri = [
            center + egui::vec2(-r * 0.35, -r * 0.55),
            center + egui::vec2(-r * 0.35, r * 0.55),
            center + egui::vec2(r * 0.65, 0.0),
        ];
        ui.painter().add(egui::Shape::convex_polygon(
            tri.to_vec(),
            Color32::WHITE,
            egui::Stroke::NONE,
        ));
    }

    fn grid_cell(&mut self, ui: &mut egui::Ui, f: &PathBuf, tw: f32, img_h: f32) {
        let selected = self.selected.as_ref() == Some(f);
        let is_dir = self.view_dirs.contains(f);
        let tex = if is_dir {
            None
        } else {
            self.thumbs.get(f).cloned()
        };
        let frame = egui::Frame::default()
            .rounding(10.0)
            .inner_margin(egui::Margin::same(8.0))
            .stroke(egui::Stroke::new(
                1.0_f32,
                if selected {
                    Color32::from_rgb(0, 122, 255)
                } else {
                    Color32::from_rgb(230, 230, 237)
                },
            ))
            .fill(Color32::WHITE)
            .shadow(egui::epaint::Shadow {
                offset: egui::vec2(0.0, 1.0),
                blur: 4.0,
                spread: 0.0,
                color: Color32::from_black_alpha(18),
            });
        let fr = frame.show(ui, |ui| {
            ui.set_width(tw);
            ui.vertical(|ui| {
                let (img_rect, _) = ui.allocate_exact_size(Vec2::new(tw, img_h), Sense::hover());
                ui.painter()
                    .rect_filled(img_rect, 8.0, Color32::from_rgb(238, 238, 243));
                let ext = f
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_uppercase();
                let short_ext: String = ext.chars().take(4).collect();
                if is_dir {
                    if let Some(ri) = self.icons.get("ic_folder") {
                        let tex_id = ri.texture_id(ui.ctx());
                        let ts = ri.size_vec2();
                        if ts.y > 0.0 {
                            let scale = 42.0 / ts.y;
                            let disp = ts * scale;
                            let rect = egui::Rect::from_center_size(img_rect.center(), disp);
                            ui.painter().image(
                                tex_id,
                                rect,
                                egui::Rect::from_min_max(
                                    egui::pos2(0.0, 0.0),
                                    egui::pos2(1.0, 1.0),
                                ),
                                Color32::from_rgb(200, 200, 208),
                            );
                        }
                    }
                    ui.painter().text(
                        img_rect.center() + egui::vec2(0.0, 40.0),
                        Align2::CENTER_CENTER,
                        "Folder",
                        FontId::proportional(9.0),
                        Color32::from_gray(140),
                    );
                } else if is_archive_ext(f) {
                    let box_rect =
                        egui::Rect::from_center_size(img_rect.center(), Vec2::new(46.0, 40.0));
                    ui.painter()
                        .rect_filled(box_rect, 6.0, Color32::from_rgb(230, 232, 240));
                    ui.painter().text(
                        box_rect.center(),
                        Align2::CENTER_CENTER,
                        if short_ext.is_empty() {
                            "ZIP"
                        } else {
                            &short_ext
                        },
                        FontId::proportional(13.0),
                        Color32::from_rgb(90, 100, 120),
                    );
                } else if let Some(t) = &tex {
                    let ts = t.size_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let scale = (tw / ts.x).min(img_h / ts.y).min(1.0);
                        let disp = ts * scale;
                        let rect = egui::Rect::from_center_size(img_rect.center(), disp);
                        ui.painter().image(
                            t.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else {
                    ui.painter().text(
                        img_rect.center(),
                        Align2::CENTER_CENTER,
                        "...",
                        FontId::proportional(18.0),
                        Color32::from_gray(150),
                    );
                }
                if !is_dir && !is_archive_ext(f) && !short_ext.is_empty() {
                    self.paint_badge(
                        ui,
                        img_rect.right_bottom() - egui::vec2(0.0, 2.0),
                        &short_ext,
                    );
                }
                if is_video_ext(f) {
                    self.paint_play_icon(ui, img_rect.center(), 14.0);
                }
                ui.add_space(6.0);
                let fname = f
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(fname)
                            .size(11.5)
                            .color(Color32::from_rgb(60, 60, 68)),
                    )
                    .truncate(),
                );
            });
        });
        let resp = fr.response.interact(Sense::click());
        if resp.hovered() && !selected {
            ui.painter().rect_stroke(
                fr.response.rect,
                10.0,
                egui::Stroke::new(1.5_f32, Color32::from_rgb(168, 188, 220)),
            );
        }
        if resp.double_clicked() {
            self.selected = Some(f.clone());
            if self.view_dirs.contains(f) {
                self.navigate(f);
            } else if is_archive_ext(f) {
                self.enter_archive(f);
            } else if is_media_ext(f) {
                self.view_image = Some(f.clone());
                self.zoom = 1.0;
            }
        } else if resp.clicked() {
            self.selected = Some(f.clone());
        }
    }

    fn thumbnail_grid(&mut self, ui: &mut egui::Ui) {
        let files = self.filtered_files();
        if files.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label("No images in this folder");
            });
            return;
        }
        let tw = self.grid_size.width();
        let img_h = tw * 0.75;
        let cell_w = tw + 24.0;
        let cols = ((ui.available_width() / cell_w) as usize).max(1);
        let row_h = img_h + 52.0;
        let total_rows = files.len().div_ceil(cols);
        egui::Frame::default()
            .inner_margin(egui::Margin::symmetric(14.0, 14.0))
            .show(ui, |ui| {
                egui::ScrollArea::both()
                    .id_salt("thumbs_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, total_rows, |ui, range| {
                        let start = range.start * cols;
                        let end = (range.end * cols).min(files.len());
                        if start < end {
                            let vis: Vec<PathBuf> = files[start..end]
                                .iter()
                                .filter(|f| !self.view_dirs.contains(*f))
                                .cloned()
                                .collect();
                            self.request_thumbs(&vis, ui.ctx());
                        }
                        for row in range {
                            let row_start = row * cols;
                            ui.horizontal(|ui| {
                                for c in 0..cols {
                                    let i = row_start + c;
                                    if i >= files.len() {
                                        break;
                                    }
                                    self.grid_cell(ui, &files[i], tw, img_h);
                                }
                            });
                        }
                    });
            });
    }

    fn draw_fitted_in(&self, ui: &egui::Ui, tex: &TextureHandle, box_rect: egui::Rect) {
        let ts = tex.size_vec2();
        if ts.x <= 0.0 || ts.y <= 0.0 {
            return;
        }
        let scale = (box_rect.width() / ts.x).min(box_rect.height() / ts.y);
        let size = Vec2::new(ts.x * scale, ts.y * scale);
        let rect = egui::Rect::from_center_size(box_rect.center(), size);
        ui.painter().image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        ui.add(egui::Label::new(
            egui::RichText::new("PREVIEW")
                .size(10.5)
                .strong()
                .color(Color32::from_gray(110)),
        ));
        ui.add_space(6.0);
        let sel = match &self.selected {
            Some(p) => p.clone(),
            None => {
                let rect = ui.available_rect_before_wrap();
                ui.painter()
                    .rect_filled(rect, 10.0, Color32::from_rgb(244, 244, 247));
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "Select an image",
                    FontId::proportional(13.0),
                    Color32::from_gray(140),
                );
                return;
            }
        };

        let is_dir_sel = self.view_dirs.contains(&sel);
        if is_dir_sel || (is_archive_ext(&sel) && !is_archive_entry(&sel)) {
            let card_h = (ui.available_height() - 72.0).clamp(90.0, 360.0);
            let (rect, _resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), card_h), Sense::hover());
            let painter = ui.painter();
            painter.rect(
                rect.shrink(1.0),
                10.0,
                Color32::WHITE,
                egui::Stroke::new(1.0_f32, Color32::from_rgb(230, 230, 237)),
            );
            let inner = rect.shrink(8.0);
            painter.rect_filled(inner, 7.0, Color32::from_rgb(238, 238, 243));
            let icon_name = if is_dir_sel {
                "ic_folder"
            } else {
                "ic_file_image"
            };
            if let Some(ri) = self.icons.get(icon_name) {
                let ts = ri.size_vec2();
                if ts.y > 0.0 {
                    let scale = 52.0 / ts.y;
                    let disp = ts * scale;
                    let r = egui::Rect::from_center_size(inner.center(), disp);
                    painter.image(
                        ri.texture_id(ui.ctx()),
                        r,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::from_rgb(190, 195, 205),
                    );
                }
            }
            painter.text(
                inner.center() + egui::vec2(0.0, 44.0),
                Align2::CENTER_CENTER,
                if is_dir_sel { "Folder" } else { "Archive" },
                FontId::proportional(12.0),
                Color32::from_gray(130),
            );
            ui.add_space(6.0);
            self.preview_meta(ui, &sel);
            return;
        }

        if is_video_ext(&sel) {
            self.preview_video(ui, &sel);
        } else {
            let tex_opt = self.previews.get(&sel).cloned();
            let thumb = self.thumbs.get(&sel).cloned();
            let card_h = (ui.available_height() - 72.0).clamp(90.0, 360.0);
            let (rect, _resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), card_h), Sense::hover());
            let painter = ui.painter();
            painter.rect(
                rect.shrink(1.0),
                10.0,
                Color32::WHITE,
                egui::Stroke::new(1.0_f32, Color32::from_rgb(230, 230, 237)),
            );
            let inner = rect.shrink(8.0);
            painter.rect_filled(inner, 7.0, Color32::from_rgb(238, 238, 243));
            if let Some(t) = tex_opt {
                self.draw_fitted_in(ui, &t, inner);
            } else if let Some(t) = thumb {
                self.draw_fitted_in(ui, &t, inner);
            } else {
                if !self.preview_pending.contains(&sel) {
                    self.preview_pending.insert(sel.clone());
                    let _ = self.prev_tx.send(sel.clone());
                    ui.ctx().request_repaint();
                }
                painter.text(
                    inner.center(),
                    Align2::CENTER_CENTER,
                    "Loading...",
                    FontId::proportional(13.0),
                    Color32::from_gray(120),
                );
            }
            ui.add_space(6.0);
            self.preview_meta(ui, &sel);
        }
    }

    fn preview_video(&mut self, ui: &mut egui::Ui, sel: &PathBuf) {
        let need_open = self
            .video
            .as_ref()
            .map(|v| v.path != *sel || (v.width == 0 && v.frame.is_none()))
            .unwrap_or(true);
        if need_open {
            if self.video_open_pending.as_deref() != Some(sel.as_path()) {
                let _ = self.video_cmd_tx.send(VideoCmd::Open(sel.clone()));
                self.video = Some(VideoUiState {
                    path: sel.clone(),
                    width: 0,
                    height: 0,
                    duration_ms: 0.0,
                    fps: 30.0,
                    playing: false,
                    pos_ms: 0.0,
                    frame: None,
                    tex: None,
                    failed: None,
                });
                self.video_open_pending = Some(sel.clone());
                self.video_scrub = None;
                ui.ctx().request_repaint();
            }
        }

        let (pos, dur, playing) = {
            let v = self.video.as_ref();
            match v {
                Some(v) if v.path == *sel => (v.pos_ms, v.duration_ms.max(1.0), v.playing),
                _ => (0.0, 1.0, false),
            }
        };

        let frame = self.video.as_ref().and_then(|v| v.frame.clone());
        let thumb = self.thumbs.get(sel).cloned();

        let card_h = (ui.available_height() - 96.0).clamp(90.0, 360.0);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), card_h), Sense::click());
        let painter = ui.painter();
        painter.rect(
            rect.shrink(1.0),
            10.0,
            Color32::WHITE,
            egui::Stroke::new(1.0_f32, Color32::from_rgb(230, 230, 237)),
        );
        let inner = rect.shrink(8.0);
        painter.rect_filled(inner, 7.0, Color32::from_rgb(238, 238, 243));
        if let Some(ci) = &frame {
            let tex = ui.ctx().load_texture(
                String::from("prev-video"),
                ci.clone(),
                TextureOptions::LINEAR,
            );
            if let Some(v) = &mut self.video {
                v.tex = Some(tex.clone());
            }
            self.draw_fitted_in(ui, &tex, inner);
            if let Some(v) = &self.video {
                if !v.playing {
                    self.paint_play_icon(ui, inner.center(), 22.0);
                }
            }
        } else if let Some(t) = thumb {
            self.draw_fitted_in(ui, &t, inner);
            self.paint_play_icon(ui, inner.center(), 22.0);
        } else {
            painter.text(
                inner.center(),
                Align2::CENTER_CENTER,
                "Loading...",
                FontId::proportional(13.0),
                Color32::from_gray(120),
            );
        }
        if resp.clicked() {
            self.view_image = Some(sel.clone());
            self.zoom = 1.0;
            ui.ctx().request_repaint();
        }

        ui.add_space(6.0);
        let mut slider_val = self.video_scrub.unwrap_or(pos);
        let row_w = ui.available_width();
        let time_w = 80.0;
        let slider_w = (row_w - 56.0 - time_w - 16.0).max(40.0);
        ui.horizontal(|ui| {
            let btn = ui.add_sized(
                [56.0, 24.0],
                egui::Button::new(if playing { "Pause" } else { "Play" }),
            );
            if btn.clicked() {
                if let Some(v) = &mut self.video {
                    v.playing = !v.playing;
                    let _ = self.video_cmd_tx.send(if v.playing {
                        VideoCmd::Play
                    } else {
                        VideoCmd::Pause
                    });
                }
                ui.ctx().request_repaint();
            }
            let time = format!("{} / {}", format_ts(pos), format_ts(dur));
            let (rect, _) = ui.allocate_exact_size(Vec2::new(slider_w, 24.0), Sense::hover());
            let resp = ui
                .allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                    ui.spacing_mut().slider_width = slider_w;
                    ui.add(
                        egui::Slider::new(&mut slider_val, 0.0..=dur)
                            .show_value(false)
                            .custom_formatter(|x, _| format_ts(x))
                            .custom_parser(|s| s.parse().ok()),
                    )
                })
                .inner;
            if resp.dragged() {
                self.video_scrub = Some(slider_val);
            } else if resp.drag_stopped() {
                self.video_scrub = None;
                let _ = self.video_cmd_tx.send(VideoCmd::Seek(slider_val));
                if let Some(v) = &mut self.video {
                    v.pos_ms = slider_val;
                }
                ui.ctx().request_repaint();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.set_width(time_w);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(time)
                            .size(11.0)
                            .color(Color32::from_gray(110)),
                    )
                    .truncate(),
                );
            });
        });
        ui.add_space(4.0);
        self.preview_meta(ui, sel);
    }

    fn preview_meta(&mut self, ui: &mut egui::Ui, sel: &PathBuf) {
        let fname = sel
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let dims = if is_video_ext(sel) {
            self.video
                .as_ref()
                .filter(|v| v.path == *sel && v.width > 0)
                .map(|v| format!("{} x {}", v.width, v.height))
        } else {
            image::image_dimensions(sel)
                .ok()
                .map(|(w, h)| format!("{} x {}", w, h))
        };
        let size_text = fs::metadata(sel)
            .ok()
            .map(|m| format!("{:.1} KB", m.len() as f64 / 1024.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(fname)
                        .size(12.0)
                        .strong()
                        .color(Color32::from_rgb(55, 55, 62)),
                )
                .truncate(),
            );
            if let Some(d) = dims {
                ui.add(egui::Label::new(
                    egui::RichText::new(d)
                        .size(11.0)
                        .color(Color32::from_gray(120)),
                ));
            }
            if let Some(s) = size_text {
                ui.add(egui::Label::new(
                    egui::RichText::new(s)
                        .size(11.0)
                        .color(Color32::from_gray(120)),
                ));
            }
        });
    }

    fn handle_wheel_zoom(&mut self, ctx: &egui::Context) {
        let scroll = ctx.input_mut(|i| {
            let d = i.raw_scroll_delta.y;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            d
        });
        if scroll > 0.0 {
            self.zoom *= 1.1;
        } else if scroll < 0.0 {
            self.zoom /= 1.1;
        }
    }

    fn fit_disp(&mut self, ui: &egui::Ui, w: usize, h: usize) -> (Vec2, f32) {
        let avail = ui.available_rect_before_wrap();
        let fit = Vec2::new(
            (avail.width() - 8.0).max(1.0),
            (avail.height() - 8.0).max(1.0),
        );
        let base = (fit.x / w as f32).min(fit.y / h as f32).min(1.0);
        self.last_fit = base;
        let disp_scale = (base * self.zoom).max(0.01);
        let disp = Vec2::new(
            (w as f32 * disp_scale).max(1.0),
            (h as f32 * disp_scale).max(1.0),
        );
        (disp, disp_scale)
    }

    fn play_gif(&mut self, ui: &mut egui::Ui, path: &Path) {
        if self.gif_path.as_deref() != Some(path) || self.gif.is_none() {
            if !self.gif_pending.contains(path) {
                self.gif_pending.insert(path.to_path_buf());
                dbg_info!("request gif decode {:?}", path);
                let _ = self.work_tx.send(Work::Gif(path.to_path_buf()));
                ui.ctx().request_repaint();
            }
            ui.centered_and_justified(|ui| {
                ui.label("Loading GIF...");
            });
            return;
        }
        self.handle_wheel_zoom(ui.ctx());

        let (tex_id, next_delay, n) = {
            let anim = self.gif.as_mut().unwrap();
            let now = Instant::now();
            let dt = now.duration_since(anim.last_tick);
            anim.last_tick = now;
            anim.since_start += dt;
            let n = anim.frames.len();
            let mut guard = 0;
            while guard < n {
                let delay = anim.frames[anim.idx].0;
                if anim.since_start >= delay {
                    anim.since_start -= delay;
                    anim.idx = (anim.idx + 1) % n;
                    guard += 1;
                } else {
                    break;
                }
            }
            let ci = anim.frames[anim.idx].1.clone();
            let next = anim.frames[anim.idx].0;
            let tex = ui.ctx().load_texture(
                format!("gif-frame-{}", anim.idx),
                ci,
                TextureOptions::LINEAR,
            );
            let id = tex.id();
            anim.tex = Some(tex);
            (id, next, n)
        };
        ui.ctx().request_repaint_after(
            next_delay.clamp(Duration::from_millis(30), Duration::from_secs(1)),
        );

        let frame_size = self
            .gif
            .as_ref()
            .and_then(|a| a.tex.as_ref())
            .map(|t| t.size_vec2())
            .unwrap_or(Vec2::new(1.0, 1.0));
        let (w, h) = (frame_size.x as usize, frame_size.y as usize);
        let (disp, disp_scale) = self.fit_disp(ui, w, h);
        egui::TopBottomPanel::bottom("gif_status")
            .frame(
                egui::Frame::default()
                    .fill(Color32::from_rgb(241, 241, 245))
                    .inner_margin(egui::Margin::symmetric(12.0, 5.0)),
            )
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "GIF  {} frames   zoom {:.0}%",
                            n,
                            disp_scale * 100.0
                        ))
                        .color(Color32::from_gray(90)),
                    );
                });
            });
        egui::ScrollArea::both()
            .id_salt("single_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    let resp = ui.add(
                        egui::Image::new(egui::load::SizedTexture::new(tex_id, disp))
                            .sense(Sense::click()),
                    );
                    if resp.clicked() {
                        self.reset_gif();
                        self.view_image = None;
                    }
                });
            });
    }

    fn play_video(&mut self, ui: &mut egui::Ui, path: &Path) {
        let need_open = self
            .video
            .as_ref()
            .map(|v| v.path != path || (v.width == 0 && v.frame.is_none()))
            .unwrap_or(true);
        if need_open {
            if self.video_open_pending.as_deref() != Some(path) {
                dbg_info!("request video open {:?}", path);
                let _ = self.video_cmd_tx.send(VideoCmd::Open(path.to_path_buf()));
                self.video = Some(VideoUiState {
                    path: path.to_path_buf(),
                    width: 0,
                    height: 0,
                    duration_ms: 0.0,
                    fps: 30.0,
                    playing: false,
                    pos_ms: 0.0,
                    frame: None,
                    tex: None,
                    failed: None,
                });
                self.video_open_pending = Some(path.to_path_buf());
                self.video_scrub = None;
                ui.ctx().request_repaint();
            }
            ui.centered_and_justified(|ui| {
                ui.label("Loading video...");
            });
            return;
        }

        if let Some(err) = self.video.as_ref().and_then(|v| v.failed.clone()) {
            ui.centered_and_justified(|ui| {
                ui.label(format!("Failed to open video: {}", err));
            });
            return;
        }

        let frame = self.video.as_ref().and_then(|v| v.frame.clone());
        match frame {
            None => {
                ui.centered_and_justified(|ui| {
                    ui.label("Loading video...");
                });
            }
            Some(ci) => {
                egui::TopBottomPanel::bottom("video_controls")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::from_rgb(30, 30, 34))
                            .inner_margin(egui::Margin::symmetric(10.0, 6.0)),
                    )
                    .show_inside(ui, |ui| {
                        let (pos, dur, playing) = {
                            let v = self.video.as_ref().unwrap();
                            (v.pos_ms, v.duration_ms.max(1.0), v.playing)
                        };
                        let mut slider_val = self.video_scrub.unwrap_or(pos);
                        let row_w = ui.available_width();
                        let time_w = 80.0;
                        let slider_w = (row_w - 56.0 - time_w - 16.0).max(40.0);
                        ui.horizontal(|ui| {
                            let btn = ui.add_sized(
                                [56.0, 24.0],
                                egui::Button::new(if playing { "Pause" } else { "Play" }),
                            );
                            if btn.clicked() {
                                let v = self.video.as_mut().unwrap();
                                v.playing = !v.playing;
                                let _ = self.video_cmd_tx.send(if v.playing {
                                    VideoCmd::Play
                                } else {
                                    VideoCmd::Pause
                                });
                                ui.ctx().request_repaint();
                            }
                            let time = format!("{} / {}", format_ts(pos), format_ts(dur));
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(slider_w, 24.0), Sense::hover());
                            let resp = ui
                                .allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                                    ui.spacing_mut().slider_width = slider_w;
                                    ui.add(
                                        egui::Slider::new(&mut slider_val, 0.0..=dur)
                                            .show_value(false)
                                            .custom_formatter(|x, _| format_ts(x))
                                            .custom_parser(|s| s.parse().ok()),
                                    )
                                })
                                .inner;
                            if resp.dragged() {
                                self.video_scrub = Some(slider_val);
                            } else if resp.drag_stopped() {
                                self.video_scrub = None;
                                let _ = self.video_cmd_tx.send(VideoCmd::Seek(slider_val));
                                if let Some(v) = &mut self.video {
                                    v.pos_ms = slider_val;
                                }
                                ui.ctx().request_repaint();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.set_width(time_w);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(time)
                                                .size(11.0)
                                                .color(Color32::from_gray(110)),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                        });
                    });

                let (w, h) = (ci.size[0], ci.size[1]);
                let (disp, _disp_scale) = self.fit_disp(ui, w, h);
                let tex =
                    ui.ctx()
                        .load_texture(String::from("video-frame"), ci, TextureOptions::LINEAR);
                if let Some(v) = &mut self.video {
                    v.tex = Some(tex.clone());
                }
                egui::ScrollArea::both()
                    .id_salt("single_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.centered_and_justified(|ui| {
                            let resp = ui.add(
                                egui::Image::new(egui::load::SizedTexture::new(tex.id(), disp))
                                    .sense(Sense::click()),
                            );
                            if resp.clicked() {
                                self.reset_video();
                                self.view_image = None;
                            }
                        });
                    });
            }
        }
    }

    fn single_view(&mut self, ui: &mut egui::Ui, path: &Path) {
        if is_video_ext(path) {
            self.play_video(ui, path);
            return;
        }
        if is_gif(path) {
            self.play_gif(ui, path);
            return;
        }
        self.handle_wheel_zoom(ui.ctx());

        let needs_full = self
            .full
            .as_ref()
            .map(|(p, _, _)| p != path)
            .unwrap_or(true);
        if needs_full && !self.full_pending.contains(path) {
            self.full_pending.insert(path.to_path_buf());
            let _ = self.work_tx.send(Work::Full(path.to_path_buf()));
            ui.ctx().request_repaint();
        }
        let loaded = match &self.full {
            Some((p, t, d)) if p == path => Some((t.clone(), *d)),
            _ => None,
        };
        match loaded {
            Some((tex, (w, h))) => {
                let (disp, disp_scale) = self.fit_disp(ui, w, h);
                egui::TopBottomPanel::bottom("img_status")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::from_rgb(241, 241, 245))
                            .inner_margin(egui::Margin::symmetric(12.0, 5.0)),
                    )
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} x {}   zoom {:.0}%",
                                    w,
                                    h,
                                    disp_scale * 100.0
                                ))
                                .color(Color32::from_gray(90)),
                            );
                        });
                    });
                egui::ScrollArea::both()
                    .id_salt("single_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.centered_and_justified(|ui| {
                            let resp = ui.add(
                                egui::Image::new(egui::load::SizedTexture::new(tex.id(), disp))
                                    .sense(Sense::click()),
                            );
                            if resp.clicked() {
                                self.view_image = None;
                            }
                        });
                    });
            }
            None => {
                ui.centered_and_justified(|ui| {
                    ui.label("Loading...");
                });
            }
        }
    }

    fn detail_strip(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("strip")
            .frame(egui::Frame::default().fill(Color32::from_rgb(30, 30, 34)))
            .show(ctx, |ui| {
                ui.add_space(6.0);
                let files = self.view_files.clone();
                let mut request: Vec<PathBuf> = Vec::new();
                for f in &files {
                    if !self.thumbs.contains_key(f) && !self.thumb_pending.contains(f) {
                        request.push(f.clone());
                    }
                }
                self.request_thumbs(&request, ui.ctx());
                egui::ScrollArea::horizontal()
                    .id_salt("strip_scroll")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for f in &files {
                                let is_cur = self.view_image.as_ref() == Some(f);
                                let frame = egui::Frame::default().inner_margin(2.0).stroke(
                                    egui::Stroke::new(
                                        1.0_f32,
                                        if is_cur {
                                            Color32::from_rgb(66, 133, 244)
                                        } else {
                                            Color32::from_rgb(90, 90, 90)
                                        },
                                    ),
                                );
                                let fr = frame.show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        if let Some(t) = self.thumbs.get(f).cloned() {
                                            let (rect, _) = ui.allocate_exact_size(
                                                Vec2::new(100.0, 75.0),
                                                Sense::hover(),
                                            );
                                            ui.painter().rect_filled(
                                                rect,
                                                4.0,
                                                Color32::from_rgb(60, 60, 60),
                                            );
                                            let ts = t.size_vec2();
                                            if ts.x > 0.0 && ts.y > 0.0 {
                                                let scale =
                                                    (100.0 / ts.x).min(75.0 / ts.y).min(1.0);
                                                let disp = ts * scale;
                                                let r = egui::Rect::from_center_size(
                                                    rect.center(),
                                                    disp,
                                                );
                                                ui.painter().image(
                                                    t.id(),
                                                    r,
                                                    egui::Rect::from_min_max(
                                                        egui::pos2(0.0, 0.0),
                                                        egui::pos2(1.0, 1.0),
                                                    ),
                                                    Color32::WHITE,
                                                );
                                            }
                                        } else {
                                            let (rect, _) = ui.allocate_exact_size(
                                                Vec2::new(100.0, 75.0),
                                                Sense::hover(),
                                            );
                                            ui.painter().rect_filled(
                                                rect,
                                                4.0,
                                                Color32::from_rgb(70, 70, 70),
                                            );
                                        }
                                        let fname = f
                                            .file_name()
                                            .unwrap_or_default()
                                            .to_string_lossy()
                                            .to_string();
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(fname)
                                                    .color(Color32::WHITE)
                                                    .size(10.0),
                                            )
                                            .truncate(),
                                        );
                                    });
                                });
                                if fr.response.interact(Sense::click()).clicked() {
                                    self.view_image = Some(f.clone());
                                    self.zoom = 1.0;
                                }
                                ui.add_space(6.0);
                            }
                        });
                    });
                ui.add_space(6.0);
            });
    }
}

impl eframe::App for ImageBrowser {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker(ctx);
        self.poll_video(ctx);

        if self.view_image.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.reset_gif();
                self.reset_video();
                self.view_image = None;
            }
            if ctx.input(|i| i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) {
                self.zoom *= 1.25;
            }
            if ctx.input(|i| i.key_pressed(Key::Minus)) {
                self.zoom /= 1.25;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.next_image(1);
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                self.next_image(-1);
            }
        }

        self.top_global(ctx);

        let single = self.view_image.is_some();
        if single {
            self.detail_strip(ctx);
        } else {
            let w = (ctx.screen_rect().width() * 0.25).clamp(220.0, 420.0);
            egui::SidePanel::left("left")
                .resizable(true)
                .default_width(w)
                .frame(
                    egui::Frame::default()
                        .fill(Color32::WHITE)
                        .inner_margin(egui::Margin::symmetric(8.0, 6.0)),
                )
                .show(ctx, |ui| {
                    let total = ui.available_height();
                    let tree_h = total * 0.62;
                    egui::ScrollArea::vertical()
                        .id_salt("tree_scroll")
                        .auto_shrink([false, false])
                        .max_height(tree_h)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            self.folder_tree(ui);
                        });
                    ui.separator();
                    self.preview_panel(ui);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if single {
                if let Some(p) = self.view_image.clone() {
                    self.single_view(ui, &p);
                }
            } else {
                egui::TopBottomPanel::top("func")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::WHITE)
                            .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
                    )
                    .show_inside(ui, |ui| {
                        self.func_row(ui);
                    });
                egui::TopBottomPanel::top("path")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::WHITE)
                            .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
                    )
                    .show_inside(ui, |ui| {
                        self.path_bar(ui);
                    });
                egui::TopBottomPanel::bottom("footer")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::from_rgb(241, 241, 245))
                            .inner_margin(egui::Margin::symmetric(12.0, 5.0)),
                    )
                    .show_inside(ui, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("{} items", self.view_files.len()));
                        });
                    });
                self.thumbnail_grid(ui);
            }
        });
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let debug = args.iter().any(|a| a == "--debug");
    DEBUG_ENABLED.store(debug, Ordering::Relaxed);

    let start_dir = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.is_dir());

    dbg_info!("app start (debug={}), start_dir={:?}", debug, start_dir);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_title("rImageViewer"),
        ..Default::default()
    };
    eframe::run_native(
        "rImageViewer",
        options,
        Box::new(move |cc| {
            let mut app = ImageBrowser::new(cc);
            if let Some(p) = start_dir {
                app.current_dir = p;
                app.refresh_dir();
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_archive_parses_inner_path() {
        let (archive, inner) = split_archive(Path::new(r"C:\pics\a.zip!/sub/b.png")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "sub/b.png");
    }

    #[test]
    fn split_archive_accepts_archive_root() {
        let (archive, inner) = split_archive(Path::new(r"C:\pics\a.zip!/")).unwrap();
        assert_eq!(archive, PathBuf::from(r"C:\pics\a.zip"));
        assert_eq!(inner, "");
    }

    #[test]
    fn split_archive_rejects_plain_path() {
        assert!(split_archive(Path::new(r"C:\pics\b.png")).is_none());
    }

    #[test]
    fn archive_entry_path_joins_root_and_subdir() {
        let a = Path::new("a.zip");
        assert_eq!(
            archive_entry_path(a, "", "b.png"),
            PathBuf::from("a.zip!/b.png")
        );
        assert_eq!(
            archive_entry_path(a, "sub/", "c.png"),
            PathBuf::from("a.zip!/sub/c.png")
        );
    }

    #[test]
    fn hidden_or_system_matches_names() {
        assert!(hidden_or_system(Path::new(r"C:\x\desktop.ini")));
        assert!(hidden_or_system(Path::new(r"C:\x\.git")));
        assert!(hidden_or_system(Path::new(r"C:\x\$RECYCLE.BIN")));
        assert!(!hidden_or_system(Path::new(r"C:\x\photo.jpg")));
    }

    #[test]
    fn thumb_target_never_upscales() {
        assert_eq!(thumb_target(100, 50), (100, 50));
        assert_eq!(thumb_target(50, 100), (50, 100));
        assert_eq!(thumb_target(4000, 3000), (224, 168));
        assert_eq!(thumb_target(0, 10), (1, 1));
    }
}
