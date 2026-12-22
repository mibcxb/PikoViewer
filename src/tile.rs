//! Large-image tiling service.
//!
//! Small images keep the fast single-texture path. Images above the tiled
//! threshold keep an overview texture on screen while full-resolution 1024px
//! tiles are decoded on a worker thread and uploaded on demand for the visible
//! viewport, bounded by an LRU texture cache.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::thread;

use crossbeam_channel::{Receiver, Sender, unbounded};
use egui::{ColorImage, TextureHandle, TextureOptions};
use image::imageops::FilterType;

use crate::archive::ArchiveService;
use crate::decode;
use crate::model::DecodeError;

pub(crate) const TILE_SIZE: u32 = 1024;
pub(crate) const OVERVIEW_MAX_EDGE: u32 = 2048;
pub(crate) const TILED_MAX_EDGE: u32 = 4096;
pub(crate) const TILED_MAX_PIXELS: u64 = 12_000_000;
pub(crate) const MAX_TILE_TEXTURES: usize = 24;

pub(crate) fn is_large_image(w: u32, h: u32) -> bool {
    w.max(h) > TILED_MAX_EDGE || (w as u64 * h as u64) > TILED_MAX_PIXELS
}

pub(crate) fn tile_count(w: usize, h: usize) -> (u32, u32) {
    let cols = (w as u32).div_ceil(TILE_SIZE).max(1);
    let rows = (h as u32).div_ceil(TILE_SIZE).max(1);
    (cols, rows)
}

/// Half-open source bounds `(x0, y0, x1, y1)` for a tile.
pub(crate) fn tile_bounds(col: u32, row: u32, w: usize, h: usize) -> (usize, usize, usize, usize) {
    let x0 = (col as usize * TILE_SIZE as usize).min(w);
    let y0 = (row as usize * TILE_SIZE as usize).min(h);
    let x1 = (x0 + TILE_SIZE as usize).min(w);
    let y1 = (y0 + TILE_SIZE as usize).min(h);
    (x0, y0, x1, y1)
}

/// Rotate an image-space offset clockwise by `rotation * 90°` (screen coords).
pub(crate) fn rotate_offset(x: f32, y: f32, rotation: u16) -> (f32, f32) {
    match rotation % 4 {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

/// Map a source-image offset to its displayed offset after flip then rotation.
/// Flipping happens in UV space first, so flipped axes negate the offset before
/// the whole image is rotated around its center.
pub(crate) fn tile_offset(
    ox: f32,
    oy: f32,
    flip_h: bool,
    flip_v: bool,
    rotation: u16,
) -> (f32, f32) {
    let ox = if flip_h { -ox } else { ox };
    let oy = if flip_v { -oy } else { oy };
    rotate_offset(ox, oy, rotation)
}

pub(crate) fn overview_dims(w: u32, h: u32) -> (u32, u32) {
    let w = w.max(1);
    let h = h.max(1);
    let largest = w.max(h);
    if largest <= OVERVIEW_MAX_EDGE {
        (w, h)
    } else {
        let scale = OVERVIEW_MAX_EDGE as f64 / largest as f64;
        (
            ((w as f64 * scale).round() as u32).max(1),
            ((h as f64 * scale).round() as u32).max(1),
        )
    }
}

pub(crate) enum TileCmd {
    Open {
        path: PathBuf,
        request_id: u64,
    },
    RequestTile {
        path: PathBuf,
        request_id: u64,
        col: u32,
        row: u32,
    },
    Close,
}

pub(crate) enum TileEvent {
    Opened {
        path: PathBuf,
        request_id: u64,
        width: usize,
        height: usize,
        tiled: bool,
        overview_scale: f32,
        overview: ColorImage,
        histogram: Box<decode::Histogram>,
    },
    Failed {
        path: PathBuf,
        request_id: u64,
    },
    Tile {
        path: PathBuf,
        request_id: u64,
        col: u32,
        row: u32,
        img: Result<ColorImage, DecodeError>,
    },
}

#[derive(Clone)]
pub(crate) struct TileService {
    tx: Sender<TileCmd>,
}

impl TileService {
    pub(crate) fn open(&self, path: &Path, request_id: u64) {
        let _ = self.tx.send(TileCmd::Open {
            path: path.to_path_buf(),
            request_id,
        });
    }

    pub(crate) fn request_tile(&self, path: &Path, request_id: u64, col: u32, row: u32) {
        let _ = self.tx.send(TileCmd::RequestTile {
            path: path.to_path_buf(),
            request_id,
            col,
            row,
        });
    }

    pub(crate) fn close(&self) {
        let _ = self.tx.send(TileCmd::Close);
    }
}

pub(crate) fn spawn_tiler(archive: ArchiveService) -> (TileService, Receiver<TileEvent>) {
    let (cmd_tx, cmd_rx) = unbounded::<TileCmd>();
    let (ev_tx, ev_rx) = unbounded::<TileEvent>();
    let _ = thread::Builder::new()
        .name("tile-worker".into())
        .spawn(move || tile_worker(cmd_rx, ev_tx, archive));
    (TileService { tx: cmd_tx }, ev_rx)
}

struct TileDoc {
    path: PathBuf,
    request_id: u64,
    width: usize,
    height: usize,
    rgba: image::RgbaImage,
}

fn tile_worker(cmd_rx: Receiver<TileCmd>, ev_tx: Sender<TileEvent>, archive: ArchiveService) {
    let mut doc: Option<TileDoc> = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let failure = match &cmd {
            TileCmd::Open { path, request_id } => Some(TileEvent::Failed {
                path: path.clone(),
                request_id: *request_id,
            }),
            TileCmd::RequestTile {
                path,
                request_id,
                col,
                row,
            } => Some(TileEvent::Tile {
                path: path.clone(),
                request_id: *request_id,
                col: *col,
                row: *row,
                img: Err(DecodeError::Decode),
            }),
            TileCmd::Close => None,
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            process_tile_cmd(&cmd, &mut doc, &ev_tx, &archive)
        }));
        if let Err(p) = result {
            let msg = crate::panic_message(p.as_ref());
            crate::dbg_log(&format!("DBG tile worker panic: {}", msg));
            if let Some(ev) = failure {
                let _ = ev_tx.send(ev);
            }
        }
    }
}

/// Build the overview at exactly `ow`×`oh`; aspect-preserving `resize` can
/// round one axis down and make the RGBA buffer disagree with the requested size.
fn build_overview_with_histogram(
    img: &image::DynamicImage,
    ow: u32,
    oh: u32,
    tiled: bool,
) -> (ColorImage, decode::Histogram) {
    let ov = if tiled {
        img.resize_exact(ow, oh, FilterType::Triangle).to_rgba8()
    } else {
        img.to_rgba8()
    };
    let histogram = decode::compute_histogram(ov.as_raw());
    let (w, h) = ov.dimensions();
    let overview = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], ov.as_raw());
    (overview, histogram)
}

fn process_tile_cmd(
    cmd: &TileCmd,
    doc: &mut Option<TileDoc>,
    ev_tx: &Sender<TileEvent>,
    archive: &ArchiveService,
) {
    match cmd {
        TileCmd::Close => {
            *doc = None;
        }
        TileCmd::Open { path, request_id } => {
            *doc = None;
            let Some(img) = decode::load_image_from_path(path, archive) else {
                let _ = ev_tx.send(TileEvent::Failed {
                    path: path.clone(),
                    request_id: *request_id,
                });
                return;
            };
            let (w, h) = (img.width(), img.height());
            if w == 0 || h == 0 {
                let _ = ev_tx.send(TileEvent::Failed {
                    path: path.clone(),
                    request_id: *request_id,
                });
                return;
            }
            let tiled = is_large_image(w, h);
            let (ow, oh) = if tiled { overview_dims(w, h) } else { (w, h) };
            let (overview, histogram) = build_overview_with_histogram(&img, ow, oh, tiled);
            if tiled {
                let rgba = img.into_rgba8();
                *doc = Some(TileDoc {
                    path: path.clone(),
                    request_id: *request_id,
                    width: w as usize,
                    height: h as usize,
                    rgba,
                });
            }
            let _ = ev_tx.send(TileEvent::Opened {
                path: path.clone(),
                request_id: *request_id,
                width: w as usize,
                height: h as usize,
                tiled,
                overview_scale: ow as f32 / w as f32,
                overview,
                histogram: Box::new(histogram),
            });
        }
        TileCmd::RequestTile {
            path,
            request_id,
            col,
            row,
        } => {
            let Some(d) = doc.as_ref() else { return };
            if &d.path != path || d.request_id != *request_id {
                return;
            }
            let (col, row) = (*col, *row);
            let (x0, y0, x1, y1) = tile_bounds(col, row, d.width, d.height);
            if x1 <= x0 || y1 <= y0 {
                let _ = ev_tx.send(TileEvent::Tile {
                    path: path.clone(),
                    request_id: *request_id,
                    col,
                    row,
                    img: Err(DecodeError::Decode),
                });
                return;
            }
            let crop = image::imageops::crop_imm(
                &d.rgba,
                x0 as u32,
                y0 as u32,
                (x1 - x0) as u32,
                (y1 - y0) as u32,
            )
            .to_image();
            let ci = ColorImage::from_rgba_unmultiplied(
                [crop.width() as usize, crop.height() as usize],
                crop.as_raw(),
            );
            let _ = ev_tx.send(TileEvent::Tile {
                path: path.clone(),
                request_id: *request_id,
                col,
                row,
                img: Ok(ci),
            });
        }
    }
}

pub(crate) struct ViewerImage {
    pub(crate) path: PathBuf,
    pub(crate) request_id: u64,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) overview: TextureHandle,
    pub(crate) overview_scale: f32,
    pub(crate) tiled: bool,
    pub(crate) histogram: decode::Histogram,
    pub(crate) tiles: HashMap<(u32, u32), TextureHandle>,
    pub(crate) tile_order: VecDeque<(u32, u32)>,
    pub(crate) tile_pending: HashSet<(u32, u32)>,
}

impl ViewerImage {
    pub(crate) fn insert_tile(&mut self, ctx: &egui::Context, col: u32, row: u32, ci: ColorImage) {
        let key = (col, row);
        self.tile_pending.remove(&key);
        if let Some(old) = self.tiles.remove(&key) {
            drop(old);
            self.tile_order.retain(|k| *k != key);
        }
        while self.tiles.len() >= MAX_TILE_TEXTURES {
            let Some(old) = self.tile_order.pop_front() else {
                break;
            };
            self.tiles.remove(&old);
        }
        let tex = ctx.load_texture(
            format!("tile:{}:{}:{}", self.request_id, col, row),
            ci,
            TextureOptions::LINEAR,
        );
        self.tiles.insert(key, tex);
        self.tile_order.push_back(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_grid_and_bounds_cover_image() {
        assert_eq!(tile_count(2500, 1500), (3, 2));
        assert_eq!(tile_bounds(0, 0, 2500, 1500), (0, 0, 1024, 1024));
        assert_eq!(tile_bounds(2, 1, 2500, 1500), (2048, 1024, 2500, 1500));
        assert_eq!(tile_count(1, 1), (1, 1));
    }

    #[test]
    fn overview_dims_fit_max_edge() {
        assert_eq!(overview_dims(1024, 768), (1024, 768));
        assert_eq!(overview_dims(8192, 6144), (2048, 1536));
        assert_eq!(overview_dims(9000, 3000), (2048, 683));
        assert_eq!(overview_dims(0, 0), (1, 1));
    }

    #[test]
    fn large_image_threshold() {
        assert!(!is_large_image(4000, 3000));
        assert!(is_large_image(5000, 1000));
        assert!(is_large_image(4000, 3001));
        assert!(is_large_image(4096, 4096));
    }

    #[test]
    fn overview_matches_requested_dimensions() {
        // `DynamicImage::resize` preserves aspect ratio and can round one axis
        // down (e.g. 2:3 images), so the ColorImage must use exact dimensions.
        let img = image::DynamicImage::new_rgb8(3, 4);
        let (ci, _) = build_overview_with_histogram(&img, 1365, 2048, true);
        assert_eq!((ci.width(), ci.height()), (1365, 2048));
    }

    #[test]
    fn overview_histogram_samples_resized_overview_only() {
        let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            16,
            16,
            image::Rgba([10, 20, 30, 255]),
        ));
        let (_, hist) = build_overview_with_histogram(&img, 4, 4, true);
        assert_eq!(hist.r[10], 16);
    }

    #[test]
    fn rotation_offsets_are_clockwise_quarters() {
        assert_eq!(rotate_offset(10.0, 0.0, 0), (10.0, 0.0));
        assert_eq!(rotate_offset(10.0, 0.0, 1), (0.0, 10.0));
        assert_eq!(rotate_offset(0.0, -10.0, 1), (10.0, 0.0));
        assert_eq!(rotate_offset(10.0, 0.0, 2), (-10.0, 0.0));
        assert_eq!(rotate_offset(10.0, 0.0, 3), (0.0, -10.0));
    }

    #[test]
    fn tile_offset_applies_flip_before_rotation() {
        assert_eq!(tile_offset(10.0, 0.0, false, false, 0), (10.0, 0.0));
        assert_eq!(tile_offset(10.0, 5.0, true, false, 0), (-10.0, 5.0));
        assert_eq!(tile_offset(10.0, 5.0, false, true, 0), (10.0, -5.0));
        assert_eq!(tile_offset(10.0, 0.0, false, false, 1), (0.0, 10.0));
        // Horizontal flip first: (10,0) -> (-10,0), then 90° CW -> (0,-10).
        assert_eq!(tile_offset(10.0, 0.0, true, false, 1), (0.0, -10.0));
        // Vertical flip first: (0,10) -> (0,-10), then 180° -> (0,10).
        assert_eq!(tile_offset(0.0, 10.0, false, true, 2), (0.0, 10.0));
        // Both flips: (-10,-10) then 270° CW -> (-10,10).
        assert_eq!(tile_offset(10.0, 10.0, true, true, 3), (-10.0, 10.0));
    }
}
