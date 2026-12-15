use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};
use eframe::egui;
use egui::{Align2, Color32, FontId, Key, Sense, TextureHandle, TextureOptions, Vec2};

mod paths;
use paths::{
    archive_entry_parent, archive_root_dir, io_path, is_archive_entry, is_archive_ext,
    split_archive,
};

mod model;
use model::{GifAnim, GridSize, SortType, ThemePref, Work, WorkResult};

mod media;
use media::video::{VideoCmd, VideoEvent, VideoUiState, format_ts, video_worker};
use media::{is_gif, is_media_ext, is_video_ext};

mod archive;
use archive::ArchiveService;

mod fs_scan;
use fs_scan::{
    ScanRequest, ScanResult, SearchRequest, SearchResult, home_dir, list_subdirs, sort_files,
    spawn_scan_worker, spawn_search_worker,
};

mod platform;

mod decode;

mod thumbnail;
use thumbnail::{
    MAX_THUMB_CACHE, ThumbDb, db_path, should_skip_failed, spawn_preview_worker, spawn_workers,
};

mod ui;
use ui::tokens::{dark, pal};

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
    select_first: bool,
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
    thumbs: HashMap<PathBuf, (TextureHandle, (u64, u64), u32)>,
    full: Option<(PathBuf, TextureHandle, (usize, usize))>,
    icons: ui::theme::Icons,
    subdirs: HashMap<PathBuf, Vec<PathBuf>>,
    subdirs_loading: HashSet<PathBuf>,
    tree_tx: XSender<(u64, PathBuf, Vec<PathBuf>)>,
    tree_rx: XReceiver<(u64, PathBuf, Vec<PathBuf>)>,
    tree_gen: u64,
    archive: ArchiveService,
    work_tx: XSender<Work>,
    work_rx: XReceiver<WorkResult>,
    prev_tx: XSender<(PathBuf, u64)>,
    prev_rx: XReceiver<WorkResult>,
    _db: Option<Arc<ThumbDb>>,
    thumb_pending: HashMap<PathBuf, (u64, u32)>,
    thumb_failed: HashMap<PathBuf, (Instant, u64, u64)>,
    thumb_order: VecDeque<PathBuf>,
    full_pending: HashMap<PathBuf, u64>,
    full_failed: HashMap<PathBuf, Instant>,
    gif_failed: HashSet<PathBuf>,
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
    scan_error: Option<String>,
    hidden_unsupported: usize,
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
    selection_multi: HashSet<PathBuf>,
    selection_anchor: Option<PathBuf>,
    rename_target: Option<(PathBuf, String)>,
    confirm_delete: Option<Vec<PathBuf>>,
    show_settings: bool,
    show_help: bool,
    recursive_search: bool,
    search_tx: XSender<SearchRequest>,
    search_rx: XReceiver<SearchResult>,
    last_search_key: (PathBuf, String),
    search_debounce: Option<(Instant, (PathBuf, String))>,
    search_generation: Arc<AtomicU64>,
    watch_last: Instant,
    watch_stamp: Option<SystemTime>,
    tree_state: HashMap<PathBuf, bool>,
    tree_quick_open: bool,
    tree_computer_open: bool,
    tree_scroll_to: u8,
    tree_scroll_y: Option<f32>,
    tree_scroll_offset: Option<f32>,
    window_pos_checked: bool,
    settings_saved_at: Instant,
    settings_dirty: bool,
    theme_dark: bool,
    visuals_applied: bool,
}

impl ImageBrowser {
    fn new(cc: &eframe::CreationContext, settings: Settings) -> Self {
        let ctx = &cc.egui_ctx;
        let theme_dark = match settings.theme {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => matches!(ctx.system_theme(), Some(egui::Theme::Dark)),
        };
        ui::tokens::set_dark(theme_dark);
        ui::theme::install_fonts(ctx);
        ui::theme::install_theme(ctx);
        let icons = ui::theme::install_icons(ctx);

        let archive = ArchiveService::new();
        let (req_tx, req_rx) = unbounded();
        let (res_tx, res_rx) = unbounded();
        let db = ThumbDb::open(&db_path()).map(Arc::new);
        if let Some(prune_db) = db.clone() {
            let _ = thread::Builder::new()
                .name("thumb-prune".into())
                .spawn(move || {
                    let removed = prune_db.prune_orphans();
                    if removed > 0 {
                        dbg_info!("thumb cache: pruned {} orphan rows", removed);
                    }
                });
        }
        spawn_workers(req_rx, res_tx, 4, db.clone(), archive.clone());

        let (prev_tx, prev_rx) = unbounded();
        let (prev_res_tx, prev_res_rx) = unbounded();
        spawn_preview_worker(prev_rx, prev_res_tx, archive.clone());

        let (scan_tx, scan_req_rx) = unbounded();
        let (scan_res_tx, scan_res_rx) = unbounded();
        spawn_scan_worker(scan_req_rx, scan_res_tx, archive.clone());

        let (search_tx, search_req_rx) = unbounded();
        let (search_res_tx, search_res_rx) = unbounded();
        let search_generation = Arc::new(AtomicU64::new(0));
        spawn_search_worker(search_req_rx, search_res_tx, search_generation.clone());

        let (tree_tx, tree_rx) = unbounded();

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
            subdirs_loading: HashSet::new(),
            tree_tx,
            tree_rx,
            tree_gen: 0,
            archive,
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
            gif_failed: HashSet::new(),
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
            scan_error: None,
            hidden_unsupported: 0,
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
            selection_multi: HashSet::new(),
            selection_anchor: None,
            rename_target: None,
            confirm_delete: None,
            show_settings: false,
            show_help: false,
            recursive_search: false,
            search_tx,
            search_rx: search_res_rx,
            last_search_key: (PathBuf::new(), String::new()),
            search_debounce: None,
            search_generation,
            watch_last: Instant::now(),
            watch_stamp: None,
            tree_state: HashMap::new(),
            tree_quick_open: true,
            tree_computer_open: true,
            tree_scroll_to: 2,
            tree_scroll_y: None,
            tree_scroll_offset: None,
            window_pos_checked: false,
            settings_saved_at: Instant::now(),
            settings_dirty: false,
            theme_dark,
            visuals_applied: false,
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
        let sort = self.sort_type;
        let desc = self.settings.sort_desc;
        sort_files(&mut self.view_files, sort, desc, &self.view_dirs);
    }

    fn refresh_dir(&mut self) {
        self.dir_gen += 1;
        self.scanning = true;
        self.scan_error = None;
        self.hidden_unsupported = 0;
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
        self.search_generation.fetch_add(1, Ordering::Relaxed);
        self.last_search_key = (PathBuf::new(), String::new());
        self.search_debounce = None;
        self.watch_stamp = fs::metadata(io_path(&dir))
            .ok()
            .and_then(|m| m.modified().ok());
        let cur = dir.clone();
        self.subdirs.remove(&cur);
        self.subdirs_loading.remove(&cur);
        let _ = self.scan_tx.send(ScanRequest {
            dir: dir.clone(),
            generation,
            show_unsupported: self.settings.show_unsupported,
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
        for comp in crate::paths::fs_path_components(path) {
            self.tree_state.insert(comp, true);
        }
        self.tree_scroll_to = 2;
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
                if let Some(parent) = archive_entry_parent(&archive) {
                    self.navigate(&parent);
                } else {
                    let fs_parent = archive
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or(archive.clone());
                    self.navigate(&fs_parent);
                }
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
        self.tree_gen += 1;
        self.subdirs.clear();
        self.subdirs_loading.clear();
    }

    fn request_subdirs(&mut self, path: &Path, ctx: &egui::Context) {
        if self.subdirs.contains_key(path) || self.subdirs_loading.contains(path) {
            return;
        }
        self.subdirs_loading.insert(path.to_path_buf());
        let p = path.to_path_buf();
        let tx = self.tree_tx.clone();
        let generation = self.tree_gen;
        let ctx = ctx.clone();
        let spawned = thread::Builder::new()
            .name("tree-scan".into())
            .spawn(move || {
                let subs = list_subdirs(&p);
                let _ = tx.send((generation, p, subs));
                ctx.request_repaint();
            });
        if spawned.is_err() {
            self.subdirs_loading.remove(path);
        }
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
        let Ok(meta) = fs::metadata(io_path(path)) else {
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

    fn forget_thumb(&mut self, path: &Path) {
        self.thumbs.remove(path);
        self.thumb_order.retain(|p| p != path);
        self.thumb_failed.remove(path);
        self.thumb_pending.remove(path);
        self.previews.remove(path);
        if let Some(db) = &self._db {
            db.delete_path(&thumbnail::path_key(path));
        }
    }

    fn request_thumbs(&mut self, files: &[PathBuf], ctx: &egui::Context) {
        const MAX_OUT: usize = 24;
        let now = Instant::now();
        let generation = self.dir_gen;
        let target = crate::decode::thumb_px_for_scale(ctx.pixels_per_point());
        let mut sent = 0;
        for f in files {
            if self.thumb_pending.len() >= MAX_OUT {
                break;
            }
            let stamp = Self::thumb_stamp(f);
            if let Some((_, cached, cached_px)) = self.thumbs.get(f) {
                if *cached == stamp && *cached_px == target {
                    continue;
                }
                // File changed on disk or DPI bucket changed since caching.
                self.thumbs.remove(f);
                self.thumb_order.retain(|p| p != f);
            }
            if let Some((_, px)) = self.thumb_pending.get(f) {
                if *px == target {
                    continue;
                }
                self.thumb_pending.remove(f);
            }
            if !is_media_ext(f) {
                continue;
            }
            if should_skip_failed(&self.thumb_failed, f, stamp, now) {
                continue;
            }
            let id = self.next_id();
            self.thumb_pending.insert(f.clone(), (id, target));
            let _ = self.work_tx.send(Work::Thumb {
                path: f.clone(),
                request_id: id,
                generation,
                size: target,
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
                let pending = self.thumb_pending.get(&path).copied();
                let current = pending.map(|(id, _)| id) == Some(request_id);
                if current {
                    self.thumb_pending.remove(&path);
                }
                if generation != self.dir_gen || !current {
                    return;
                }
                let target = pending
                    .map(|(_, px)| px)
                    .unwrap_or(crate::decode::THUMB_SIZE);
                match img {
                    Ok(ci) => {
                        self.thumb_failed.remove(&path);
                        if self.parent_is_current(&path) {
                            if self.thumbs.remove(&path).is_some() {
                                self.thumb_order.retain(|p| p != &path);
                            }
                            while self.thumbs.len() >= MAX_THUMB_CACHE {
                                let Some(old) = self.thumb_order.pop_front() else {
                                    break;
                                };
                                self.thumbs.remove(&old);
                            }
                            let stamp = Self::thumb_stamp(&path);
                            let tex = ctx.load_texture(
                                format!("thumb:{}", path.to_string_lossy()),
                                ci,
                                TextureOptions::LINEAR,
                            );
                            self.thumbs.insert(path.clone(), (tex, stamp, target));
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
                        self.gif_failed.insert(path);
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
        self.gif_failed.clear();
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        while let Ok((generation, path, subs)) = self.tree_rx.try_recv() {
            if generation == self.tree_gen {
                self.subdirs_loading.remove(&path);
                self.subdirs.insert(path, subs);
                ctx.request_repaint();
            }
        }
        while let Ok(sr) = self.search_rx.try_recv() {
            if sr.generation == self.search_generation.load(Ordering::Relaxed) {
                self.view_files = sr.files;
                self.view_dirs.clear();
                self.scan_error = None;
                self.hidden_unsupported = 0;
                self.sort_files();
                self.scanning = false;
                self.selected = None;
                self.selection_multi.clear();
                ctx.request_repaint();
            }
        }
        while let Ok(sr) = self.scan_rx.try_recv() {
            if sr.generation == self.dir_gen && sr.dir == self.current_dir {
                self.scanning = false;
                self.scan_error = sr.error;
                self.hidden_unsupported = sr.hidden_unsupported;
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
                if let Some((false, open_archive, open_single, select_first)) = self
                    .smoke
                    .as_ref()
                    .map(|s| (s.opened, s.open_archive, s.open_single, s.select_first))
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
                    } else if select_first
                        && let Some(p) = self
                            .view_files
                            .iter()
                            .find(|p| !self.view_dirs.contains(*p) && is_media_ext(p))
                            .cloned()
                    {
                        self.select_only(&p);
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
            || !self.subdirs_loading.is_empty()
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
                        let dims = [img.width(), img.height()];
                        let name = format!("video-frame:{}", v.path.display());
                        match &mut v.tex {
                            Some(tex) if tex.resolution() == dims => {
                                tex.set(img, TextureOptions::LINEAR);
                            }
                            slot => {
                                *slot = Some(ctx.load_texture(name, img, TextureOptions::LINEAR));
                            }
                        }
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

    fn select_only(&mut self, p: &Path) {
        self.selected = Some(p.to_path_buf());
        self.selection_multi.clear();
        self.selection_multi.insert(p.to_path_buf());
        self.selection_anchor = Some(p.to_path_buf());
    }

    fn selected_paths(&self) -> Vec<PathBuf> {
        if !self.selection_multi.is_empty() {
            self.selection_multi.iter().cloned().collect()
        } else if let Some(s) = &self.selected {
            vec![s.clone()]
        } else {
            Vec::new()
        }
    }

    fn toggle_select(&mut self, p: &Path) {
        if self.selection_multi.contains(p) {
            self.selection_multi.remove(p);
            if self.selection_multi.is_empty() {
                self.selected = None;
            } else if self.selected.as_deref() == Some(p) {
                self.selected = self.selection_multi.iter().next().cloned();
            }
        } else {
            self.selection_multi.insert(p.to_path_buf());
            self.selected = Some(p.to_path_buf());
        }
        self.selection_anchor = Some(p.to_path_buf());
    }

    fn select_range(&mut self, p: &Path) {
        let files = self.filtered_files();
        let anchor = self
            .selection_anchor
            .clone()
            .unwrap_or_else(|| p.to_path_buf());
        let a = files.iter().position(|f| f == &anchor).unwrap_or(0);
        let b = files.iter().position(|f| f == p).unwrap_or(a);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        self.selection_multi.clear();
        for f in &files[lo..=hi.min(files.len().saturating_sub(1))] {
            self.selection_multi.insert(f.clone());
        }
        self.selected = Some(p.to_path_buf());
    }

    fn open_path(&mut self, p: &Path) {
        if self.view_dirs.contains(p) {
            self.navigate(p);
        } else if is_archive_ext(p) {
            self.enter_archive(p);
        } else if is_media_ext(p) {
            self.open_viewer(p.to_path_buf());
        }
    }

    fn context_menu_for(&mut self, ui: &mut egui::Ui, f: &Path) {
        let virtual_entry = is_archive_entry(f);
        if ui.button("打开").clicked() {
            self.open_path(f);
            ui.close();
        }
        if !virtual_entry {
            if ui.button("用默认程序打开").clicked() {
                let _ = platform::open_with_default(f);
                ui.close();
            }
            if ui.button("在资源管理器中显示").clicked() {
                platform::reveal_in_explorer(f);
                ui.close();
            }
        }
        ui.separator();
        if ui.button("复制路径").clicked() {
            let _ = platform::copy_text(&f.to_string_lossy());
            self.toast = Some(("已复制路径".into(), Instant::now()));
            ui.close();
        }
        if ui.button("复制图片").clicked() {
            let res = if virtual_entry {
                match self.archive.read_entry_bytes_of_path(f) {
                    Some(bytes) => platform::copy_image_bytes(&bytes),
                    None => Err("无法读取压缩包内文件".into()),
                }
            } else {
                platform::copy_image(f)
            };
            match res {
                Ok(()) => self.toast = Some(("已复制图片".into(), Instant::now())),
                Err(e) => self.toast = Some((format!("复制失败: {}", e), Instant::now())),
            }
            ui.close();
        }
        if !virtual_entry {
            ui.separator();
            if ui.button("重命名").clicked() {
                let name = f
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.rename_target = Some((f.to_path_buf(), name));
                ui.close();
            }
            if ui.button("删除到回收站").clicked() {
                let paths = if self.selection_multi.contains(f) {
                    self.selected_paths()
                } else {
                    vec![f.to_path_buf()]
                };
                self.confirm_delete = Some(paths);
                ui.close();
            }
            if ui.button("设为桌面背景").clicked() {
                match platform::set_wallpaper(f) {
                    Ok(()) => self.toast = Some(("已设置桌面背景".into(), Instant::now())),
                    Err(e) => self.toast = Some((e, Instant::now())),
                }
                ui.close();
            }
        }
        ui.separator();
        if ui.button("信息 / EXIF").clicked() {
            self.select_only(f);
            self.show_info = true;
            ui.close();
        }
    }

    fn apply_rename(&mut self, old: &Path, new_name: &str) {
        match platform::rename_file(old, new_name) {
            Ok(new_path) => {
                self.forget_thumb(old);
                if self.view_image.as_deref() == Some(old) {
                    self.view_image = Some(new_path.clone());
                }
                if self.selected.as_deref() == Some(old) {
                    self.selected = Some(new_path.clone());
                }
                self.selection_multi.remove(old);
                self.selection_multi.insert(new_path);
                self.toast = Some(("已重命名".into(), Instant::now()));
                self.refresh_dir();
            }
            Err(e) => {
                self.toast = Some((format!("重命名失败: {}", e), Instant::now()));
            }
        }
    }

    fn apply_delete(&mut self, paths: &[PathBuf]) {
        match platform::delete_to_trash(paths) {
            Ok(()) => {
                for path in paths {
                    self.forget_thumb(path);
                }
                if let Some(cur) = &self.view_image
                    && paths.contains(cur)
                {
                    self.reset_gif();
                    self.reset_video();
                    self.view_image = None;
                    self.pan = Vec2::ZERO;
                    self.zoom = 1.0;
                    self.rotation = 0;
                    self.flip_h = false;
                    self.flip_v = false;
                }
                self.selection_multi.clear();
                self.selected = None;
                self.toast = Some((format!("已删除 {} 项到回收站", paths.len()), Instant::now()));
                self.refresh_dir();
            }
            Err(e) => {
                self.toast = Some((format!("删除失败: {}", e), Instant::now()));
            }
        }
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if let Some((path, mut name)) = self.rename_target.clone() {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new("重命名")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut name).desired_width(260.0));
                    resp.request_focus();
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        apply = true;
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                    ui.horizontal(|ui| {
                        if ui.button("确定").clicked() {
                            apply = true;
                        }
                        if ui.button("取消").clicked() {
                            cancel = true;
                        }
                    });
                });
            if apply {
                self.apply_rename(&path, &name);
                self.rename_target = None;
            } else if cancel {
                self.rename_target = None;
            } else {
                self.rename_target = Some((path, name));
            }
        }
        if let Some(paths) = self.confirm_delete.clone() {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new("删除确认")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!("将 {} 个项目移到回收站？", paths.len()));
                    ui.horizontal(|ui| {
                        if ui.button("删除").clicked() {
                            apply = true;
                        }
                        if ui.button("取消").clicked() {
                            cancel = true;
                        }
                    });
                });
            if apply {
                self.apply_delete(&paths);
                self.confirm_delete = None;
            } else if cancel {
                self.confirm_delete = None;
            }
        }
        if self.show_settings {
            let mut open = true;
            let mut unsupported_changed = false;
            egui::Window::new("设置")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("主题");
                        for (label, t) in [
                            ("浅色", ThemePref::Light),
                            ("深色", ThemePref::Dark),
                            ("跟随系统", ThemePref::System),
                        ] {
                            if ui
                                .selectable_label(self.settings.theme == t, label)
                                .clicked()
                            {
                                self.settings.theme = t;
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                    ui.checkbox(&mut self.recursive_search, "搜索包含子文件夹");
                    if ui
                        .checkbox(&mut self.settings.show_unsupported, "显示不支持的文件")
                        .changed()
                    {
                        unsupported_changed = true;
                    }
                    ui.add(
                        egui::Slider::new(&mut self.settings.slide_interval_ms, 500..=15000)
                            .text("幻灯片间隔 (ms)"),
                    );
                    if ui.button("清空缩略图缓存").clicked() {
                        self.thumbs.clear();
                        self.thumb_order.clear();
                        self.thumb_failed.clear();
                        self.refresh_dir();
                        self.toast = Some(("已清空内存缩略图缓存".into(), Instant::now()));
                    }
                });
            self.show_settings = open;
            if unsupported_changed {
                self.refresh_dir();
            }
        }
        if self.show_help {
            let mut open = true;
            egui::Window::new("快捷键")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    for line in [
                        "← / →  上一张 / 下一张",
                        "↑ / ↓  网格移动选择",
                        "Enter  打开选中项",
                        "Esc    退出查看 / 全屏",
                        "F 或 F11  全屏",
                        "+ / -  缩放   0 适应   1 原始像素",
                        "滚轮  光标锚点缩放   拖拽  平移",
                        "R 旋转   H 水平翻转   V 垂直翻转",
                        "空格  幻灯片   I 信息",
                        "Ctrl+A 全选   Delete 删除   F2 重命名",
                        "Backspace 上级目录   F5 刷新",
                        "? 快捷键帮助",
                    ] {
                        ui.label(line);
                    }
                });
            self.show_help = open;
        }
    }

    fn top_global(&mut self, ui: &mut egui::Ui) {
        let mut nav: Option<PathBuf> = None;
        let mut go_up = false;
        let mut refresh = false;
        let mut copy_path = false;
        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::default()
                    .fill(pal().surface)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("↑").size(15.0).color(pal().text),
                            )
                            .frame(false)
                            .min_size(Vec2::splat(30.0)),
                        )
                        .on_hover_text("上一级 (Backspace)")
                        .clicked()
                    {
                        go_up = true;
                    }
                    if self.icon_button(ui, "ic_refresh", "刷新 (F5)") {
                        refresh = true;
                    }
                    ui.separator();
                    let parts = self.path_components();
                    for (i, p) in parts.iter().enumerate() {
                        if i > 0 {
                            ui.label(egui::RichText::new("/").color(pal().text_muted).size(13.0));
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
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new(label).size(13.0).color(
                                    if is_sel {
                                        pal().accent_text
                                    } else {
                                        pal().text_2
                                    },
                                ))
                                .frame(false),
                            )
                            .on_hover_text(format!("{}", p.display()))
                            .clicked()
                        {
                            nav = Some(p.clone());
                        }
                    }
                    if self.icon_button(ui, "ic_copy", "复制路径") {
                        copy_path = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("更多", |ui| {
                            if ui.button("设置").clicked() {
                                self.show_settings = true;
                                ui.close();
                            }
                            if ui.button("快捷键 (?)").clicked() {
                                self.show_help = true;
                                ui.close();
                            }
                            if ui.button("刷新").clicked() {
                                self.refresh_all();
                                ui.close();
                            }
                        });
                        ui.menu_button("尺寸", |ui| {
                            for (label, gs) in [
                                ("小", GridSize::Small),
                                ("中", GridSize::Middle),
                                ("大", GridSize::Large),
                            ] {
                                if ui.selectable_label(self.grid_size == gs, label).clicked() {
                                    self.grid_size = gs;
                                    self.settings.grid_size = gs;
                                    ui.close();
                                }
                            }
                        });
                        ui.menu_button("排序", |ui| {
                            for (label, t) in [
                                ("名称", SortType::FileName),
                                ("大小", SortType::FileLength),
                                ("类型", SortType::FileType),
                                ("创建时间", SortType::CreateTime),
                                ("修改时间", SortType::LastModified),
                            ] {
                                if ui.selectable_label(self.sort_type == t, label).clicked() {
                                    self.sort_type = t;
                                    self.settings.sort_type = t;
                                    self.sort_files();
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.checkbox(&mut self.settings.sort_desc, "降序").changed() {
                                self.sort_files();
                            }
                        });
                        ui.checkbox(&mut self.recursive_search, "子目录");
                        ui.checkbox(&mut self.settings.preview_bar, "预览");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter)
                                .hint_text("搜索文件名")
                                .desired_width(170.0),
                        );
                    });
                });
            });
        if let Some(p) = nav {
            self.navigate(&p);
        }
        if go_up {
            self.go_up();
        }
        if refresh {
            self.refresh_all();
        }
        if copy_path {
            let _ = platform::copy_text(&self.current_dir.to_string_lossy());
            self.toast = Some(("已复制路径".into(), Instant::now()));
        }
    }

    fn tree_group_row(&self, ui: &mut egui::Ui, id: egui::Id, label: &str, expanded: bool) -> bool {
        let _ = id;
        let row_h = 26.0;
        let w = ui.available_width().max(120.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
        let painter = ui.painter_at(rect);
        if resp.hovered() {
            painter.rect_filled(rect, 6.0, pal().hover);
        }
        let c = egui::pos2(rect.left() + 16.0, rect.center().y);
        let stroke = egui::Stroke::new(1.5, pal().text_2);
        if expanded {
            painter.line_segment(
                [egui::pos2(c.x - 4.0, c.y - 2.0), egui::pos2(c.x, c.y + 2.0)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 4.0, c.y - 2.0)],
                stroke,
            );
        } else {
            painter.line_segment(
                [egui::pos2(c.x - 2.0, c.y - 4.0), egui::pos2(c.x + 2.0, c.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + 2.0, c.y), egui::pos2(c.x - 2.0, c.y + 4.0)],
                stroke,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.0),
            pal().text_2,
        );
        resp.on_hover_text(label).clicked()
    }

    #[allow(clippy::too_many_arguments)]
    fn tree_row(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        label: &str,
        depth: usize,
        has_children: bool,
        expanded: bool,
        selected: bool,
        icon: &str,
        tint: Color32,
    ) -> (bool, bool) {
        let row_h = 28.0;
        let w = ui.available_width().max(120.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 6.0, pal().selection_bg);
        } else if resp.hovered() {
            painter.rect_filled(rect, 6.0, pal().hover);
        }
        let indent = 8.0 + depth as f32 * 14.0;
        let chev_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + indent, rect.top()),
            Vec2::new(18.0, row_h),
        );
        let chev_clicked = if has_children {
            let r = ui.interact(chev_rect, id.with("chev"), Sense::click());
            let c = chev_rect.center();
            let stroke = egui::Stroke::new(
                1.5,
                if selected {
                    pal().accent_text
                } else {
                    pal().text_2
                },
            );
            if expanded {
                painter.line_segment(
                    [egui::pos2(c.x - 4.0, c.y - 2.0), egui::pos2(c.x, c.y + 2.0)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 4.0, c.y - 2.0)],
                    stroke,
                );
            } else {
                painter.line_segment(
                    [egui::pos2(c.x - 2.0, c.y - 4.0), egui::pos2(c.x + 2.0, c.y)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x + 2.0, c.y), egui::pos2(c.x - 2.0, c.y + 4.0)],
                    stroke,
                );
            }
            r.clicked()
        } else {
            false
        };
        let icon_x = rect.left() + indent + 20.0;
        if let Some(t) = self.icons.texture(icon) {
            let size = 16.0;
            let r = egui::Rect::from_min_size(
                egui::pos2(icon_x, rect.center().y - size / 2.0),
                Vec2::splat(size),
            );
            painter.image(
                t.tex.id(),
                r,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                if selected { pal().accent } else { tint },
            );
        }
        let text_x = icon_x + 22.0;
        let max_w = (rect.right() - 8.0 - text_x).max(24.0);
        let shown = elide_text(label, max_w, 13.0);
        painter.text(
            egui::pos2(text_x, rect.center().y),
            Align2::LEFT_CENTER,
            shown,
            FontId::proportional(13.0),
            if selected {
                pal().accent_text
            } else {
                pal().text
            },
        );
        if selected {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 1.0, rect.center().y - 8.0),
                    Vec2::new(2.0, 16.0),
                ),
                1.0,
                pal().accent,
            );
        }
        let row_clicked = resp.clicked();
        let _ = resp.on_hover_text(label);
        if selected && self.tree_scroll_to > 0 {
            self.tree_scroll_y = Some(rect.center().y - ui.max_rect().top());
        }
        (row_clicked && !chev_clicked, chev_clicked)
    }

    fn tree_sidebar(&mut self, ui: &mut egui::Ui) {
        let home = home_dir();
        let mut go: Option<PathBuf> = None;
        let mut toggle: Option<(PathBuf, bool)> = None;
        let mut quick_open = self.tree_quick_open;
        let mut computer_open = self.tree_computer_open;
        let id_base = ui.scope_id();

        if self.tree_group_row(ui, id_base.with("grp_quick"), "快速访问", quick_open) {
            quick_open = !quick_open;
        }
        if quick_open {
            for (label, icon, path) in [
                ("图片", "ic_image", home.join("Pictures")),
                ("桌面", "ic_desktop", home.join("Desktop")),
                ("下载", "ic_download", home.join("Downloads")),
                ("主目录", "ic_home", home.clone()),
            ] {
                if path.is_dir() {
                    let selected = self.current_dir == path;
                    let id = id_base.with(("quick", label));
                    let (clicked, _) = self.tree_row(
                        ui,
                        id,
                        label,
                        1,
                        false,
                        false,
                        selected,
                        icon,
                        pal().text_muted,
                    );
                    if clicked {
                        go = Some(path);
                    }
                }
            }
        }
        if self.tree_group_row(ui, id_base.with("grp_pc"), "此电脑", computer_open) {
            computer_open = !computer_open;
        }
        if computer_open {
            let roots = self.drives.clone();
            for root in roots {
                self.tree_node(ui, &root, 1, &mut go, &mut toggle);
            }
        }
        self.tree_quick_open = quick_open;
        self.tree_computer_open = computer_open;
        if let Some((path, state)) = toggle {
            self.tree_state.insert(path, state);
        }
        if let Some(p) = go {
            self.navigate(&p);
        }
    }

    fn tree_node(
        &mut self,
        ui: &mut egui::Ui,
        path: &Path,
        depth: usize,
        go: &mut Option<PathBuf>,
        toggle: &mut Option<(PathBuf, bool)>,
    ) {
        if depth > 14 {
            return;
        }
        let loaded = self.subdirs.contains_key(path);
        if !loaded {
            self.request_subdirs(path, ui.ctx());
        }
        let subs = self.subdirs.get(path).cloned().unwrap_or_default();
        let loading = !loaded && self.subdirs_loading.contains(path);
        let has_children = !loaded || !subs.is_empty();
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
        let selected = self.current_dir == path;
        let default_expanded = self.current_dir.starts_with(path) && self.current_dir != path;
        let expanded = self
            .tree_state
            .get(path)
            .copied()
            .unwrap_or(default_expanded);
        let id = ui.scope_id().with(("tree_node", path));
        let icon = if path.parent().is_none() {
            "ic_drive"
        } else {
            "ic_folder_tree"
        };
        let (clicked, chev) = self.tree_row(
            ui,
            id,
            &name,
            depth,
            has_children,
            expanded,
            selected,
            icon,
            pal().text_muted,
        );
        if chev {
            *toggle = Some((path.to_path_buf(), !expanded));
        }
        if clicked {
            *go = Some(path.to_path_buf());
        }
        if expanded {
            if loading {
                self.tree_loading_row(ui, depth + 1);
            } else {
                for sub in subs {
                    self.tree_node(ui, &sub, depth + 1, go, toggle);
                }
            }
        }
    }

    fn tree_loading_row(&self, ui: &mut egui::Ui, depth: usize) {
        let row_h = 24.0;
        let w = ui.available_width().max(120.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::hover());
        let indent = 8.0 + depth as f32 * 14.0 + 20.0;
        ui.painter().text(
            egui::pos2(rect.left() + indent, rect.center().y),
            Align2::LEFT_CENTER,
            "加载中…",
            FontId::proportional(12.0),
            pal().text_muted,
        );
    }

    fn path_components(&self) -> Vec<PathBuf> {
        crate::paths::path_components(&self.current_dir)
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
        let selected = self.selection_multi.contains(f) || self.selected.as_ref() == Some(f);
        let is_dir = self.view_dirs.contains(f);
        let tex = if is_dir {
            None
        } else {
            self.thumbs.get(f).map(|(t, _, _)| t.clone())
        };
        let cell_w = tw + 20.0;
        let cell_h = img_h + 44.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(cell_w, cell_h), Sense::click());
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 10.0, pal().selection_bg);
            painter.rect_stroke(
                rect,
                10.0,
                egui::Stroke::new(2.0, pal().accent),
                egui::StrokeKind::Inside,
            );
        } else if resp.hovered() {
            painter.rect_filled(rect, 10.0, pal().hover);
        }
        let img_rect =
            egui::Rect::from_min_size(rect.min + egui::vec2(10.0, 8.0), Vec2::new(tw, img_h));
        painter.rect_filled(img_rect, 8.0, pal().surface_2);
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
                    let scale = 40.0 / ts.y;
                    let disp = ts * scale;
                    let r = egui::Rect::from_center_size(img_rect.center(), disp);
                    painter.image(
                        tex_id,
                        r,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        pal().text_muted,
                    );
                }
            }
        } else if is_archive_ext(f) {
            let box_rect = egui::Rect::from_center_size(img_rect.center(), Vec2::new(48.0, 42.0));
            painter.rect_filled(box_rect, 8.0, pal().border);
            painter.text(
                box_rect.center(),
                Align2::CENTER_CENTER,
                if short_ext.is_empty() {
                    "ZIP"
                } else {
                    &short_ext
                },
                FontId::proportional(13.0),
                pal().text_2,
            );
        } else if !is_media_ext(f) {
            let box_rect = egui::Rect::from_center_size(img_rect.center(), Vec2::new(48.0, 42.0));
            painter.rect_filled(box_rect, 8.0, pal().border);
            painter.text(
                box_rect.center(),
                Align2::CENTER_CENTER,
                "不支持",
                FontId::proportional(11.0),
                pal().text_2,
            );
        } else if let Some(t) = &tex {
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
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        } else if self.thumb_failed.contains_key(f) {
            painter.text(
                img_rect.center(),
                Align2::CENTER_CENTER,
                "无法预览",
                FontId::proportional(11.0),
                pal().danger,
            );
        } else {
            painter.text(
                img_rect.center(),
                Align2::CENTER_CENTER,
                "…",
                FontId::proportional(18.0),
                pal().text_muted,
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
            self.paint_play_icon(ui, img_rect.center(), 16.0);
        }
        let fname = f
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let short = if fname.chars().count() > 18 {
            format!("{}…", fname.chars().take(17).collect::<String>())
        } else {
            fname
        };
        painter.text(
            egui::pos2(rect.center().x, rect.bottom() - 8.0),
            Align2::CENTER_BOTTOM,
            short,
            FontId::proportional(12.0),
            if selected {
                pal().accent_text
            } else {
                pal().text
            },
        );

        if resp.double_clicked() {
            self.select_only(f);
            self.open_path(f);
        } else if resp.clicked() {
            let (shift, ctrl) =
                ui.input(|i| (i.modifiers.shift, i.modifiers.ctrl || i.modifiers.command));
            if shift {
                self.select_range(f);
            } else if ctrl {
                self.toggle_select(f);
            } else {
                self.select_only(f);
            }
        }
        if resp.secondary_clicked() && !self.selection_multi.contains(f) {
            self.select_only(f);
        }
        resp.context_menu(|ui| {
            self.context_menu_for(ui, f);
        });
    }

    fn thumbnail_grid(&mut self, ui: &mut egui::Ui) {
        if self.scanning {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label(
                    egui::RichText::new("正在读取…")
                        .size(13.0)
                        .color(pal().text_2),
                );
            });
            return;
        }
        let files = self.filtered_files();
        if files.is_empty() {
            if let Some(err) = self.scan_error.clone() {
                let mut retry = false;
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(err).size(15.0).color(pal().danger));
                        ui.add_space(8.0);
                        if ui.button("重试").clicked() {
                            retry = true;
                        }
                    });
                });
                if retry {
                    self.refresh_dir();
                }
                return;
            }
            ui.centered_and_justified(|ui| {
                let msg = if self.filter.trim().is_empty() {
                    "这个文件夹里没有图片"
                } else {
                    "没有匹配的文件"
                };
                ui.label(egui::RichText::new(msg).size(15.0).color(pal().text_2));
            });
            return;
        }
        let tw = self.grid_size.width();
        let img_h = tw * 0.75;
        let cell_w = tw + 20.0;
        let cols = ((ui.available_width() / cell_w) as usize).max(1);
        let row_h = img_h + 48.0;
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

    fn preview_under_tree(&mut self, ui: &mut egui::Ui, img_h: f32) {
        let sel = self.selected.clone();
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, img_h), Sense::click());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 8.0, pal().surface_2);
        if let Some(sel) = &sel {
            let is_dir = self.view_dirs.contains(sel);
            let is_archive = is_archive_ext(sel);
            if is_dir || is_archive {
                let icon_name = if is_dir { "ic_folder" } else { "ic_file_image" };
                if let Some(icon) = self.icons.texture(icon_name) {
                    let ts = icon.size;
                    if ts.y > 0.0 {
                        let scale = 46.0 / ts.y;
                        let r = egui::Rect::from_center_size(rect.center(), ts * scale);
                        painter.image(
                            icon.tex.id(),
                            r,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            if is_dir {
                                pal().accent
                            } else {
                                pal().text_muted
                            },
                        );
                    }
                }
            } else {
                let tex_opt = if is_video_ext(sel) {
                    self.thumbs.get(sel).map(|(t, _, _)| t.clone())
                } else {
                    self.previews
                        .get(sel)
                        .cloned()
                        .or_else(|| self.thumbs.get(sel).map(|(t, _, _)| t.clone()))
                };
                if let Some(t) = tex_opt {
                    let inner = rect.shrink(6.0);
                    let ts = t.resolution_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let scale = (inner.width() / ts.x).min(inner.height() / ts.y).min(1.0);
                        let r = egui::Rect::from_center_size(inner.center(), ts * scale);
                        painter.image(
                            t.id(),
                            r,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else if !is_media_ext(sel) {
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "不支持预览此文件",
                        FontId::proportional(12.0),
                        pal().text_muted,
                    );
                } else {
                    if !is_video_ext(sel) && !self.preview_pending.contains_key(sel) {
                        let id = self.next_id();
                        self.preview_pending.insert(sel.clone(), id);
                        let _ = self.prev_tx.send((sel.clone(), id));
                        ui.ctx().request_repaint();
                    }
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "正在加载…",
                        FontId::proportional(12.0),
                        pal().text_muted,
                    );
                }
                if is_video_ext(sel) {
                    self.paint_play_icon(ui, rect.center(), 18.0);
                }
            }
            if resp.clicked() {
                self.open_path(sel);
            }
        } else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "选择一张图片查看预览",
                FontId::proportional(12.0),
                pal().text_muted,
            );
        }
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("preview_meta_scroll")
            .max_height(112.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Some(sel) = &sel {
                    let fname = sel
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(fname)
                                .size(14.0)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.add_space(2.0);
                    let mut parts: Vec<String> = Vec::new();
                    let dims = if is_video_ext(sel) {
                        self.video
                            .as_ref()
                            .filter(|v| v.path == *sel && v.width > 0)
                            .map(|v| format!("{} × {}", v.width, v.height))
                    } else {
                        image::image_dimensions(io_path(sel))
                            .ok()
                            .map(|(w, h)| format!("{} × {}", w, h))
                    };
                    if let Some(d) = dims {
                        parts.push(d);
                    }
                    if let Ok(meta) = fs::metadata(io_path(sel)) {
                        parts.push(format!("{:.1} KB", meta.len() as f64 / 1024.0));
                        if let Ok(t) = meta.modified()
                            && let Ok(d) = t.duration_since(SystemTime::UNIX_EPOCH)
                        {
                            parts.push(format_epoch(d.as_secs()));
                        }
                    }
                    let ext = sel
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_uppercase();
                    if !ext.is_empty() {
                        parts.push(ext);
                    }
                    if !parts.is_empty() {
                        ui.label(
                            egui::RichText::new(parts.join("  ·  "))
                                .size(12.0)
                                .color(pal().text_2),
                        );
                    }
                    if let Some(exif) = crate::decode::exif_summary(sel) {
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(exif).size(11.5).color(pal().text_2));
                    }
                    if let Some(hint) = crate::decode::image_extra_hint(sel) {
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(hint).size(11.5).color(pal().text_2));
                    }
                } else {
                    ui.label(
                        egui::RichText::new("单击缩略图查看预览与信息，双击进入查看器。")
                            .size(12.0)
                            .color(pal().text_2),
                    );
                }
            });
    }

    fn canvas_pan_zoom(&mut self, ui: &egui::Ui, resp: &egui::Response, avail: egui::Rect) {
        if resp.hovered() {
            let scroll = ui.ctx().input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                d
            });
            if scroll != 0.0 {
                let factor = (scroll * 0.0025).exp();
                let old_zoom = self.zoom;
                let new_zoom = (old_zoom * factor).clamp(0.05, 64.0);
                if (new_zoom - old_zoom).abs() > f32::EPSILON {
                    let anchor = ui
                        .ctx()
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
            }
            self.pan = Vec2::ZERO;
        }
    }

    fn draw_canvas_tex(
        &mut self,
        ui: &egui::Ui,
        avail: egui::Rect,
        tex: egui::TextureId,
        w: usize,
        h: usize,
    ) {
        let w = w.max(1) as f32;
        let h = h.max(1) as f32;
        let pad = 8.0;
        let base = ((avail.width() - pad * 2.0) / w)
            .min((avail.height() - pad * 2.0) / h)
            .clamp(0.001, 1.0);
        self.last_fit = base;
        let scale = (base * self.zoom).max(0.001);
        let rw = w * scale;
        let rh = h * scale;
        let max_x = ((rw - avail.width()) / 2.0).max(0.0);
        let max_y = ((rh - avail.height()) / 2.0).max(0.0);
        self.pan.x = self.pan.x.clamp(-max_x, max_x);
        self.pan.y = self.pan.y.clamp(-max_y, max_y);
        let center = avail.center() + self.pan;
        let img_rect = egui::Rect::from_center_size(center, Vec2::new(rw, rh));
        let painter = ui.painter_at(avail);
        painter.image(
            tex,
            img_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    fn play_gif(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, dark::CANVAS);
        if self.gif_failed.contains(path) {
            let mut retry = false;
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("无法解码 GIF").color(dark::TEXT_2));
                    ui.add_space(8.0);
                    if Self::dark_button(ui, "重试", "重新解码").clicked() {
                        retry = true;
                    }
                });
            });
            if retry {
                self.gif_failed.remove(path);
                self.gif_pending.remove(path);
                ui.ctx().request_repaint();
            }
            return;
        }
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
                ui.label(egui::RichText::new("正在解码 GIF…").color(dark::TEXT_2));
            });
            return;
        }
        let (tex_id, next_delay, n, frame_size) = {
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
            let frame_size = anim
                .tex
                .as_ref()
                .map(|t| t.resolution_vec2())
                .unwrap_or(Vec2::new(1.0, 1.0));
            (id, next, n, frame_size)
        };
        ui.ctx().request_repaint_after(
            next_delay.clamp(Duration::from_millis(30), Duration::from_secs(1)),
        );
        let (w, h) = (frame_size.x as usize, frame_size.y as usize);
        egui::Panel::bottom("gif_status")
            .frame(
                egui::Frame::default()
                    .fill(dark::PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "GIF {} 帧 · 缩放 {:.0}%",
                            n,
                            (self.last_fit * self.zoom * 100.0).max(1.0)
                        ))
                        .color(dark::TEXT_2),
                    );
                });
            });
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        ui.painter_at(avail).rect_filled(avail, 0.0, dark::CANVAS);
        self.canvas_pan_zoom(ui, &resp, avail);
        self.draw_canvas_tex(ui, avail, tex_id, w, h);
    }

    fn play_video(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, dark::CANVAS);
        let need_open = self
            .video
            .as_ref()
            .map(|v| v.path != path || (v.width == 0 && v.tex.is_none()))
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
                    tex: None,
                    failed: None,
                });
                self.video_open_pending = Some(path.to_path_buf());
                self.video_scrub = None;
                ui.ctx().request_repaint();
            }
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new("正在打开视频…").color(dark::TEXT_2));
            });
            return;
        }

        if let Some(err) = self.video.as_ref().and_then(|v| v.failed.clone()) {
            let mut retry = false;
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(format!("无法打开视频：{}", err)).color(dark::TEXT_2),
                    );
                    ui.add_space(8.0);
                    if Self::dark_button(ui, "重试", "重新打开视频").clicked() {
                        retry = true;
                    }
                });
            });
            if retry {
                self.reset_video();
                ui.ctx().request_repaint();
            }
            return;
        }

        let (tex_id, frame_w, frame_h) = match self.video.as_ref() {
            Some(v) if v.tex.is_some() => {
                let tex = v.tex.as_ref().unwrap();
                let (w, h) = if v.width > 0 && v.height > 0 {
                    (v.width as usize, v.height as usize)
                } else {
                    let r = tex.resolution();
                    (r[0], r[1])
                };
                (tex.id(), w, h)
            }
            _ => {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("正在打开视频…").color(dark::TEXT_2));
                });
                return;
            }
        };
        {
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
                            egui::Button::new(if playing { "暂停" } else { "播放" }),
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
                });

            let avail = ui.available_rect_before_wrap();
            let resp = ui.allocate_rect(avail, Sense::click_and_drag());
            ui.painter_at(avail).rect_filled(avail, 0.0, dark::CANVAS);
            self.canvas_pan_zoom(ui, &resp, avail);
            self.draw_canvas_tex(ui, avail, tex_id, frame_w, frame_h);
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

    fn viewer_controls(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.view_image.clone() else {
            return;
        };
        let ctx = ui.ctx().clone();
        let (w, h) = if let Some((p, _, (w, h))) = &self.full
            && p == &path
        {
            (*w, *h)
        } else if is_video_ext(&path) {
            self.video
                .as_ref()
                .map(|v| (v.width as usize, v.height as usize))
                .unwrap_or((0, 0))
        } else if is_gif(&path) {
            self.gif
                .as_ref()
                .and_then(|g| g.tex.as_ref())
                .map(|t| {
                    let r = t.resolution();
                    (r[0], r[1])
                })
                .unwrap_or((0, 0))
        } else {
            (0, 0)
        };
        let (idx, total) = self.viewer_index(&path);
        let fname = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let slideshow = self.slideshow_last.is_some();
        let zoom_pct = self.last_fit * self.zoom;
        ui.horizontal(|ui| {
            if Self::dark_button(ui, "返回", "返回图库 (Esc)").clicked() {
                self.close_viewer(&ctx);
            }
            ui.separator();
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
            if w > 0 && h > 0 {
                ui.label(
                    egui::RichText::new(format!("{} × {}", w, h))
                        .color(dark::TEXT_2)
                        .size(12.0),
                );
            }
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
            if Self::dark_button(ui, "信息", "EXIF / 文件信息 (I)").clicked() {
                self.show_info = !self.show_info;
            }
        });
    }

    fn viewer_info(&mut self, ctx: &egui::Context, path: &Path) {
        let meta = image::image_dimensions(io_path(path)).ok();
        let size = fs::metadata(io_path(path)).ok().map(|m| m.len());
        let exif_text = crate::decode::exif_summary(path);
        let extra_hint = crate::decode::image_extra_hint(path);
        let top = 132.0;
        egui::Area::new(egui::Id::unique("viewer_info"))
            .anchor(Align2::LEFT_TOP, egui::vec2(20.0, top))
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
                        if let Some(hint) = extra_hint {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new(hint).color(dark::TEXT_2).size(12.0));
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
            let scroll = ctx.input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                d
            });
            if scroll != 0.0 {
                dbg_info!("viewer wheel scroll={:.3} zoom={:.4}", scroll, self.zoom);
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
            dbg_info!("viewer double click zoom={:.4}", self.zoom);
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
        } else if self.full_failed.contains_key(path) {
            painter.text(
                avail.center() - Vec2::new(0.0, 18.0),
                Align2::CENTER_CENTER,
                "无法解码这张图片",
                FontId::proportional(15.0),
                dark::TEXT_2,
            );
            let btn_rect = egui::Rect::from_center_size(
                avail.center() + Vec2::new(0.0, 14.0),
                Vec2::new(76.0, 28.0),
            );
            let btn = ui.put(
                btn_rect,
                egui::Button::new(egui::RichText::new("重试").color(dark::TEXT).size(12.0))
                    .fill(dark::PANEL_2)
                    .stroke(egui::Stroke::new(1.0, dark::BORDER))
                    .corner_radius(8),
            );
            if btn.clicked() {
                self.full_failed.remove(path);
                self.full = None;
                let id = self.next_id();
                self.full_pending.insert(path.to_path_buf(), id);
                let _ = self.work_tx.send(Work::Full {
                    path: path.to_path_buf(),
                    request_id: id,
                });
                ctx.request_repaint();
            }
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
        egui::Panel::top("strip")
            .exact_size(116.0)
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
                    .auto_shrink([false, true]);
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
                        if let Some((t, _, _)) = self.thumbs.get(f).cloned() {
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
                                egui::Stroke::new(2.0, pal().accent),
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
        if self.smoke.is_none() {
            config::save(&self.settings);
        }
    }
}

impl eframe::App for ImageBrowser {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let want_dark = match self.settings.theme {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => matches!(ctx.system_theme(), Some(egui::Theme::Dark)),
        };
        if !self.visuals_applied || want_dark != self.theme_dark {
            self.theme_dark = want_dark;
            self.visuals_applied = true;
            ui::tokens::set_dark(want_dark);
            ui::theme::install_theme(&ctx);
            ctx.request_repaint();
        }
        let win = ctx.content_rect();
        if self.smoke.is_none() {
            let new_size = [win.width(), win.height()];
            let mut changed = false;
            if self.settings.window != Some(new_size) {
                self.settings.window = Some(new_size);
                changed = true;
            }
            let outer = ctx.input(|i| i.viewport().outer_rect);
            if let Some(r) = outer {
                let pos = [r.min.x, r.min.y];
                if self.settings.window_pos != Some(pos) {
                    self.settings.window_pos = Some(pos);
                    changed = true;
                }
            }
            if !self.window_pos_checked {
                self.window_pos_checked = true;
                if let (Some(r), Some(screen)) = (
                    outer,
                    ctx.input(|i| i.viewport().native_pixels_per_point)
                        .and_then(platform::virtual_screen_points),
                ) {
                    let size = [r.width(), r.height()];
                    let clamped = crate::config::clamp_window_pos([r.min.x, r.min.y], size, screen);
                    if (clamped[0] - r.min.x).abs() > 0.5 || (clamped[1] - r.min.y).abs() > 0.5 {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                            clamped[0], clamped[1],
                        )));
                    }
                }
            }
            if changed {
                self.settings_dirty = true;
            }
            if self.settings_dirty && self.settings_saved_at.elapsed() >= Duration::from_secs(2) {
                config::save(&self.settings);
                self.settings_dirty = false;
                self.settings_saved_at = Instant::now();
            }
        }
        self.poll_worker(&ctx);
        self.poll_video(&ctx);

        // Recursive search: 250 ms debounce, results replace the grid.
        if self.recursive_search {
            let q = self.filter.trim().to_string();
            let key = (self.current_dir.clone(), q.to_lowercase());
            if q.is_empty() {
                self.search_debounce = None;
                if !self.last_search_key.1.is_empty() {
                    self.last_search_key = (PathBuf::new(), String::new());
                    self.refresh_dir();
                }
            } else if key != self.last_search_key {
                let due = match &self.search_debounce {
                    Some((due, k)) if *k == key => *due,
                    _ => {
                        let due = Instant::now() + Duration::from_millis(250);
                        self.search_debounce = Some((due, key.clone()));
                        due
                    }
                };
                let now = Instant::now();
                if now >= due {
                    self.search_debounce = None;
                    self.last_search_key = key;
                    let generation = self.search_generation.fetch_add(1, Ordering::Relaxed) + 1;
                    let _ = self.search_tx.send(SearchRequest {
                        dir: self.current_dir.clone(),
                        query: q,
                        generation,
                    });
                    self.scanning = true;
                } else {
                    ctx.request_repaint_after(due - now);
                }
            } else {
                self.search_debounce = None;
            }
        } else if !self.last_search_key.1.is_empty() || self.search_debounce.is_some() {
            self.search_debounce = None;
            self.last_search_key = (PathBuf::new(), String::new());
            self.refresh_dir();
        }

        // Lightweight directory watcher (mtime polling) for external changes.
        if !self.scanning
            && self.last_search_key.1.is_empty()
            && self.search_debounce.is_none()
            && self.view_image.is_none()
            && self.rename_target.is_none()
            && self.watch_last.elapsed() >= Duration::from_millis(250)
        {
            self.watch_last = Instant::now();
            if let Some(now) = fs::metadata(io_path(&self.current_dir))
                .ok()
                .and_then(|m| m.modified().ok())
            {
                if let Some(prev) = self.watch_stamp
                    && prev != now
                {
                    self.refresh_dir();
                } else {
                    self.watch_stamp = Some(now);
                }
            }
        }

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
        } else if !ctx.egui_wants_keyboard_input() {
            let mods = ctx.input(|i| i.modifiers);
            let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
            if pressed(Key::A) && (mods.ctrl || mods.command) {
                self.selection_multi = self.filtered_files().into_iter().collect();
                if let Some(first) = self.filtered_files().first() {
                    self.selected = Some(first.clone());
                }
            }
            if pressed(Key::Delete) {
                let paths: Vec<PathBuf> = self
                    .selected_paths()
                    .into_iter()
                    .filter(|p| !is_archive_entry(p))
                    .collect();
                if !paths.is_empty() {
                    self.confirm_delete = Some(paths);
                }
            }
            if pressed(Key::F2)
                && let Some(p) = self.selected.clone()
                && !is_archive_entry(&p)
            {
                let name = p
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.rename_target = Some((p, name));
            }
            if pressed(Key::Backspace) {
                self.go_up();
            }
            if pressed(Key::F5) {
                self.refresh_all();
            }
            if pressed(Key::Enter)
                && let Some(p) = self.selected.clone()
            {
                self.open_path(&p);
            }
            if pressed(Key::Questionmark) || (pressed(Key::Slash) && mods.shift) {
                self.show_help = true;
            }
            if pressed(Key::Escape) {
                if !self.filter.is_empty() {
                    self.filter.clear();
                } else {
                    self.selected = None;
                    self.selection_multi.clear();
                }
            }
            let files = self.filtered_files();
            if !files.is_empty() {
                let cur = self
                    .selected
                    .as_ref()
                    .and_then(|s| files.iter().position(|f| f == s));
                let cols = ((ui.ctx().content_rect().width() * 0.72
                    / (self.grid_size.width() + 24.0))
                    .floor() as usize)
                    .max(1);
                let mut target: Option<usize> = None;
                if pressed(Key::ArrowRight) {
                    target = Some(cur.map(|i| (i + 1).min(files.len() - 1)).unwrap_or(0));
                } else if pressed(Key::ArrowLeft) {
                    target = Some(cur.map(|i| i.saturating_sub(1)).unwrap_or(0));
                } else if pressed(Key::ArrowDown) {
                    target = Some(cur.map(|i| (i + cols).min(files.len() - 1)).unwrap_or(0));
                } else if pressed(Key::ArrowUp) {
                    target = Some(cur.map(|i| i.saturating_sub(cols)).unwrap_or(0));
                }
                if let Some(i) = target {
                    let p = files[i].clone();
                    if mods.shift {
                        self.select_range(&p);
                    } else {
                        self.select_only(&p);
                    }
                }
            }
        }

        if !single {
            self.top_global(ui);
        }

        if single {
            self.detail_strip(ui);
            egui::Panel::bottom("viewer_bar")
                .exact_size(50.0)
                .frame(
                    egui::Frame::default()
                        .fill(dark::PANEL)
                        .inner_margin(egui::Margin::symmetric(12, 6)),
                )
                .show(ui, |ui| {
                    self.viewer_controls(ui);
                });
        } else {
            egui::Panel::left("left")
                .resizable(true)
                .default_size(300.0)
                .min_size(240.0)
                .max_size(400.0)
                .frame(
                    egui::Frame::default()
                        .fill(pal().surface)
                        .inner_margin(egui::Margin::symmetric(10, 8)),
                )
                .show(ui, |ui| {
                    let avail_h = ui.available_height();
                    let w = ui.available_width();
                    let show_preview = self.settings.preview_bar;
                    let img_h = if show_preview {
                        (w * 0.75).min(avail_h * 0.38).max(120.0)
                    } else {
                        0.0
                    };
                    let tree_h = if show_preview {
                        (avail_h - img_h - 132.0).max(160.0)
                    } else {
                        avail_h
                    };
                    let mut area = egui::ScrollArea::vertical()
                        .id_salt("tree_scroll")
                        .auto_shrink([false, false])
                        .max_height(tree_h);
                    let applying = self.tree_scroll_offset.take();
                    if let Some(off) = applying {
                        area = area.vertical_scroll_offset(off);
                    }
                    area.show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        self.tree_sidebar(ui);
                    });
                    if applying.is_some() && self.tree_scroll_to > 0 {
                        self.tree_scroll_to -= 1;
                    }
                    if self.tree_scroll_to > 0 {
                        if let Some(y) = self.tree_scroll_y.take() {
                            let desired = (y - tree_h * 0.5 + 14.0).max(0.0);
                            self.tree_scroll_offset = Some(desired);
                            ui.ctx().request_repaint();
                        }
                    } else {
                        self.tree_scroll_y = None;
                    }
                    if show_preview {
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(4.0);
                        self.preview_under_tree(ui, img_h);
                    }
                });
        }

        let central = if single {
            egui::CentralPanel::default().frame(
                egui::Frame::default()
                    .fill(dark::CANVAS)
                    .inner_margin(egui::Margin::same(0)),
            )
        } else {
            egui::CentralPanel::default()
        };
        central.show(ui, |ui| {
            if single {
                if let Some(p) = self.view_image.clone() {
                    self.single_view(ui, &p);
                }
            } else {
                let mut enable_unsupported = false;
                egui::Panel::bottom("footer")
                    .frame(
                        egui::Frame::default()
                            .fill(pal().surface_2)
                            .inner_margin(egui::Margin::symmetric(12, 5)),
                    )
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let total = self.view_files.len();
                            let selected = self.selection_multi.len();
                            let text = if selected > 1 {
                                format!("{} 个项目 · 已选 {} 项", total, selected)
                            } else if let Some(sel) = &self.selected {
                                format!(
                                    "{} 个项目 · 已选 {}",
                                    total,
                                    sel.file_name().unwrap_or_default().to_string_lossy()
                                )
                            } else {
                                format!("{} 个项目", total)
                            };
                            ui.label(egui::RichText::new(text).size(12.0).color(pal().text_2));
                            if !self.filter.trim().is_empty() {
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "筛选: {} （{} 项）",
                                        self.filter.trim(),
                                        self.filtered_files().len()
                                    ))
                                    .size(12.0)
                                    .color(pal().text_2),
                                );
                            }
                            if self.hidden_unsupported > 0 {
                                ui.separator();
                                let resp = ui.add(
                                    egui::Button::new(
                                        egui::RichText::new(format!(
                                            "另有 {} 个文件未显示（点击显示）",
                                            self.hidden_unsupported
                                        ))
                                        .size(12.0)
                                        .color(pal().text_2),
                                    )
                                    .frame(false),
                                );
                                if resp.clicked() {
                                    enable_unsupported = true;
                                }
                            }
                        });
                    });
                if enable_unsupported {
                    self.settings.show_unsupported = true;
                    self.refresh_dir();
                }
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
        self.show_dialogs(&ctx);
        self.maybe_smoke(&ctx);
    }
}

fn elide_text(text: &str, max_w: f32, font_size: f32) -> String {
    let mut out = String::new();
    let mut w = 0.0;
    for ch in text.chars() {
        let cw = if ch.is_ascii() {
            font_size * 0.56
        } else {
            font_size
        };
        if w + cw > (max_w - 10.0).max(8.0) {
            out.push('…');
            break;
        }
        out.push(ch);
        w += cw;
    }
    out
}

fn format_epoch(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60
    )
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
    let mut smoke_select_first = false;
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
            "--smoke-select-first" => smoke_select_first = true,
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
    let saved_pos = if smoke_out.is_some() {
        None
    } else {
        settings.window_pos
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(if smoke_out.is_some() {
            [1280.0 * smoke_scale, 820.0 * smoke_scale]
        } else {
            default_size
        })
        .with_title("rImageViewer");
    if let Some(pos) = saved_pos {
        viewport = viewport.with_position([pos[0], pos[1]]);
    }
    let options = eframe::NativeOptions {
        viewport,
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
                    select_first: smoke_select_first,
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
