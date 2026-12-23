#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver as XReceiver, Sender as XSender, unbounded};
use eframe::egui;
use egui::{Align2, Key, TextureHandle, TextureOptions, Vec2};

macro_rules! dbg_info {
    ($($arg:tt)*) => {
        crate::dbg_fmt(format_args!($($arg)*))
    };
}

mod i18n;

mod secrets;

mod paths;
use paths::{
    archive_entry_parent, archive_root_dir, io_path, is_archive_entry, is_archive_ext,
    split_archive,
};

mod model;
use model::{FileMetaInfo, GifAnim, GridSize, SortType, ThemePref, Work, WorkResult};

mod media;
use media::is_media_ext;
use media::video::{VideoCmd, VideoEvent, VideoUiState, video_worker};

mod archive;
use archive::ArchiveService;

mod fs_scan;
use fs_scan::{
    ScanRequest, ScanResult, SearchRequest, SearchResult, home_dir, list_subdirs, sort_files,
    spawn_scan_worker, spawn_search_worker,
};

mod platform;

mod file_ops;

mod batch_rename;

mod export;

mod contact_sheet;

mod remote;
mod sftp;
mod smb;
mod webdav;

mod decode;

mod thumbnail;
use thumbnail::{
    MAX_THUMB_CACHE, ThumbDb, db_path, should_skip_failed, spawn_preview_worker, spawn_workers,
};

mod ui;
use ui::tokens::{dark, pal};

mod tile;
use tile::{TileEvent, TileService, ViewerImage};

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
        .open(std::env::temp_dir().join("PikoViewer_debug.log"))
    {
        let _ = writeln!(f, "[{}] {}", log_time(), msg);
    }
}

fn dbg_fmt(args: std::fmt::Arguments) {
    if DEBUG_ENABLED.load(Ordering::Relaxed) {
        dbg_log(&format!("{}", args));
    }
}

pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_string())
}

fn reset_slideshow_after_manual_navigation(bag: &mut Vec<PathBuf>, fade: &mut Option<Instant>) {
    bag.clear();
    *fade = None;
}

pub(crate) fn version_display_with(version: &str, commit: Option<&str>) -> String {
    match commit.map(str::trim).filter(|commit| !commit.is_empty()) {
        Some(commit) => format!("{version}_{commit}"),
        None => version.to_string(),
    }
}

pub(crate) fn version_display() -> String {
    version_display_with(
        env!("CARGO_PKG_VERSION"),
        option_env!("PIKOVIEWER_GIT_COMMIT"),
    )
}

fn export_parent_matches(dest: &Path, current_dir: &Path) -> bool {
    dest.parent().is_some_and(|parent| {
        crate::paths::normalized_key(parent) == crate::paths::normalized_key(current_dir)
    })
}

fn viewer_shortcuts_blocked(export_dialog: bool, contact_sheet: bool, batch_rename: bool) -> bool {
    export_dialog || contact_sheet || batch_rename
}

#[allow(clippy::too_many_arguments)]
fn browser_shortcuts_blocked(
    new_folder: bool,
    pending_paste: bool,
    confirm_delete: bool,
    rename: bool,
    help: bool,
    about: bool,
    batch_rename: bool,
    export_dialog: bool,
    contact_sheet: bool,
) -> bool {
    new_folder
        || pending_paste
        || confirm_delete
        || rename
        || help
        || about
        || batch_rename
        || export_dialog
        || contact_sheet
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SmokeAction {
    None,
    BatchRename,
    Compare,
    Crop,
    ExportDialog,
    ContactSheet,
}

struct Smoke {
    path: PathBuf,
    scale: f32,
    open_single: bool,
    open_archive: bool,
    select_first: bool,
    settings_smb: bool,
    action: SmokeAction,
    opened: bool,
    scale_applied: bool,
    action_applied: bool,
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
    full: Option<ViewerImage>,
    tile_tx: TileService,
    tile_rx: XReceiver<TileEvent>,
    icons: ui::theme::Icons,
    logo_tex: TextureHandle,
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
    thumb_stamp_cache: HashMap<PathBuf, (Instant, (u64, u64))>,
    thumb_order: VecDeque<PathBuf>,
    full_pending: HashMap<PathBuf, u64>,
    full_failed: HashMap<PathBuf, Instant>,
    gif_failed: HashSet<PathBuf>,
    previews: HashMap<PathBuf, TextureHandle>,
    preview_pending: HashMap<PathBuf, u64>,
    preview_failed: HashMap<PathBuf, (u64, u64)>,
    meta_cache: Option<(PathBuf, (u64, u64), FileMetaInfo)>,
    copy_tx: XSender<Result<(), String>>,
    copy_rx: XReceiver<Result<(), String>>,
    file_clipboard: Option<file_ops::FileClipboard>,
    new_folder_name: Option<String>,
    new_folder_error: Option<String>,
    pending_paste: Option<file_ops::PastePlan>,
    file_op_running: bool,
    file_op_tx: XSender<file_ops::FileOpDone>,
    file_op_rx: XReceiver<file_ops::FileOpDone>,
    compare: Option<ui::compare::CompareState>,
    compare_tx: XSender<ui::compare::CompareEvent>,
    compare_rx: XReceiver<ui::compare::CompareEvent>,
    export_dialog: Option<ui::export_dialog::ExportDialog>,
    contact_sheet_dialog: Option<ui::contact_sheet::ContactSheetDialog>,
    export_running: bool,
    export_tx: XSender<export::ExportTask>,
    export_rx: XReceiver<export::ExportOutcome>,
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
    font_warning: Option<ui::fonts::FontWarning>,
    pan: Vec2,
    magnifier_pos: Option<egui::Pos2>,
    region_drag: Option<(egui::Pos2, egui::Pos2)>,
    region_pan_suppressed: bool,
    crop_mode: Option<ui::viewer::CropModeState>,
    rotation: u16,
    flip_h: bool,
    flip_v: bool,
    fullscreen: bool,
    slideshow_last: Option<Instant>,
    slideshow_bag: Vec<PathBuf>,
    slideshow_fade_start: Option<Instant>,
    wheel_nav_accum: f32,
    show_info: bool,
    strip_last_image: Option<PathBuf>,
    selection_multi: HashSet<PathBuf>,
    selection_anchor: Option<PathBuf>,
    rename_target: Option<(PathBuf, String)>,
    batch_rename: Option<ui::batch_rename::BatchRenameUi>,
    confirm_delete: Option<Vec<PathBuf>>,
    show_settings: bool,
    show_help: bool,
    show_about: bool,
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
    favorites_open: bool,
    remote_pending_navigate: Option<PathBuf>,
    editor_name: String,
    editor_command: String,
    editor_args: String,
    remote_form: ui::settings::RemoteForm,
    remote_connect_tx: XSender<remote::ConnectResult>,
    remote_connect_rx: XReceiver<remote::ConnectResult>,
    remote_meta_tx: XSender<(PathBuf, (u64, u64), FileMetaInfo)>,
    remote_meta_rx: XReceiver<(PathBuf, (u64, u64), FileMetaInfo)>,
    remote_meta_pending: HashSet<PathBuf>,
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
        ui::tokens::set_font_scale(settings.font_scale);
        let font_warning = ui::fonts::install_fonts(ctx, &settings.ui_font);
        ui::theme::install_theme(ctx);
        let icons = ui::theme::install_icons(ctx);
        let logo_tex = ui::theme::install_logo(ctx);

        let archive = ArchiveService::new();
        let (tile_tx, tile_rx) = tile::spawn_tiler(archive.clone());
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
        let (copy_tx, copy_rx) = unbounded();
        let (file_op_tx, file_op_rx) = unbounded();
        let (compare_tx, compare_rx) = unbounded();
        let (export_req_tx, export_req_rx) = unbounded();
        let (export_res_tx, export_res_rx) = unbounded();
        export::spawn_export_worker(export_req_rx, export_res_tx, ctx.clone());
        let (remote_connect_tx, remote_connect_rx) = unbounded();
        let (remote_meta_tx, remote_meta_rx) = unbounded();

        let (video_cmd_tx, video_cmd_rx) = unbounded();
        let (video_ev_tx, video_ev_rx) = unbounded();
        thread::Builder::new()
            .name("video-worker".into())
            .spawn(move || video_worker(video_cmd_rx, video_ev_tx))
            .ok();

        let home = home_dir();
        let pics = platform::pictures_dir();
        let fallback = if pics.is_dir() { pics } else { home };
        let start = settings
            .remember_last_dir
            .then(|| {
                settings
                    .last_dir
                    .clone()
                    .filter(|p| crate::paths::is_dir(p))
            })
            .flatten()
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
            tile_tx,
            tile_rx,
            icons,
            logo_tex,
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
            thumb_stamp_cache: HashMap::new(),
            thumb_order: VecDeque::new(),
            full_pending: HashMap::new(),
            full_failed: HashMap::new(),
            gif_failed: HashSet::new(),
            previews: HashMap::new(),
            preview_pending: HashMap::new(),
            preview_failed: HashMap::new(),
            meta_cache: None,
            copy_tx,
            copy_rx,
            file_clipboard: None,
            new_folder_name: None,
            new_folder_error: None,
            pending_paste: None,
            file_op_running: false,
            file_op_tx,
            file_op_rx,
            compare: None,
            compare_tx,
            compare_rx,
            export_dialog: None,
            contact_sheet_dialog: None,
            export_running: false,
            export_tx: export_req_tx,
            export_rx: export_res_rx,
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
            font_warning,
            pan: Vec2::ZERO,
            magnifier_pos: None,
            region_drag: None,
            region_pan_suppressed: false,
            crop_mode: None,
            rotation: 0,
            flip_h: false,
            flip_v: false,
            fullscreen: false,
            slideshow_last: None,
            slideshow_bag: Vec::new(),
            slideshow_fade_start: None,
            wheel_nav_accum: 0.0,
            show_info: false,
            strip_last_image: None,
            selection_multi: HashSet::new(),
            selection_anchor: None,
            rename_target: None,
            batch_rename: None,
            confirm_delete: None,
            show_settings: false,
            show_help: false,
            show_about: false,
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
            favorites_open: true,
            remote_pending_navigate: None,
            editor_name: String::new(),
            editor_command: String::new(),
            editor_args: String::new(),
            remote_form: ui::settings::RemoteForm::default(),
            remote_connect_tx,
            remote_connect_rx,
            remote_meta_tx,
            remote_meta_rx,
            remote_meta_pending: HashSet::new(),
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
        self.drives = platform::filesystem_roots();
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
        self.selection_multi.clear();
        self.selection_anchor = None;
        self.full = None;
        self.full_pending.clear();
        self.full_failed.clear();
        self.tile_tx.close();
        self.preview_pending.clear();
        self.preview_failed.clear();
        self.meta_cache = None;
        self.previews.clear();
        self.preview_order.clear();
        self.reset_gif();
        self.reset_video();
        let generation = self.dir_gen;
        let dir = self.current_dir.clone();
        self.search_generation.fetch_add(1, Ordering::Relaxed);
        self.last_search_key = (PathBuf::new(), String::new());
        self.search_debounce = None;
        self.watch_stamp = if remote::is_remote_path(&dir) {
            None
        } else {
            fs::metadata(io_path(&dir))
                .ok()
                .and_then(|m| m.modified().ok())
        };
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
        self.thumb_stamp_cache.clear();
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
        self.settings_dirty = true;
        let comps = if remote::is_remote_path(path) {
            remote::session_path_components(path)
        } else {
            crate::paths::fs_path_components(path)
        };
        for comp in comps {
            self.tree_state.insert(comp, true);
        }
        self.tree_scroll_to = 2;
        self.selected = None;
        self.selection_multi.clear();
        self.selection_anchor = None;
        self.view_image = None;
        self.zoom = 1.0;
        self.thumb_pending.clear();
        self.reset_gif();
        self.refresh_dir();
    }

    fn go_up(&mut self) {
        if remote::is_remote_path(&self.current_dir) {
            if let Some(parent) = remote::parent(&self.current_dir)
                && remote::has_session_for(&parent)
            {
                self.navigate(&parent);
            }
            return;
        }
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
                let target = crate::paths::archive_join_inner(&archive, &parent_inner);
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
        let Some(meta) = crate::paths::file_stat(path) else {
            return (0, 0);
        };
        let mtime = meta
            .modified
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        (mtime, meta.len)
    }

    fn thumb_stamp_cached(&mut self, path: &Path, now: Instant) -> (u64, u64) {
        if let Some((when, stamp)) = self.thumb_stamp_cache.get(path)
            && now.duration_since(*when) < Duration::from_secs(1)
        {
            return *stamp;
        }
        let stamp = Self::thumb_stamp(path);
        self.thumb_stamp_cache
            .insert(path.to_path_buf(), (now, stamp));
        stamp
    }

    fn file_meta(&mut self, path: &Path, ctx: &egui::Context) -> FileMetaInfo {
        let stamp = Self::thumb_stamp(path);
        if let Some((p, st, meta)) = &self.meta_cache
            && p == path
            && *st == stamp
        {
            return meta.clone();
        }
        if remote::is_remote_path(path) {
            if !self.remote_meta_pending.contains(path) {
                self.remote_meta_pending.insert(path.to_path_buf());
                let p = path.to_path_buf();
                let tx = self.remote_meta_tx.clone();
                let ctx = ctx.clone();
                let _ = thread::Builder::new()
                    .name("smb-meta".into())
                    .spawn(move || {
                        let meta = decode::collect_file_meta(&p);
                        let _ = tx.send((p, stamp, meta));
                        ctx.request_repaint();
                    });
            }
            let cached = remote::cached_metadata(path);
            return FileMetaInfo {
                dims: None,
                size: cached.as_ref().map(|m| m.len),
                modified_secs: cached
                    .and_then(|m| m.modified)
                    .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs()),
                exif: None,
                hint: None,
            };
        }
        let meta = decode::collect_file_meta(path);
        self.meta_cache = Some((path.to_path_buf(), stamp, meta.clone()));
        meta
    }

    fn forget_thumb(&mut self, path: &Path) {
        let key = thumbnail::path_key(path);
        self.forget_thumb_key(path, &key);
    }

    fn forget_thumb_key(&mut self, path: &Path, db_key: &str) {
        self.thumbs.remove(path);
        self.thumb_order.retain(|p| p != path);
        self.thumb_failed.remove(path);
        self.thumb_pending.remove(path);
        self.thumb_stamp_cache.remove(path);
        self.previews.remove(path);
        self.preview_failed.remove(path);
        if self.meta_cache.as_ref().is_some_and(|(p, _, _)| p == path) {
            self.meta_cache = None;
        }
        if let Some(db) = &self._db {
            db.delete_path(db_key);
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
            let stamp = self.thumb_stamp_cached(f, now);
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
        if remote::is_remote_path(&self.current_dir) {
            return remote::parent(path).as_deref() == Some(self.current_dir.as_path());
        }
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
                        ctx.request_repaint();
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
                match img {
                    Ok(ci) => {
                        self.preview_failed.remove(&path);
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
                    }
                    Err(_) => {
                        let stamp = Self::thumb_stamp(&path);
                        self.preview_failed.insert(path, stamp);
                    }
                }
                ctx.request_repaint();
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
                        ctx.request_repaint();
                    }
                }
            }
        }
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        self.poll_remote_meta(ctx);
        self.poll_remote_connect(ctx);
        self.poll_copy_results(ctx);
        self.poll_file_ops_results(ctx);
        self.poll_compare_results(ctx);
        self.poll_export_results(ctx);
        self.poll_tree_results(ctx);
        self.poll_search_results(ctx);
        self.poll_scan_results(ctx);
        self.poll_decode_results(ctx);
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

    fn poll_remote_meta(&mut self, ctx: &egui::Context) {
        while let Ok((path, stamp, meta)) = self.remote_meta_rx.try_recv() {
            self.remote_meta_pending.remove(&path);
            if self.selected.as_ref() == Some(&path) || self.view_image.as_ref() == Some(&path) {
                self.meta_cache = Some((path, stamp, meta));
            }
            ctx.request_repaint();
        }
    }

    fn poll_remote_connect(&mut self, ctx: &egui::Context) {
        while let Ok(res) = self.remote_connect_rx.try_recv() {
            self.remote_form.busy = false;
            let label = res.conn.protocol_label();
            match res.result {
                Ok(()) => {
                    self.handle_remote_connected(res.conn, res.save);
                    self.settings_dirty = true;
                }
                Err(e) => {
                    self.remote_pending_navigate = None;
                    self.toast = Some((
                        crate::i18n::tf("{} 连接失败：{}", &[label, &e]),
                        Instant::now(),
                    ));
                    self.remote_form.error = Some(e);
                }
            }
            ctx.request_repaint();
        }
    }

    fn handle_remote_connected(&mut self, conn: remote::RemoteConnection, save: bool) {
        let mut conn = conn.normalized();
        let label = conn.protocol_label();
        let mut save_error = None;
        if save {
            match conn.with_persisted_credentials() {
                Ok(stored) => {
                    conn = stored;
                    match &conn {
                        remote::RemoteConnection::Smb(c) => {
                            let key = c.key();
                            if let Some(slot) = self
                                .settings
                                .smb_connections
                                .iter_mut()
                                .find(|x| x.key() == key)
                            {
                                *slot = c.clone();
                            } else {
                                self.settings.smb_connections.push(c.clone());
                            }
                        }
                        remote::RemoteConnection::WebDav(c) => {
                            let key = c.key();
                            if let Some(slot) = self
                                .settings
                                .webdav_connections
                                .iter_mut()
                                .find(|x| x.key() == key)
                            {
                                *slot = c.clone();
                            } else {
                                self.settings.webdav_connections.push(c.clone());
                            }
                        }
                        remote::RemoteConnection::Sftp(c) => {
                            let key = c.key();
                            if let Some(slot) = self
                                .settings
                                .sftp_connections
                                .iter_mut()
                                .find(|x| x.key() == key)
                            {
                                *slot = c.clone();
                            } else {
                                self.settings.sftp_connections.push(c.clone());
                            }
                        }
                    }
                    if let Err(e) = config::save(&self.settings) {
                        save_error = Some(crate::i18n::tf("保存设置失败：{}", &[&e]));
                    }
                }
                Err(e) => {
                    save_error = Some(crate::i18n::tf("无法将密码保存到系统凭据库：{}", &[&e]));
                }
            }
        }
        self.settings_dirty = true;
        self.remote_form.error = save_error.clone();
        self.remote_form.busy = false;
        if self.remote_form.form_key().as_deref() == Some(conn.key().as_str()) {
            self.remote_form.clear_inputs();
        }
        self.rebuild_drives();
        self.subdirs_clear();
        if let Some(target) = self.remote_pending_navigate.take()
            && target == conn.root_path()
        {
            self.navigate(&target);
        }
        self.toast = Some(match save_error {
            Some(err) => (err, Instant::now()),
            None => (
                crate::i18n::tf("已连接 {} {}", &[label, &conn.display_path()]),
                Instant::now(),
            ),
        });
    }

    fn poll_copy_results(&mut self, ctx: &egui::Context) {
        while let Ok(res) = self.copy_rx.try_recv() {
            self.toast = Some(match res {
                Ok(()) => (crate::i18n::t("已复制图片"), Instant::now()),
                Err(e) => (crate::i18n::tf("复制失败: {}", &[&e]), Instant::now()),
            });
            ctx.request_repaint();
        }
    }

    fn poll_file_ops_results(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.file_op_rx.try_recv() {
            self.file_op_running = false;
            if done.cut {
                self.file_clipboard = None;
            }
            let out = &done.outcome;
            let msg = if !out.errors.is_empty() {
                crate::i18n::tf(
                    "文件操作部分失败（失败 {} 项）：{}",
                    &[&out.errors.len().to_string(), &out.errors[0]],
                )
            } else if out.skipped > 0 {
                crate::i18n::tf(
                    "文件操作完成：复制 {} 项，移动 {} 项，跳过 {} 项",
                    &[
                        &out.copied.to_string(),
                        &out.moved.to_string(),
                        &out.skipped.to_string(),
                    ],
                )
            } else if out.copied > 0 {
                crate::i18n::tf("已复制 {} 项", &[&out.copied.to_string()])
            } else if out.moved > 0 {
                crate::i18n::tf("已移动 {} 项", &[&out.moved.to_string()])
            } else {
                crate::i18n::tf(
                    "文件操作完成：复制 {} 项，移动 {} 项，跳过 {} 项",
                    &["0", "0", "0"],
                )
            };
            self.toast = Some((msg, Instant::now()));
            if self.current_dir == done.dest {
                self.refresh_dir();
            }
            ctx.request_repaint();
        }
    }

    fn poll_export_results(&mut self, ctx: &egui::Context) {
        while let Ok(out) = self.export_rx.try_recv() {
            self.export_running = false;
            let export::ExportOutcome {
                dest,
                kind,
                result,
                warning,
            } = out;
            match (kind, result) {
                (export::ExportKind::Image, Ok(())) => {
                    self.export_dialog = None;
                    let msg = warning.unwrap_or_else(|| crate::i18n::t("已导出"));
                    self.toast = Some((msg, Instant::now()));
                    if export_parent_matches(&dest, &self.current_dir) {
                        self.refresh_dir();
                    }
                }
                (export::ExportKind::ContactSheet, Ok(())) => {
                    self.contact_sheet_dialog = None;
                    let msg = warning.unwrap_or_else(|| crate::i18n::t("已导出联系表"));
                    self.toast = Some((msg, Instant::now()));
                    if export_parent_matches(&dest, &self.current_dir) {
                        self.refresh_dir();
                    }
                }
                (export::ExportKind::Image, Err(e)) => {
                    if let Some(dialog) = self.export_dialog.as_mut() {
                        dialog.error = Some(e);
                        dialog.confirm_overwrite = false;
                    } else {
                        self.toast = Some((e, Instant::now()));
                    }
                }
                (export::ExportKind::ContactSheet, Err(e)) => {
                    if let Some(dialog) = self.contact_sheet_dialog.as_mut() {
                        dialog.error = Some(e);
                        dialog.confirm_overwrite = false;
                    } else {
                        self.toast = Some((e, Instant::now()));
                    }
                }
            }
            ctx.request_repaint();
        }
    }

    fn poll_tree_results(&mut self, ctx: &egui::Context) {
        while let Ok((generation, path, subs)) = self.tree_rx.try_recv() {
            if generation == self.tree_gen {
                self.subdirs_loading.remove(&path);
                self.subdirs.insert(path, subs);
                ctx.request_repaint();
            }
        }
    }

    fn poll_search_results(&mut self, ctx: &egui::Context) {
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
    }

    fn poll_scan_results(&mut self, ctx: &egui::Context) {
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
                self.selection_multi.retain(|p| self.view_files.contains(p));
                if let Some(sel) = &self.selected
                    && !self.view_files.contains(sel)
                {
                    self.selected = None;
                }
                if self.selection_multi.is_empty() {
                    self.selection_anchor = None;
                }
                dbg_info!(
                    "scan result: dir={:?} files={} dirs={}",
                    sr.dir,
                    self.view_files.len(),
                    self.view_dirs.len()
                );
                self.maybe_advance_smoke_after_scan();
                ctx.request_repaint();
            }
        }
    }

    fn maybe_advance_smoke_after_scan(&mut self) {
        let Some((false, open_archive, open_single, select_first)) = self
            .smoke
            .as_ref()
            .map(|s| (s.opened, s.open_archive, s.open_single, s.select_first))
        else {
            return;
        };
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

    fn poll_decode_results(&mut self, ctx: &egui::Context) {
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
    }

    fn run_smoke_action(&mut self, ctx: &egui::Context, action: SmokeAction) -> bool {
        let media: Vec<PathBuf> = self
            .view_files
            .iter()
            .filter(|p| !self.view_dirs.contains(*p) && is_media_ext(p))
            .cloned()
            .collect();
        let static_media: Vec<PathBuf> = media
            .iter()
            .filter(|p| !crate::media::is_gif(p) && !crate::media::is_video_ext(p))
            .cloned()
            .collect();
        let exportable_media: Vec<PathBuf> = media
            .iter()
            .filter(|p| crate::export::is_exportable_source(p))
            .cloned()
            .collect();
        match action {
            SmokeAction::None => true,
            SmokeAction::BatchRename => {
                let chosen: Vec<PathBuf> = media.into_iter().take(2).collect();
                assert!(
                    !chosen.is_empty(),
                    "smoke batch rename requires at least one local media file"
                );
                self.selection_multi = chosen.iter().cloned().collect();
                self.selected = chosen.first().cloned();
                self.open_batch_rename_dialog(ctx);
                assert!(
                    self.batch_rename.is_some(),
                    "batch rename dialog did not open"
                );
                true
            }
            SmokeAction::Compare => {
                let paths: Vec<PathBuf> = static_media.into_iter().take(2).collect();
                assert!(
                    paths.len() >= 2,
                    "smoke compare requires at least two static image files"
                );
                self.open_compare(paths, ctx);
                assert!(self.compare.is_some(), "compare mode did not open");
                true
            }
            SmokeAction::Crop => {
                let Some(first) = exportable_media.into_iter().next() else {
                    panic!("smoke crop requires an exportable local image");
                };
                if self.view_image.as_ref() != Some(&first) {
                    self.open_viewer(first);
                    return false;
                }
                if self.full.as_ref().is_some_and(|d| d.path == first) {
                    self.enter_crop_mode(ctx);
                    assert!(self.crop_mode.is_some(), "crop mode did not open");
                    return true;
                }
                false
            }
            SmokeAction::ExportDialog => {
                let Some(first) = exportable_media.into_iter().next() else {
                    panic!("smoke export requires an exportable local image");
                };
                self.open_export_dialog_for(
                    first.clone(),
                    ui::export_dialog::ExportDialogMode::SaveAs,
                    crate::decode::oriented_dimensions(&first),
                );
                assert!(self.export_dialog.is_some(), "export dialog did not open");
                true
            }
            SmokeAction::ContactSheet => {
                let chosen: Vec<PathBuf> = exportable_media.into_iter().take(2).collect();
                assert!(
                    !chosen.is_empty(),
                    "smoke contact sheet requires an exportable local image"
                );
                self.selection_multi = chosen.iter().cloned().collect();
                self.selected = chosen.first().cloned();
                self.open_contact_sheet_dialog(ctx);
                assert!(
                    self.contact_sheet_dialog.is_some(),
                    "contact sheet dialog did not open"
                );
                true
            }
        }
    }

    fn maybe_smoke(&mut self, ctx: &egui::Context) {
        let pending = self.scanning
            || !self.thumb_pending.is_empty()
            || !self.preview_pending.is_empty()
            || !self.full_pending.is_empty()
            || self
                .full
                .as_ref()
                .map(|d| !d.tile_pending.is_empty())
                .unwrap_or(false)
            || !self.gif_pending.is_empty()
            || self.video_open_pending.is_some()
            || self.compare.as_ref().is_some_and(|state| state.pending > 0);
        let action = {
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
            if smoke.action_applied {
                SmokeAction::None
            } else {
                smoke.action
            }
        };
        if action != SmokeAction::None {
            if self.run_smoke_action(ctx, action)
                && let Some(smoke) = &mut self.smoke
            {
                smoke.action_applied = true;
            }
            ctx.request_repaint();
            return;
        }
        let Some(smoke) = &mut self.smoke else {
            return;
        };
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
        self.full = None;
        self.full_pending.clear();
        self.full_failed.remove(&p);
        self.tile_tx.close();
        self.selection_multi.clear();
        self.selection_multi.insert(p.clone());
        self.selection_anchor = Some(p.clone());
        self.view_image = Some(p.clone());
        self.selected = Some(p);
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.rotation = 0;
        self.flip_h = false;
        self.flip_v = false;
        self.wheel_nav_accum = 0.0;
        self.magnifier_pos = None;
        self.region_drag = None;
        self.region_pan_suppressed = false;
        self.crop_mode = None;
    }

    fn viewer_media(&self) -> Vec<PathBuf> {
        self.view_files
            .iter()
            .filter(|f| !self.view_dirs.contains(*f) && is_media_ext(f))
            .cloned()
            .collect()
    }

    fn open_viewer_manual(&mut self, p: PathBuf) {
        reset_slideshow_after_manual_navigation(
            &mut self.slideshow_bag,
            &mut self.slideshow_fade_start,
        );
        self.open_viewer(p);
    }

    fn next_image(&mut self, delta: isize) {
        let media = self.viewer_media();
        if media.is_empty() {
            return;
        }
        let cur = self.view_image.clone().or_else(|| self.selected.clone());
        let pos = cur.and_then(|c| media.iter().position(|f| f == &c));
        let ni = match pos {
            Some(i) => ((i as isize + delta).rem_euclid(media.len() as isize)) as usize,
            None => 0,
        };
        self.open_viewer_manual(media[ni].clone());
    }

    fn toggle_slideshow(&mut self) {
        if self.slideshow_last.is_some() {
            self.slideshow_last = None;
        } else {
            self.slideshow_last = Some(Instant::now());
        }
        self.slideshow_bag.clear();
        self.slideshow_fade_start = None;
    }

    fn fill_slideshow_bag(&mut self) {
        let media = self.viewer_media();
        let now_seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        let path_seed = self
            .view_image
            .as_ref()
            .and_then(|p| p.to_str())
            .map(|s| {
                s.bytes()
                    .fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64))
            })
            .unwrap_or(0);
        self.slideshow_bag = crate::model::shuffled_excluding(
            &media,
            self.view_image.as_deref(),
            now_seed.wrapping_add(path_seed),
        );
    }

    fn slideshow_advance(&mut self) {
        if !self.settings.slideshow_shuffle {
            self.next_image(1);
            self.slideshow_fade_start = Some(Instant::now());
            return;
        }
        if self.slideshow_bag.is_empty() {
            self.fill_slideshow_bag();
        }
        if let Some(next) = self.slideshow_bag.pop() {
            self.open_viewer(next);
            self.slideshow_fade_start = Some(Instant::now());
        }
    }

    fn next_folder(&mut self, delta: isize) {
        if let Some(target) = crate::fs_scan::sibling_folder(&self.current_dir, delta)
            && target != self.current_dir
        {
            self.navigate(&target);
        }
    }

    pub(crate) fn save_settings_with_feedback(&mut self) -> bool {
        match config::save(&self.settings) {
            Ok(()) => {
                self.settings_dirty = false;
                true
            }
            Err(e) => {
                self.toast = Some((crate::i18n::tf("保存设置失败：{}", &[&e]), Instant::now()));
                false
            }
        }
    }

    fn sync_window_state(&mut self, ctx: &egui::Context) {
        let want_dark = match self.settings.theme {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => matches!(ctx.system_theme(), Some(egui::Theme::Dark)),
        };
        if !self.visuals_applied || want_dark != self.theme_dark {
            self.theme_dark = want_dark;
            self.visuals_applied = true;
            ui::tokens::set_dark(want_dark);
            ui::theme::install_theme(ctx);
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
                let _ = self.save_settings_with_feedback();
                self.settings_saved_at = Instant::now();
            }
        }
    }

    fn update_search_and_watcher(&mut self, ctx: &egui::Context) {
        // Recursive search: 250 ms debounce, results replace the grid.
        let smb_dir = remote::is_remote_path(&self.current_dir);
        if self.settings.recursive_search && !smb_dir {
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
        if !smb_dir
            && !self.scanning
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
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        if self.batch_rename.is_some()
            || self.export_dialog.is_some()
            || self.contact_sheet_dialog.is_some()
        {
            return;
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
            if crate::paths::is_dir(&p) {
                self.navigate(&p);
            } else if crate::paths::is_file(&p) {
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
    }

    fn handle_viewer_keys(&mut self, ctx: &egui::Context) {
        if viewer_shortcuts_blocked(
            self.export_dialog.is_some(),
            self.contact_sheet_dialog.is_some(),
            self.batch_rename.is_some(),
        ) {
            return;
        }
        let mods = ctx.input(|i| i.modifiers);
        let plain = !(mods.ctrl || mods.command || mods.alt);
        let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
        if self.crop_mode.is_some() {
            if pressed(Key::Escape) {
                self.crop_mode = None;
            }
            if pressed(Key::Enter) {
                self.open_export_from_crop(ctx);
            }
            return;
        }
        if pressed(Key::Escape) {
            if self.region_drag.take().is_some() {
                self.magnifier_pos = None;
                self.region_pan_suppressed = true;
            } else if self.fullscreen {
                self.toggle_fullscreen(ctx);
            } else {
                self.close_viewer(ctx);
            }
        }
        if pressed(Key::F11) || pressed(Key::F) {
            self.toggle_fullscreen(ctx);
        }
        if pressed(Key::Plus) || pressed(Key::Equals) {
            self.zoom *= 1.25;
        }
        if pressed(Key::Minus) {
            self.zoom /= 1.25;
        }
        if plain && pressed(Key::Num0) {
            self.zoom = 1.0;
            self.pan = Vec2::ZERO;
        }
        if plain && pressed(Key::Num1) {
            self.zoom = 1.0 / self.last_fit.max(0.001);
            self.pan = Vec2::ZERO;
        }
        if plain && pressed(Key::A) {
            self.zoom = 1.0 / self.last_fit.max(0.001);
            self.pan = Vec2::ZERO;
        }
        if plain && pressed(Key::B) {
            self.zoom = 1.0;
            self.pan = Vec2::ZERO;
        }
        if plain && pressed(Key::R) {
            self.rotation = (self.rotation + 1) % 4;
        }
        if plain && pressed(Key::L) {
            self.rotation = (self.rotation + 3) % 4;
        }
        if plain && pressed(Key::H) {
            self.flip_h = !self.flip_h;
        }
        if plain && pressed(Key::V) {
            self.flip_v = !self.flip_v;
        }
        if plain && pressed(Key::I) {
            self.show_info = !self.show_info;
        }
        if plain && pressed(Key::S) {
            self.open_export_save_dialog(ctx);
        }
        if plain && pressed(Key::X) {
            self.enter_crop_mode(ctx);
        }
        if plain
            && pressed(Key::E)
            && let Some(path) = self.view_image.clone()
        {
            if let Some(editor) = self.settings.external_editors.first().cloned() {
                if let Err(e) = crate::platform::open_with_editor(&path, &editor) {
                    self.toast = Some((
                        crate::i18n::tf("启动外部编辑器失败：{}", &[&e]),
                        Instant::now(),
                    ));
                }
            } else {
                self.toast = Some((crate::i18n::t("尚未配置外部编辑器"), Instant::now()));
            }
        }
        if plain && pressed(Key::Space) {
            self.toggle_slideshow();
        }
        if plain && pressed(Key::Home) {
            let media = self.viewer_media();
            if let Some(first) = media.first().cloned() {
                self.open_viewer_manual(first);
            }
        }
        if plain && pressed(Key::End) {
            let media = self.viewer_media();
            if let Some(last) = media.last().cloned() {
                self.open_viewer_manual(last);
            }
        }
        if plain && pressed(Key::PageUp) {
            self.next_image(-1);
        }
        if plain && pressed(Key::PageDown) {
            self.next_image(1);
        }
        if mods.alt && pressed(Key::ArrowLeft) {
            self.next_folder(-1);
        } else if mods.alt && pressed(Key::ArrowRight) {
            self.next_folder(1);
        } else if plain && pressed(Key::ArrowRight) {
            self.next_image(1);
        } else if plain && pressed(Key::ArrowLeft) {
            self.next_image(-1);
        }
        if let Some(last) = self.slideshow_last {
            let interval = Duration::from_millis(self.settings.slide_interval_ms.max(500));
            let now = Instant::now();
            if now.duration_since(last) >= interval {
                self.slideshow_advance();
                self.slideshow_last = Some(now);
            } else {
                ctx.request_repaint_after(interval.saturating_sub(now.duration_since(last)));
            }
        }
    }

    fn handle_browser_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if browser_shortcuts_blocked(
            self.new_folder_name.is_some(),
            self.pending_paste.is_some(),
            self.confirm_delete.is_some(),
            self.rename_target.is_some(),
            self.show_help,
            self.show_about,
            self.batch_rename.is_some(),
            self.export_dialog.is_some(),
            self.contact_sheet_dialog.is_some(),
        ) {
            return;
        }
        let mods = ctx.input(|i| i.modifiers);
        let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
        let ctrl = mods.ctrl || mods.command;
        if ctrl && mods.shift && pressed(Key::N) {
            if crate::paths::is_local_dir(&self.current_dir) {
                self.new_folder_name = Some(String::new());
                self.new_folder_error = None;
            } else {
                self.toast = Some((crate::i18n::t("仅支持本地文件夹"), Instant::now()));
            }
        }
        if ctrl && pressed(Key::C) {
            let paths = self.selected_paths();
            self.set_file_clipboard(paths, false);
        }
        if ctrl && pressed(Key::X) {
            let paths = self.selected_paths();
            self.set_file_clipboard(paths, true);
        }
        if ctrl && pressed(Key::V) {
            self.start_paste(ctx);
        }
        if pressed(Key::A) && ctrl {
            self.selection_multi = self.filtered_files().into_iter().collect();
            if let Some(first) = self.filtered_files().first() {
                self.selected = Some(first.clone());
            }
        }
        if !ctrl && !mods.alt && pressed(Key::P) {
            self.open_compare_from_selection(ctx);
        }
        if pressed(Key::Delete) {
            let paths: Vec<PathBuf> = self
                .selected_paths()
                .into_iter()
                .filter(|p| !is_archive_entry(p) && !remote::is_remote_path(p))
                .collect();
            if !paths.is_empty() {
                if self.settings.confirm_delete {
                    self.confirm_delete = Some(paths);
                } else {
                    self.apply_delete(&paths);
                }
            }
        }
        if pressed(Key::F2) {
            let selected: HashSet<PathBuf> = if self.selection_multi.is_empty() {
                self.selected.iter().cloned().collect()
            } else {
                self.selection_multi.clone()
            };
            let candidates =
                crate::batch_rename::batch_rename_candidates(&self.filtered_files(), &selected);
            if candidates.len() >= 2 {
                self.open_batch_rename_dialog(ctx);
            } else if let Some(p) = self.selected.clone()
                && !is_archive_entry(&p)
                && !remote::is_remote_path(&p)
            {
                let name = p
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.rename_target = Some((p, name));
            }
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
            let cols = ((ctx.content_rect().width() * 0.72 / (self.grid_size.width() + 24.0))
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

    fn draw_browser_sidebar(&mut self, ui: &mut egui::Ui) {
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
                let mut img_h = if show_preview {
                    (w * 0.75).min(avail_h * 0.38).max(120.0)
                } else {
                    0.0
                };
                let meta_h = if show_preview {
                    self.preview_meta_height(ui, w)
                } else {
                    0.0
                };
                if show_preview {
                    let max_img_h =
                        (avail_h - meta_h - crate::ui::browse::PREVIEW_CHROME_HEIGHT - 160.0)
                            .max(80.0);
                    img_h = img_h.min(max_img_h);
                }
                let tree_h = if show_preview {
                    (avail_h - img_h - meta_h - crate::ui::browse::PREVIEW_CHROME_HEIGHT).max(160.0)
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
                    self.preview_under_tree(ui, img_h, meta_h);
                }
            });
    }

    fn draw_footer(&mut self, ui: &mut egui::Ui) {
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
                        crate::i18n::tf(
                            "{} 个项目 · 已选 {} 项",
                            &[&total.to_string(), &selected.to_string()],
                        )
                    } else if let Some(sel) = &self.selected {
                        crate::i18n::tf(
                            "{} 个项目 · 已选 {}",
                            &[
                                &total.to_string(),
                                &sel.file_name().unwrap_or_default().to_string_lossy(),
                            ],
                        )
                    } else {
                        crate::i18n::tf("{} 个项目", &[&total.to_string()])
                    };
                    ui.label(
                        egui::RichText::new(text)
                            .size(crate::ui::tokens::font_px(12.0))
                            .color(pal().text_2),
                    );
                    if !self.filter.trim().is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(crate::i18n::tf(
                                "筛选: {} （{} 项）",
                                &[self.filter.trim(), &self.filtered_files().len().to_string()],
                            ))
                            .size(crate::ui::tokens::font_px(12.0))
                            .color(pal().text_2),
                        );
                    }
                    if self.hidden_unsupported > 0 {
                        ui.separator();
                        let resp = ui.add(
                            egui::Button::new(
                                egui::RichText::new(crate::i18n::tf(
                                    "另有 {} 个文件未显示（点击显示）",
                                    &[&self.hidden_unsupported.to_string()],
                                ))
                                .size(crate::ui::tokens::font_px(12.0))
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
            self.settings_dirty = true;
            self.refresh_dir();
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        if let Some((msg, when)) = self.toast.clone() {
            if when.elapsed() < Duration::from_secs(3) {
                egui::Area::new(egui::Id::unique("toast"))
                    .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -40.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::default()
                            .fill(dark::PANEL)
                            .corner_radius(10)
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(msg)
                                        .color(dark::TEXT)
                                        .size(crate::ui::tokens::font_px(12.0)),
                                );
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                self.toast = None;
            }
        }
    }
}

impl Drop for ImageBrowser {
    fn drop(&mut self) {
        if self.smoke.is_none()
            && let Err(e) = config::save(&self.settings)
        {
            eprintln!("PikoViewer: failed to save settings on exit: {e}");
        }
    }
}

impl eframe::App for ImageBrowser {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sync_window_state(&ctx);
        self.poll_worker(&ctx);
        self.poll_tiler(&ctx);
        self.poll_video(&ctx);

        self.update_search_and_watcher(&ctx);

        self.handle_dropped_files(&ctx);

        if self.compare.is_some() {
            if !viewer_shortcuts_blocked(
                self.export_dialog.is_some(),
                self.contact_sheet_dialog.is_some(),
                self.batch_rename.is_some(),
            ) {
                self.handle_compare_keys(&ctx);
            }
            self.compare_ui(ui, &ctx);
            self.show_toast(&ctx);
            self.show_dialogs(&ctx);
            self.maybe_smoke(&ctx);
            return;
        }

        let single = self.view_image.is_some();
        if self.show_settings {
            let dialog_open = self.show_help
                || self.show_about
                || self.confirm_delete.is_some()
                || self.rename_target.is_some();
            if !dialog_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.show_settings = false;
            }
        } else if single {
            self.handle_viewer_keys(&ctx);
        } else {
            self.handle_browser_keys(&ctx);
        }

        if self.show_settings {
            let mut back = false;
            egui::Panel::top("settings_bar")
                .frame(
                    egui::Frame::default()
                        .fill(pal().surface)
                        .inner_margin(egui::Margin::symmetric(12, 8)),
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if self.icon_button(
                            ui,
                            "ic_arrow_circle_left",
                            crate::i18n::t("返回图库 (Esc)"),
                        ) {
                            back = true;
                        }
                        ui.label(
                            egui::RichText::new(crate::i18n::t("设置"))
                                .size(crate::ui::tokens::font_px(15.0))
                                .strong()
                                .color(pal().text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.icon_button(
                                ui,
                                "ic_about",
                                crate::i18n::t("关于微图 PikoViewer"),
                            ) {
                                self.show_about = true;
                            }
                            if self.icon_button(ui, "ic_help", crate::i18n::t("帮助 / 快捷键 (?)"))
                            {
                                self.show_help = true;
                            }
                        });
                    });
                });
            if back {
                self.show_settings = false;
            }
            let central = egui::CentralPanel::default().frame(
                egui::Frame::default()
                    .fill(pal().bg)
                    .inner_margin(egui::Margin::same(0)),
            );
            central.show(ui, |ui| {
                self.draw_settings_page(ui);
            });
            self.show_toast(&ctx);
            self.show_dialogs(&ctx);
            self.maybe_smoke(&ctx);
            return;
        }

        if !single {
            self.top_global(ui);
        }

        if single {
            if self.settings.filmstrip {
                self.detail_strip(ui);
            }
            egui::Panel::bottom("viewer_bar")
                .exact_size(50.0)
                .show_separator_line(false)
                .frame(
                    egui::Frame::default()
                        .fill(dark::PANEL)
                        .inner_margin(egui::Margin::symmetric(12, 6)),
                )
                .show(ui, |ui| {
                    self.viewer_controls(ui);
                });
        } else {
            self.draw_browser_sidebar(ui);
        }

        let central = if single {
            egui::CentralPanel::default().frame(
                egui::Frame::default()
                    .fill(dark::CANVAS)
                    .inner_margin(egui::Margin::same(0)),
            )
        } else {
            egui::CentralPanel::default().frame(
                egui::Frame::default()
                    .fill(pal().bg)
                    .inner_margin(egui::Margin::same(0)),
            )
        };
        central.show(ui, |ui| {
            if single {
                if let Some(p) = self.view_image.clone() {
                    self.single_view(ui, &p);
                    self.draw_slideshow_fade(ui, &ctx);
                }
            } else {
                self.draw_footer(ui);
                self.thumbnail_grid(ui);
            }
        });
        self.show_toast(&ctx);
        self.show_dialogs(&ctx);
        self.maybe_smoke(&ctx);
    }
}

pub(crate) fn elide_text(text: &str, max_w: f32, font_size: f32) -> String {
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

pub(crate) fn format_epoch(secs: u64) -> String {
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
    crate::paths::migrate_legacy_data();
    let debug = args.iter().any(|a| a == "--debug");
    DEBUG_ENABLED.store(debug, Ordering::Relaxed);

    let mut start_path: Option<PathBuf> = None;
    let mut smoke_out: Option<PathBuf> = None;
    let mut smoke_scale = 1.0_f32;
    let mut smoke_width: Option<f32> = None;
    let mut smoke_height: Option<f32> = None;
    let mut smoke_zoom = 1.0_f32;
    let mut smoke_rotate = 0u16;
    let mut smoke_flip_h = false;
    let mut smoke_flip_v = false;
    let mut smoke_single = false;
    let mut smoke_archive = false;
    let mut smoke_select_first = false;
    let mut smoke_info = false;
    let mut smoke_settings = false;
    let mut smoke_settings_smb = false;
    let mut smoke_help = false;
    let mut smoke_about = false;
    let mut smoke_action = SmokeAction::None;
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
            "--smoke-width" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_width = v.parse().ok();
                    i += 1;
                }
            }
            "--smoke-height" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_height = v.parse().ok();
                    i += 1;
                }
            }
            "--smoke-zoom" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_zoom = v.parse().unwrap_or(1.0);
                    i += 1;
                }
            }
            "--smoke-rotate" => {
                if let Some(v) = args.get(i + 1) {
                    smoke_rotate = v.parse().unwrap_or(0);
                    i += 1;
                }
            }
            "--smoke-flip-h" => smoke_flip_h = true,
            "--smoke-flip-v" => smoke_flip_v = true,
            "--smoke-single" => smoke_single = true,
            "--smoke-archive" => smoke_archive = true,
            "--smoke-select-first" => smoke_select_first = true,
            "--smoke-info" => smoke_info = true,
            "--smoke-settings" => smoke_settings = true,
            "--smoke-settings-smb" => {
                smoke_settings = true;
                smoke_settings_smb = true;
            }
            "--smoke-help" => smoke_help = true,
            "--smoke-about" => smoke_about = true,
            "--smoke-batch-rename" => smoke_action = SmokeAction::BatchRename,
            "--smoke-compare" => smoke_action = SmokeAction::Compare,
            "--smoke-crop" => smoke_action = SmokeAction::Crop,
            "--smoke-export" => smoke_action = SmokeAction::ExportDialog,
            "--smoke-contact-sheet" => smoke_action = SmokeAction::ContactSheet,
            a if !a.starts_with('-') => start_path = Some(PathBuf::from(a)),
            _ => {}
        }
        i += 1;
    }
    let start_dir = start_path
        .as_ref()
        .filter(|p| crate::paths::is_dir(p))
        .cloned();
    let start_file = start_path
        .as_ref()
        .filter(|p| crate::paths::is_file(p))
        .cloned();

    dbg_info!(
        "app start (debug={}), start_dir={:?}, start_file={:?}",
        debug,
        start_dir,
        start_file
    );

    let settings = config::load();
    let lang_dir = crate::paths::app_data_dir(crate::paths::AppDirKind::Config).join("lang");
    let locale = crate::i18n::init(&settings.locale, &lang_dir);
    dbg_info!(
        "i18n: locale={} portable={} lang_dir={:?}",
        locale,
        crate::paths::is_portable(),
        lang_dir
    );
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
            [
                smoke_width.unwrap_or(1280.0 * smoke_scale),
                smoke_height.unwrap_or(820.0 * smoke_scale),
            ]
        } else {
            default_size
        })
        .with_title(crate::i18n::t("微图 PikoViewer"))
        .with_icon(Arc::new(ui::theme::app_icon(256)));
    if let Some(pos) = saved_pos {
        viewport = viewport.with_position([pos[0], pos[1]]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "PikoViewer",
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
                app.zoom = smoke_zoom;
                app.rotation = smoke_rotate % 4;
                app.flip_h = smoke_flip_h;
                app.flip_v = smoke_flip_v;
                app.show_settings = smoke_settings;
                app.show_help = smoke_help;
                app.show_about = smoke_about;
                app.show_info = smoke_info;
                app.smoke = Some(Smoke {
                    path,
                    scale: smoke_scale,
                    open_single: smoke_single,
                    open_archive: smoke_archive,
                    select_first: smoke_select_first,
                    settings_smb: smoke_settings_smb,
                    action: smoke_action,
                    opened: false,
                    scale_applied: false,
                    action_applied: false,
                    idle_frames: 0,
                    requested: false,
                });
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_display_appends_short_commit() {
        assert_eq!(
            version_display_with("1.0.0", Some("7efaeed")),
            "1.0.0_7efaeed"
        );
        assert_eq!(version_display_with("1.0.0", Some("  ")), "1.0.0");
        assert_eq!(version_display_with("1.0.0", None), "1.0.0");
    }

    #[test]
    fn manual_viewer_navigation_resets_slideshow_state() {
        let mut bag = vec![PathBuf::from("a.jpg")];
        let mut fade = Some(Instant::now());
        reset_slideshow_after_manual_navigation(&mut bag, &mut fade);
        assert!(bag.is_empty());
        assert!(fade.is_none());
    }

    #[test]
    fn export_refresh_parent_matches_normalized_directory() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        let lexical = sub.join("..").join("out.png");
        assert!(export_parent_matches(&lexical, dir.path()));
        assert!(!export_parent_matches(&dir.path().join("other.png"), &sub));
    }

    #[test]
    fn viewer_shortcuts_blocked_by_any_modal_dialog() {
        assert!(!viewer_shortcuts_blocked(false, false, false));
        assert!(viewer_shortcuts_blocked(true, false, false));
        assert!(viewer_shortcuts_blocked(false, true, false));
        assert!(viewer_shortcuts_blocked(false, false, true));
    }

    #[test]
    fn browser_shortcuts_blocked_while_dialogs_open() {
        assert!(browser_shortcuts_blocked(
            true, false, false, false, false, false, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, true, false, false, false, false, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, true, false, false, false, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, true, false, false, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, false, true, false, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, false, false, true, false, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, false, false, false, true, false, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, false, false, false, false, true, false
        ));
        assert!(browser_shortcuts_blocked(
            false, false, false, false, false, false, false, false, true
        ));
        assert!(!browser_shortcuts_blocked(
            false, false, false, false, false, false, false, false, false
        ));
    }
}
