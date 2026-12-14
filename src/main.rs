use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};
use eframe::egui;
use egui::{Align2, Color32, FontId, Key, Sense, TextEdit, TextureHandle, TextureOptions, Vec2};

mod paths;
use paths::{archive_root_dir, is_archive_entry, is_archive_ext, split_archive};

mod model;
use model::{GifAnim, GridSize, SortType, Work, WorkResult};

mod media;
use media::video::{VideoCmd, VideoEvent, VideoUiState, format_ts, video_worker};
use media::{is_gif, is_media_ext, is_video_ext};

mod archive;
use archive::ArchiveService;

mod fs_scan;
use fs_scan::{
    ScanRequest, ScanResult, hidden_or_system, home_dir, name_key, sort_files, spawn_scan_worker,
};

mod decode;

mod thumbnail;
use thumbnail::{
    MAX_THUMB_CACHE, ThumbDb, db_path, should_skip_failed, spawn_preview_worker, spawn_workers,
};

mod ui;
use ui::tokens::{dark, light};

mod config;
use config::Settings;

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

struct Smoke {
    path: PathBuf,
    scale: f32,
    open_single: bool,
    open_archive: bool,
    opened: bool,
    scale_applied: bool,
    idle_frames: u32,
    requested: bool,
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
    icons: ui::theme::Icons,
    subdirs: HashMap<PathBuf, Vec<PathBuf>>,
    work_tx: XSender<Work>,
    work_rx: XReceiver<WorkResult>,
    prev_tx: XSender<(PathBuf, u64)>,
    prev_rx: XReceiver<WorkResult>,
    _db: Option<Arc<ThumbDb>>,
    thumb_pending: HashMap<PathBuf, u64>,
    thumb_failed: HashMap<PathBuf, (Instant, u64, u64)>,
    thumb_order: VecDeque<PathBuf>,
    full_pending: HashMap<PathBuf, u64>,
    full_failed: HashMap<PathBuf, Instant>,
    previews: HashMap<PathBuf, TextureHandle>,
    preview_pending: HashMap<PathBuf, u64>,
    gif: Option<GifAnim>,
    gif_path: Option<PathBuf>,
    gif_pending: HashMap<PathBuf, u64>,
    video: Option<VideoUiState>,
    video_open_pending: Option<PathBuf>,
    smoke: Option<Smoke>,
    video_scrub: Option<f64>,
    video_cmd_tx: XSender<VideoCmd>,
    video_ev_rx: XReceiver<VideoEvent>,
    video_seq: u64,
    next_request: u64,
    dir_gen: u64,
    scan_tx: XSender<ScanRequest>,
    scan_rx: XReceiver<ScanResult>,
    scanning: bool,
    preview_order: VecDeque<PathBuf>,
    toast: Option<(String, Instant)>,
    settings: Settings,
    pan: Vec2,
    rotation: u16,
    flip_h: bool,
    flip_v: bool,
    fullscreen: bool,
    slideshow_last: Option<Instant>,
    show_info: bool,
    strip_last_image: Option<PathBuf>,
}

impl ImageBrowser {
    fn new(cc: &eframe::CreationContext, settings: Settings) -> Self {
        let ctx = &cc.egui_ctx;
        ui::theme::install_fonts(ctx);
        ui::theme::install_theme(ctx);
        let icons = ui::theme::install_icons(ctx);

        let archive = ArchiveService::new();
        let (req_tx, req_rx) = unbounded();
        let (res_tx, res_rx) = unbounded();
        let db = ThumbDb::open(&db_path()).map(Arc::new);
        spawn_workers(req_rx, res_tx, 4, db.clone(), archive.clone());

        let (prev_tx, prev_rx) = unbounded();
        let (prev_res_tx, prev_res_rx) = unbounded();
        spawn_preview_worker(prev_rx, prev_res_tx, archive.clone());

        let (scan_tx, scan_req_rx) = unbounded();
        let (scan_res_tx, scan_res_rx) = unbounded();
        spawn_scan_worker(scan_req_rx, scan_res_tx, archive.clone());

        let (video_cmd_tx, video_cmd_rx) = unbounded();
        let (video_ev_tx, video_ev_rx) = unbounded();
        thread::Builder::new()
            .name("video-worker".into())
            .spawn(move || video_worker(video_cmd_rx, video_ev_tx))
            .ok();

        let home = home_dir();
        let mut pics = home.clone();
        pics.push("Pictures");
        let fallback = if pics.is_dir() { pics } else { home };
        let start = settings
            .last_dir
            .clone()
            .filter(|p| p.is_dir())
            .unwrap_or(fallback);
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
            sort_type: settings.sort_type,
            grid_size: settings.grid_size,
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
            thumb_pending: HashMap::new(),
            thumb_failed: HashMap::new(),
            thumb_order: VecDeque::new(),
            full_pending: HashMap::new(),
            full_failed: HashMap::new(),
            previews: HashMap::new(),
            preview_pending: HashMap::new(),
            gif: None,
            gif_path: None,
            gif_pending: HashMap::new(),
            video: None,
            video_open_pending: None,
            smoke: None,
            video_scrub: None,
            video_cmd_tx,
            video_ev_rx,
            video_seq: 0,
            next_request: 0,
            dir_gen: 0,
            scan_tx,
            scan_rx: scan_res_rx,
            scanning: false,
            preview_order: VecDeque::new(),
            toast: None,
            settings,
            pan: Vec2::ZERO,
            rotation: 0,
            flip_h: false,
            flip_v: false,
            fullscreen: false,
            slideshow_last: None,
            show_info: false,
            strip_last_image: None,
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

    fn sort_files(&mut self) {
        sort_files(&mut self.view_files, self.sort_type);
    }

    fn refresh_dir(&mut self) {
        self.dir_gen += 1;
        self.scanning = true;
        self.view_files.clear();
        self.view_dirs.clear();
        self.selected = None;
        self.full = None;
        self.full_pending.clear();
        self.full_failed.clear();
        self.preview_pending.clear();
        self.previews.clear();
        self.preview_order.clear();
        self.reset_gif();
        self.reset_video();
        let generation = self.dir_gen;
        let dir = self.current_dir.clone();
        let _ = self.scan_tx.send(ScanRequest {
            dir: dir.clone(),
            generation,
        });
        dbg_info!("scan request: dir={:?} generation={}", dir, generation);
    }

    fn refresh_all(&mut self) {
        self.subdirs_clear();
        self.thumbs.clear();
        self.thumb_order.clear();
        self.thumb_pending.clear();
        self.thumb_failed.clear();
        self.full = None;
        self.full_pending.clear();
        self.full_failed.clear();
        self.preview_pending.clear();
        self.previews.clear();
        self.preview_order.clear();
        self.rebuild_drives();
        self.refresh_dir();
    }

    fn navigate(&mut self, path: &Path) {
        if path == self.current_dir {
            return;
        }
        dbg_info!("navigate -> {:?}", path);
        self.current_dir = path.to_path_buf();
        self.settings.last_dir = Some(path.to_path_buf());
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
        v.sort_by_key(|a| name_key(a));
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

    fn next_id(&mut self) -> u64 {
        self.next_request += 1;
        self.next_request
    }

    fn thumb_stamp(path: &Path) -> (u64, u64) {
        let Ok(meta) = fs::metadata(path) else {
            return (0, 0);
        };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        (mtime, meta.len())
    }

    fn request_thumbs(&mut self, files: &[PathBuf], ctx: &egui::Context) {
        const MAX_OUT: usize = 24;
        let now = Instant::now();
        let generation = self.dir_gen;
        let mut sent = 0;
        for f in files {
            if self.thumb_pending.len() >= MAX_OUT {
                break;
            }
            if self.thumbs.contains_key(f) || self.thumb_pending.contains_key(f) {
                continue;
            }
            let (mtime, size) = Self::thumb_stamp(f);
            if should_skip_failed(&self.thumb_failed, f, (mtime, size), now) {
                continue;
            }
            let id = self.next_id();
            self.thumb_pending.insert(f.clone(), id);
            let _ = self.work_tx.send(Work::Thumb {
                path: f.clone(),
                request_id: id,
                generation,
            });
            sent += 1;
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
            WorkResult::Thumb {
                path,
                request_id,
                generation,
                img,
            } => {
                let current = self.thumb_pending.get(&path) == Some(&request_id);
                if current {
                    self.thumb_pending.remove(&path);
                }
                if generation != self.dir_gen || !current {
                    return;
                }
                match img {
                    Ok(ci) => {
                        self.thumb_failed.remove(&path);
                        if self.parent_is_current(&path) && !self.thumbs.contains_key(&path) {
                            if self.thumbs.len() >= MAX_THUMB_CACHE
                                && let Some(old) = self.thumb_order.pop_front()
                            {
                                self.thumbs.remove(&old);
                            }
                            let tex = ctx.load_texture(
                                format!("thumb:{}", path.to_string_lossy()),
                                ci,
                                TextureOptions::LINEAR,
                            );
                            self.thumbs.insert(path.clone(), tex);
                            self.thumb_order.push_back(path);
                            ctx.request_repaint();
                        }
                    }
                    Err(_) => {
                        let (mtime, size) = Self::thumb_stamp(&path);
                        self.thumb_failed
                            .insert(path, (Instant::now(), mtime, size));
                    }
                }
            }
            WorkResult::Full {
                path,
                request_id,
                img,
                w,
                h,
            } => {
                let current = self.full_pending.get(&path) == Some(&request_id);
                if current {
                    self.full_pending.remove(&path);
                }
                if !current || self.view_image.as_deref() != Some(path.as_path()) {
                    return;
                }
                match img {
                    Ok(ci) => {
                        let tex = ctx.load_texture(
                            format!("full:{}", path.to_string_lossy()),
                            ci,
                            TextureOptions::LINEAR,
                        );
                        self.full = Some((path, tex, (w, h)));
                        ctx.request_repaint();
                    }
                    Err(e) => {
                        self.full = None;
                        self.full_failed.insert(path, Instant::now());
                        self.toast = Some((e.message().to_string(), Instant::now()));
                    }
                }
            }
            WorkResult::Preview {
                path,
                request_id,
                img,
            } => {
                let current = self.preview_pending.get(&path) == Some(&request_id);
                if current {
                    self.preview_pending.remove(&path);
                }
                if !current {
                    return;
                }
                if let Ok(ci) = img {
                    if self.previews.len() >= 16
                        && let Some(old) = self.preview_order.pop_front()
                    {
                        self.previews.remove(&old);
                    }
                    let tex = ctx.load_texture(
                        format!("prev:{}", path.to_string_lossy()),
                        ci,
                        TextureOptions::LINEAR,
                    );
                    self.previews.insert(path.clone(), tex);
                    self.preview_order.push_back(path);
                    ctx.request_repaint();
                }
            }
            WorkResult::Gif {
                path,
                request_id,
                frames,
            } => {
                let current = self.gif_pending.get(&path) == Some(&request_id);
                if current {
                    self.gif_pending.remove(&path);
                }
                if !current || self.view_image.as_deref() != Some(path.as_path()) {
                    return;
                }
                match frames {
                    Ok(frames) => {
                        self.gif_path = Some(path);
                        self.gif = Some(GifAnim {
                            frames,
                            idx: 0,
                            since_start: Duration::ZERO,
                            last_tick: Instant::now(),
                            tex: None,
                            drawn_idx: None,
                        });
                        ctx.request_repaint();
                    }
                    Err(e) => {
                        self.gif = None;
                        self.gif_path = None;
                        self.toast = Some((e.message().to_string(), Instant::now()));
                    }
                }
            }
        }
    }

    fn reset_gif(&mut self) {
        self.gif = None;
        self.gif_path = None;
        self.gif_pending.clear();
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        while let Ok(sr) = self.scan_rx.try_recv() {
            if sr.generation == self.dir_gen && sr.dir == self.current_dir {
                self.scanning = false;
                self.view_dirs = sr.dirs;
                self.view_files = sr.files;
                for d in &self.view_dirs {
                    self.view_files.push(d.clone());
                }
                self.sort_files();
                if let Some(sel) = &self.selected
                    && !self.view_files.contains(sel)
                {
                    self.selected = None;
                }
                dbg_info!(
                    "scan result: dir={:?} files={} dirs={}",
                    sr.dir,
                    self.view_files.len(),
                    self.view_dirs.len()
                );
                if let Some((false, open_archive, open_single)) = self
                    .smoke
                    .as_ref()
                    .map(|s| (s.opened, s.open_archive, s.open_single))
                {
                    if let Some(smoke) = &mut self.smoke {
                        smoke.opened = true;
                    }
                    if open_archive {
                        if let Some(archive) = self
                            .view_files
                            .iter()
                            .find(|p| is_archive_ext(p) && !is_archive_entry(p))
                            .cloned()
                        {
                            self.enter_archive(&archive);
                        }
                    } else if open_single
                        && let Some(p) = self
                            .view_files
                            .iter()
                            .find(|p| !self.view_dirs.contains(*p) && is_media_ext(p))
                            .cloned()
                    {
                        self.view_image = Some(p);
                    }
                }
                ctx.request_repaint();
            }
        }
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
        if self.scanning
            || !self.thumb_pending.is_empty()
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
                    seq,
                    w,
                    h,
                    duration_ms,
                    fps,
                } => {
                    if seq != self.video_seq {
                        continue;
                    }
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
                VideoEvent::Frame { seq, img, pos_ms } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.frame = Some(img);
                        v.pos_ms = pos_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::End { seq } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.playing = false;
                        v.pos_ms = v.duration_ms;
                    }
                    ctx.request_repaint();
                }
                VideoEvent::Error { seq, msg } => {
                    if seq != self.video_seq {
                        continue;
                    }
                    if let Some(v) = &mut self.video {
                        v.failed = Some(msg);
                        v.playing = false;
                    }
                    ctx.request_repaint();
                }
            }
        }
        if let Some(v) = &mut self.video
            && (v.duration_ms > 0.0 || v.failed.is_some())
        {
            self.video_open_pending = None;
        }
    }

    fn reset_video(&mut self) {
        let _ = self.video_cmd_tx.send(VideoCmd::Close);
        self.video = None;
        self.video_open_pending = None;
        self.video_seq = 0;
    }

    fn maybe_smoke(&mut self, ctx: &egui::Context) {
        let pending = self.scanning
            || !self.thumb_pending.is_empty()
            || !self.preview_pending.is_empty()
            || !self.full_pending.is_empty()
            || !self.gif_pending.is_empty()
            || self.video_open_pending.is_some();
        let Some(smoke) = &mut self.smoke else {
            return;
        };
        if !smoke.scale_applied {
            ctx.set_zoom_factor(smoke.scale);
            smoke.scale_applied = true;
        }
        if pending {
            smoke.idle_frames = 0;
            ctx.request_repaint();
            return;
        }
        if smoke.idle_frames < 3 {
            smoke.idle_frames += 1;
            ctx.request_repaint();
            return;
        }
        if smoke.requested {
            return;
        }
        smoke.requested = true;
        let path = smoke.path.clone();
        let ctx2 = ctx.clone();
        ctx.request_screenshot(move |image| {
            let (w, h) = (image.width(), image.height());
            let rgba: Vec<u8> = image
                .pixels()
                .iter()
                .flat_map(|c| c.to_srgba_unmultiplied())
                .collect();
            let _ = image::save_buffer(
                &path,
                &rgba,
                w as u32,
                h as u32,
                image::ExtendedColorType::Rgba8,
            );
            ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
            ctx2.request_repaint();
        });
        ctx.request_repaint();
    }

    fn open_viewer(&mut self, p: PathBuf) {
        self.view_image = Some(p.clone());
        self.selected = Some(p);
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.rotation = 0;
        self.flip_h = false;
        self.flip_v = false;
    }

    fn next_image(&mut self, delta: isize) {
        let media: Vec<PathBuf> = self
            .view_files
            .iter()
            .filter(|f| !self.view_dirs.contains(*f) && is_media_ext(f))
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
        self.open_viewer(media[ni].clone());
    }

    fn icon_button(&self, ui: &mut egui::Ui, name: &str, tip: &str) -> bool {
        ui::widgets::icon_button(ui, &self.icons, name, tip)
    }

    fn top_global(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("global")
            .frame(
                egui::Frame::default()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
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
                light::ACCENT_TEXT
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

    fn path_components(&self) -> Vec<PathBuf> {
        crate::paths::path_components(&self.current_dir)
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
                self.settings.grid_size = self.grid_size;
            }
            for (label, gs) in [
                ("SM", GridSize::Small),
                ("MD", GridSize::Middle),
                ("LG", GridSize::Large),
            ] {
                let sel = self.grid_size == gs;
                if ui.selectable_label(sel, label).clicked() {
                    self.grid_size = gs;
                    self.settings.grid_size = gs;
                }
            }
            if self.icon_button(ui, "ic_zoom_in", "Larger tiles") {
                self.grid_size = self.grid_size.step(1);
                self.settings.grid_size = self.grid_size;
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
                        self.settings.sort_type = t;
                        self.sort_files();
                        ui.close();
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
                    light::ACCENT_TEXT
                } else {
                    Color32::from_rgb(90, 90, 100)
                });
                if ui
                    .add(egui::Button::selectable(is_sel, text))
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
            .corner_radius(10)
            .inner_margin(egui::Margin::same(8))
            .stroke(egui::Stroke::new(
                1.0_f32,
                if selected {
                    light::ACCENT
                } else {
                    light::BORDER
                },
            ))
            .fill(Color32::WHITE)
            .shadow(egui::epaint::Shadow {
                offset: [0, 1],
                blur: 4,
                spread: 0,
                color: Color32::from_black_alpha(18),
            });
        let fr = frame.show(ui, |ui| {
            ui.set_width(tw);
            ui.vertical(|ui| {
                let (img_rect, _) = ui.allocate_exact_size(Vec2::new(tw, img_h), Sense::hover());
                ui.painter().rect_filled(img_rect, 8.0, light::SURFACE_2);
                let ext = f
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_uppercase();
                let short_ext: String = ext.chars().take(4).collect();
                if is_dir {
                    if let Some(icon) = self.icons.texture("ic_folder") {
                        let tex_id = icon.tex.id();
                        let ts = icon.size;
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
                    let ts = t.resolution_vec2();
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
                } else if self.thumb_failed.contains_key(f) {
                    ui.painter().text(
                        img_rect.center(),
                        Align2::CENTER_CENTER,
                        "Failed",
                        FontId::proportional(12.0),
                        light::DANGER,
                    );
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
                egui::StrokeKind::Inside,
            );
        }
        if resp.double_clicked() {
            self.selected = Some(f.clone());
            if self.view_dirs.contains(f) {
                self.navigate(f);
            } else if is_archive_ext(f) {
                self.enter_archive(f);
            } else if is_media_ext(f) {
                self.open_viewer(f.clone());
            }
        } else if resp.clicked() {
            self.selected = Some(f.clone());
        }
    }

    fn thumbnail_grid(&mut self, ui: &mut egui::Ui) {
        if self.scanning {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label("Loading...");
            });
            return;
        }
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
            .inner_margin(egui::Margin::symmetric(14, 14))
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
        let ts = tex.resolution_vec2();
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
                egui::Stroke::new(1.0_f32, light::BORDER),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink(8.0);
            painter.rect_filled(inner, 7.0, light::SURFACE_2);
            let icon_name = if is_dir_sel {
                "ic_folder"
            } else {
                "ic_file_image"
            };
            if let Some(icon) = self.icons.texture(icon_name) {
                let ts = icon.size;
                if ts.y > 0.0 {
                    let scale = 52.0 / ts.y;
                    let disp = ts * scale;
                    let r = egui::Rect::from_center_size(inner.center(), disp);
                    painter.image(
                        icon.tex.id(),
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
                egui::Stroke::new(1.0_f32, light::BORDER),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink(8.0);
            painter.rect_filled(inner, 7.0, light::SURFACE_2);
            if let Some(t) = tex_opt {
                self.draw_fitted_in(ui, &t, inner);
            } else if let Some(t) = thumb {
                self.draw_fitted_in(ui, &t, inner);
            } else {
                if !self.preview_pending.contains_key(&sel) {
                    let id = self.next_id();
                    self.preview_pending.insert(sel.clone(), id);
                    let _ = self.prev_tx.send((sel.clone(), id));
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
        if need_open && self.video_open_pending.as_deref() != Some(sel.as_path()) {
            let seq = self.next_id();
            self.video_seq = seq;
            let _ = self.video_cmd_tx.send(VideoCmd::Open {
                path: sel.clone(),
                seq,
            });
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
            egui::Stroke::new(1.0_f32, light::BORDER),
            egui::StrokeKind::Inside,
        );
        let inner = rect.shrink(8.0);
        painter.rect_filled(inner, 7.0, light::SURFACE_2);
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
            if let Some(v) = &self.video
                && !v.playing
            {
                self.paint_play_icon(ui, inner.center(), 22.0);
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
            self.open_viewer(sel.clone());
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
                .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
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
            let d = i.smooth_scroll_delta.y;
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
            if !self.gif_pending.contains_key(path) {
                let id = self.next_id();
                self.gif_pending.insert(path.to_path_buf(), id);
                dbg_info!("request gif decode {:?}", path);
                let _ = self.work_tx.send(Work::Gif {
                    path: path.to_path_buf(),
                    request_id: id,
                });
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
            let idx = anim.idx;
            let id = if let Some(tex) = &mut anim.tex {
                if anim.drawn_idx != Some(idx) {
                    tex.set(ci, TextureOptions::LINEAR);
                    anim.drawn_idx = Some(idx);
                }
                tex.id()
            } else {
                let tex = ui
                    .ctx()
                    .load_texture("gif-frame", ci, TextureOptions::LINEAR);
                let id = tex.id();
                anim.tex = Some(tex);
                anim.drawn_idx = Some(idx);
                id
            };
            (id, next, n)
        };
        ui.ctx().request_repaint_after(
            next_delay.clamp(Duration::from_millis(30), Duration::from_secs(1)),
        );

        let frame_size = self
            .gif
            .as_ref()
            .and_then(|a| a.tex.as_ref())
            .map(|t| t.resolution_vec2())
            .unwrap_or(Vec2::new(1.0, 1.0));
        let (w, h) = (frame_size.x as usize, frame_size.y as usize);
        let (disp, disp_scale) = self.fit_disp(ui, w, h);
        egui::Panel::bottom("gif_status")
            .frame(
                egui::Frame::default()
                    .fill(light::SURFACE_2)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| {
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
                let seq = self.next_id();
                self.video_seq = seq;
                let _ = self.video_cmd_tx.send(VideoCmd::Open {
                    path: path.to_path_buf(),
                    seq,
                });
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
                egui::Panel::bottom("video_controls")
                    .frame(
                        egui::Frame::default()
                            .fill(dark::PANEL)
                            .inner_margin(egui::Margin::symmetric(10, 6)),
                    )
                    .show(ui, |ui| {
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
                                .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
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

                let (w, h) = (ci.width(), ci.height());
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

    fn media_files(&self) -> Vec<PathBuf> {
        self.view_files
            .iter()
            .filter(|f| !self.view_dirs.contains(*f) && is_media_ext(f))
            .cloned()
            .collect()
    }

    fn viewer_index(&self, path: &Path) -> (usize, usize) {
        let media = self.media_files();
        let idx = media.iter().position(|p| p == path).unwrap_or(0);
        (idx, media.len())
    }

    fn close_viewer(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            self.fullscreen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        self.reset_gif();
        self.reset_video();
        self.view_image = None;
        self.slideshow_last = None;
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
    }

    fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.fullscreen = !self.fullscreen;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
    }

    fn dark_button(ui: &mut egui::Ui, text: &str, tip: &str) -> egui::Response {
        ui.add(
            egui::Button::new(egui::RichText::new(text).color(dark::TEXT).size(12.0))
                .fill(dark::PANEL_2)
                .stroke(egui::Stroke::new(1.0, dark::BORDER))
                .corner_radius(8),
        )
        .on_hover_text(tip)
    }

    fn viewer_controls(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        w: usize,
        h: usize,
        zoom_pct: f32,
    ) {
        let (idx, total) = self.viewer_index(path);
        let fname = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let slideshow = self.slideshow_last.is_some();
        let bottom_offset = if self.settings.filmstrip {
            -156.0
        } else {
            -24.0
        };
        egui::Area::new(egui::Id::unique("viewer_controls"))
            .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, bottom_offset))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if Self::dark_button(ui, "<", "上一张 (←)").clicked() {
                                self.next_image(-1);
                            }
                            if Self::dark_button(ui, ">", "下一张 (→)").clicked() {
                                self.next_image(1);
                            }
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(fname)
                                        .color(dark::TEXT)
                                        .size(14.0)
                                        .strong(),
                                )
                                .truncate(),
                            );
                            ui.label(
                                egui::RichText::new(format!("{} / {}", idx + 1, total))
                                    .color(dark::TEXT_2)
                                    .size(12.0),
                            );
                            ui.label(
                                egui::RichText::new(format!("{} × {}", w, h))
                                    .color(dark::TEXT_2)
                                    .size(12.0),
                            );
                            ui.separator();
                            if Self::dark_button(ui, "−", "缩小 (-)").clicked() {
                                self.zoom /= 1.25;
                            }
                            ui.label(
                                egui::RichText::new(format!("{:.0}%", zoom_pct * 100.0))
                                    .color(dark::TEXT)
                                    .size(12.0),
                            );
                            if Self::dark_button(ui, "+", "放大 (+)").clicked() {
                                self.zoom *= 1.25;
                            }
                            if Self::dark_button(ui, "适应", "适应窗口 (0)").clicked() {
                                self.zoom = 1.0;
                                self.pan = Vec2::ZERO;
                            }
                            if Self::dark_button(ui, "1:1", "原始像素 (1)").clicked() {
                                self.zoom = 1.0 / self.last_fit.max(0.001);
                                self.pan = Vec2::ZERO;
                            }
                            if Self::dark_button(ui, "旋转", "顺时针旋转 (R)").clicked() {
                                self.rotation = (self.rotation + 1) % 4;
                            }
                            if Self::dark_button(ui, "翻转", "水平翻转 (H)").clicked() {
                                self.flip_h = !self.flip_h;
                            }
                            if Self::dark_button(
                                ui,
                                if slideshow { "暂停" } else { "幻灯片" },
                                "幻灯片 (空格)",
                            )
                            .clicked()
                            {
                                self.slideshow_last = if slideshow {
                                    None
                                } else {
                                    Some(Instant::now())
                                };
                            }
                            if Self::dark_button(ui, "信息", "EXIF / 文件信息 (I)").clicked()
                            {
                                self.show_info = !self.show_info;
                            }
                            if Self::dark_button(ui, "关闭", "关闭 (Esc)").clicked() {
                                self.close_viewer(ctx);
                            }
                        });
                    });
            });
    }

    fn viewer_info(&mut self, ctx: &egui::Context, path: &Path) {
        let meta = image::image_dimensions(path).ok();
        let size = fs::metadata(path).ok().map(|m| m.len());
        let exif_text = crate::decode::exif_summary(path);
        egui::Area::new(egui::Id::unique("viewer_info"))
            .anchor(Align2::LEFT_TOP, egui::vec2(20.0, 20.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(
                                path.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string(),
                            )
                            .color(dark::TEXT)
                            .strong(),
                        );
                        if let Some((w, h)) = meta {
                            ui.label(
                                egui::RichText::new(format!("{} × {} px", w, h))
                                    .color(dark::TEXT_2)
                                    .size(12.0),
                            );
                        }
                        if let Some(sz) = size {
                            ui.label(
                                egui::RichText::new(format!("{:.1} KB", sz as f64 / 1024.0))
                                    .color(dark::TEXT_2)
                                    .size(12.0),
                            );
                        }
                        if let Some(exif) = exif_text {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new(exif).color(dark::TEXT_2).size(12.0));
                        }
                    });
            });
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

        let needs_full = self
            .full
            .as_ref()
            .map(|(p, _, _)| p != path)
            .unwrap_or(true);
        if needs_full
            && !self.full_pending.contains_key(path)
            && !self.full_failed.contains_key(path)
        {
            let id = self.next_id();
            self.full_pending.insert(path.to_path_buf(), id);
            let _ = self.work_tx.send(Work::Full {
                path: path.to_path_buf(),
                request_id: id,
            });
            ui.ctx().request_repaint();
        }

        let ctx = ui.ctx().clone();
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        let painter = ui.painter_at(avail);
        painter.rect_filled(avail, 0.0, dark::CANVAS);

        if resp.hovered() {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let factor = (scroll * 0.0025).exp();
                let old_zoom = self.zoom;
                let new_zoom = (old_zoom * factor).clamp(0.05, 64.0);
                if (new_zoom - old_zoom).abs() > f32::EPSILON {
                    let anchor = ctx
                        .input(|i| i.pointer.hover_pos())
                        .unwrap_or(avail.center());
                    let center = avail.center() + self.pan;
                    let rel = anchor - center;
                    let ratio = new_zoom / old_zoom;
                    self.pan += rel * (1.0 - ratio);
                    self.zoom = new_zoom;
                }
            }
        }
        if resp.dragged() {
            self.pan += resp.drag_delta();
        }
        if resp.double_clicked() {
            if (self.zoom - 1.0).abs() < 0.01 && self.pan.length_sq() < 1.0 {
                self.zoom = 1.0 / self.last_fit.max(0.001);
            } else {
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
            }
            self.pan = Vec2::ZERO;
        }

        let loaded = match &self.full {
            Some((p, t, d)) if p == path => Some((t.clone(), *d)),
            _ => None,
        };
        if let Some((tex, (w, h))) = loaded {
            let rot_swap = self.rotation % 2 == 1;
            let (ew, eh) = if rot_swap {
                (h as f32, w as f32)
            } else {
                (w as f32, h as f32)
            };
            let pad = 24.0;
            let base = ((avail.width() - pad * 2.0) / ew)
                .min((avail.height() - pad * 2.0) / eh)
                .clamp(0.001, 1.0);
            self.last_fit = base;
            let scale = (base * self.zoom).max(0.001);
            let rw = ew * scale;
            let rh = eh * scale;
            let max_x = ((rw - avail.width()) / 2.0).max(0.0);
            let max_y = ((rh - avail.height()) / 2.0).max(0.0);
            self.pan.x = self.pan.x.clamp(-max_x, max_x);
            self.pan.y = self.pan.y.clamp(-max_y, max_y);
            let center = avail.center() + self.pan;
            let size = Vec2::new(w as f32 * scale, h as f32 * scale);
            let img_rect = egui::Rect::from_center_size(center, size);
            let uv = if self.flip_h || self.flip_v {
                egui::Rect::from_min_max(
                    egui::pos2(
                        if self.flip_h { 1.0 } else { 0.0 },
                        if self.flip_v { 1.0 } else { 0.0 },
                    ),
                    egui::pos2(
                        if self.flip_h { 0.0 } else { 1.0 },
                        if self.flip_v { 0.0 } else { 1.0 },
                    ),
                )
            } else {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
            };
            let angle = self.rotation as f32 * std::f32::consts::FRAC_PI_2;
            egui::Image::new(egui::load::SizedTexture::new(tex.id(), size))
                .uv(uv)
                .rotate(angle, Vec2::splat(0.5))
                .paint_at(ui, img_rect);
            self.viewer_controls(&ctx, path, w, h, base * self.zoom);
        } else if self.full_failed.contains_key(path) {
            painter.text(
                avail.center(),
                Align2::CENTER_CENTER,
                "无法解码这张图片",
                FontId::proportional(15.0),
                dark::TEXT_2,
            );
            self.viewer_controls(&ctx, path, 0, 0, 1.0);
        } else {
            painter.text(
                avail.center(),
                Align2::CENTER_CENTER,
                "正在加载…",
                FontId::proportional(15.0),
                dark::TEXT_2,
            );
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if self.show_info {
            self.viewer_info(&ctx, path);
        }
    }

    fn detail_strip(&mut self, ui: &mut egui::Ui) {
        let files = self.media_files();
        egui::Panel::bottom("strip")
            .frame(egui::Frame::default().fill(dark::PANEL))
            .show(ui, |ui| {
                ui.add_space(6.0);
                let cell_w = 108.0;
                let cell_h = 96.0;
                let cur_idx = self
                    .view_image
                    .as_ref()
                    .and_then(|p| files.iter().position(|f| f == p))
                    .unwrap_or(0);
                let viewport_w = ui.available_width();
                let mut area = egui::ScrollArea::horizontal()
                    .id_salt("strip_scroll")
                    .auto_shrink([false, false]);
                if self.strip_last_image.as_ref() != self.view_image.as_ref() {
                    let off = (cur_idx as f32 * cell_w - viewport_w / 2.0 + cell_w / 2.0).max(0.0);
                    area = area.horizontal_scroll_offset(off);
                    self.strip_last_image = self.view_image.clone();
                }
                area.show_viewport(ui, |ui, viewport| {
                    if files.is_empty() {
                        return;
                    }
                    let total_w = files.len() as f32 * cell_w;
                    let (full_rect, _) =
                        ui.allocate_exact_size(Vec2::new(total_w, cell_h), Sense::hover());
                    let start = ((viewport.min.x / cell_w).floor() as isize).max(0) as usize;
                    let end = (((viewport.max.x / cell_w).ceil() as usize) + 1).min(files.len());
                    let vis: Vec<PathBuf> = files[start..end].to_vec();
                    self.request_thumbs(&vis, ui.ctx());
                    for (i, f) in files.iter().enumerate().take(end).skip(start) {
                        let rect = egui::Rect::from_min_size(
                            full_rect.min + egui::vec2(i as f32 * cell_w, 0.0),
                            Vec2::new(cell_w - 6.0, cell_h),
                        );
                        let is_cur = self.view_image.as_ref() == Some(f);
                        let resp = ui.interact(
                            rect,
                            ui.scope_id().with(("strip_item", i)),
                            Sense::click(),
                        );
                        let painter = ui.painter();
                        painter.rect_filled(rect, 6.0, dark::PANEL_2);
                        let img_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(4.0, 4.0),
                            Vec2::new(rect.width() - 8.0, 68.0),
                        );
                        if let Some(t) = self.thumbs.get(f).cloned() {
                            let ts = t.resolution_vec2();
                            if ts.x > 0.0 && ts.y > 0.0 {
                                let scale = (img_rect.width() / ts.x)
                                    .min(img_rect.height() / ts.y)
                                    .min(1.0);
                                let disp = ts * scale;
                                let r = egui::Rect::from_center_size(img_rect.center(), disp);
                                painter.image(
                                    t.id(),
                                    r,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                        } else if self.thumb_failed.contains_key(f) {
                            painter.text(
                                img_rect.center(),
                                Align2::CENTER_CENTER,
                                "失败",
                                FontId::proportional(11.0),
                                dark::TEXT_MUTED,
                            );
                        }
                        let fname = f
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        let short: String = if fname.chars().count() > 14 {
                            format!("{}...", fname.chars().take(11).collect::<String>())
                        } else {
                            fname
                        };
                        painter.text(
                            egui::pos2(rect.center().x, rect.bottom() - 5.0),
                            Align2::CENTER_BOTTOM,
                            short,
                            FontId::proportional(10.0),
                            dark::TEXT_2,
                        );
                        if is_cur {
                            painter.rect_stroke(
                                rect,
                                6.0,
                                egui::Stroke::new(2.0, light::ACCENT),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if resp.clicked() {
                            self.open_viewer(f.clone());
                        }
                    }
                });
                ui.add_space(6.0);
            });
    }
}

impl Drop for ImageBrowser {
    fn drop(&mut self) {
        config::save(&self.settings);
    }
}

impl eframe::App for ImageBrowser {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let win = ctx.content_rect();
        if self.smoke.is_none() {
            self.settings.window = Some([win.width(), win.height()]);
        }
        self.poll_worker(&ctx);
        self.poll_video(&ctx);

        // Drag & drop files / folders into the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for p in dropped {
            if p.is_dir() {
                self.navigate(&p);
            } else if p.is_file() {
                if let Some(parent) = p.parent()
                    && parent != self.current_dir
                {
                    self.navigate(parent);
                }
                if is_media_ext(&p) {
                    self.open_viewer(p);
                } else if is_archive_ext(&p) {
                    self.enter_archive(&p);
                }
            }
        }

        let single = self.view_image.is_some();
        if single {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if self.fullscreen {
                    self.toggle_fullscreen(&ctx);
                } else {
                    self.close_viewer(&ctx);
                }
            }
            if ctx.input(|i| i.key_pressed(Key::F11) || i.key_pressed(Key::F)) {
                self.toggle_fullscreen(&ctx);
            }
            if ctx.input(|i| i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) {
                self.zoom *= 1.25;
            }
            if ctx.input(|i| i.key_pressed(Key::Minus)) {
                self.zoom /= 1.25;
            }
            if ctx.input(|i| i.key_pressed(Key::Num0)) {
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
            }
            if ctx.input(|i| i.key_pressed(Key::Num1)) {
                self.zoom = 1.0 / self.last_fit.max(0.001);
                self.pan = Vec2::ZERO;
            }
            if ctx.input(|i| i.key_pressed(Key::R)) {
                self.rotation = (self.rotation + 1) % 4;
            }
            if ctx.input(|i| i.key_pressed(Key::H)) {
                self.flip_h = !self.flip_h;
            }
            if ctx.input(|i| i.key_pressed(Key::V)) {
                self.flip_v = !self.flip_v;
            }
            if ctx.input(|i| i.key_pressed(Key::T)) {
                self.settings.filmstrip = !self.settings.filmstrip;
            }
            if ctx.input(|i| i.key_pressed(Key::I)) {
                self.show_info = !self.show_info;
            }
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                self.slideshow_last = if self.slideshow_last.is_some() {
                    None
                } else {
                    Some(Instant::now())
                };
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.next_image(1);
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                self.next_image(-1);
            }
            if let Some(last) = self.slideshow_last {
                let interval = Duration::from_millis(self.settings.slide_interval_ms.max(500));
                let now = Instant::now();
                if now.duration_since(last) >= interval {
                    self.next_image(1);
                    self.slideshow_last = Some(now);
                } else {
                    ctx.request_repaint_after(interval.saturating_sub(now.duration_since(last)));
                }
            }
        }

        if !single {
            self.top_global(ui);
        }

        if single {
            if self.settings.filmstrip {
                self.detail_strip(ui);
            }
        } else {
            let w = (ui.ctx().content_rect().width() * 0.25).clamp(220.0, 420.0);
            egui::Panel::left("left")
                .resizable(true)
                .default_size(w)
                .frame(
                    egui::Frame::default()
                        .fill(Color32::WHITE)
                        .inner_margin(egui::Margin::symmetric(8, 6)),
                )
                .show(ui, |ui| {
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

        egui::CentralPanel::default().show(ui, |ui| {
            if single {
                if let Some(p) = self.view_image.clone() {
                    self.single_view(ui, &p);
                }
            } else {
                egui::Panel::top("func")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::WHITE)
                            .inner_margin(egui::Margin::symmetric(12, 6)),
                    )
                    .show(ui, |ui| {
                        self.func_row(ui);
                    });
                egui::Panel::top("path")
                    .frame(
                        egui::Frame::default()
                            .fill(Color32::WHITE)
                            .inner_margin(egui::Margin::symmetric(12, 6)),
                    )
                    .show(ui, |ui| {
                        self.path_bar(ui);
                    });
                egui::Panel::bottom("footer")
                    .frame(
                        egui::Frame::default()
                            .fill(light::SURFACE_2)
                            .inner_margin(egui::Margin::symmetric(12, 5)),
                    )
                    .show(ui, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("{} items", self.view_files.len()));
                        });
                    });
                self.thumbnail_grid(ui);
            }
        });
        if let Some((msg, when)) = self.toast.clone() {
            if when.elapsed() < Duration::from_secs(3) {
                egui::Area::new(egui::Id::unique("toast"))
                    .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -40.0))
                    .order(egui::Order::Foreground)
                    .show(&ctx, |ui| {
                        egui::Frame::default()
                            .fill(dark::PANEL)
                            .corner_radius(10)
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(msg).color(dark::TEXT).size(12.0));
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                self.toast = None;
            }
        }
        self.maybe_smoke(&ctx);
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let debug = args.iter().any(|a| a == "--debug");
    DEBUG_ENABLED.store(debug, Ordering::Relaxed);

    let mut start_path: Option<PathBuf> = None;
    let mut smoke_out: Option<PathBuf> = None;
    let mut smoke_scale = 1.0_f32;
    let mut smoke_single = false;
    let mut smoke_archive = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--debug" => {}
            "--smoke-screenshot" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_out = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            "--smoke-scale" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_scale = v.parse().unwrap_or(1.0);
                    i += 1;
                }
            }
            "--smoke-single" => smoke_single = true,
            "--smoke-archive" => smoke_archive = true,
            a if !a.starts_with('-') => start_path = Some(PathBuf::from(a)),
            _ => {}
        }
        i += 1;
    }
    let start_dir = start_path.as_ref().filter(|p| p.is_dir()).cloned();
    let start_file = start_path.as_ref().filter(|p| p.is_file()).cloned();

    dbg_info!(
        "app start (debug={}), start_dir={:?}, start_file={:?}",
        debug,
        start_dir,
        start_file
    );

    let settings = config::load();
    let default_size = settings
        .window
        .map(config::clamp_window_size)
        .unwrap_or([1280.0, 820.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(if smoke_out.is_some() {
                [1280.0 * smoke_scale, 820.0 * smoke_scale]
            } else {
                default_size
            })
            .with_title("rImageViewer"),
        ..Default::default()
    };
    eframe::run_native(
        "rImageViewer",
        options,
        Box::new(move |cc| {
            let mut app = ImageBrowser::new(cc, settings);
            if let Some(p) = start_dir {
                app.current_dir = p;
                app.refresh_dir();
            } else if let Some(f) = start_file {
                if let Some(parent) = f.parent() {
                    app.current_dir = parent.to_path_buf();
                    app.refresh_dir();
                }
                if is_media_ext(&f) {
                    app.selected = Some(f.clone());
                    app.view_image = Some(f);
                }
            }
            if let Some(path) = smoke_out {
                app.smoke = Some(Smoke {
                    path,
                    scale: smoke_scale,
                    open_single: smoke_single,
                    open_archive: smoke_archive,
                    opened: false,
                    scale_applied: false,
                    idle_frames: 0,
                    requested: false,
                });
            }
            Ok(Box::new(app))
        }),
    )
}
