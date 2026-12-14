//! Core enums, worker messages and UI animation state.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{ColorImage, TextureHandle};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SortType {
    FileName,
    FileLength,
    CreateTime,
    LastModified,
}

impl SortType {
    pub(crate) fn label(self) -> &'static str {
        match self {
            SortType::FileName => "Name",
            SortType::FileLength => "Size",
            SortType::CreateTime => "Created",
            SortType::LastModified => "Modified",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum GridSize {
    Small,
    Middle,
    Large,
}

impl GridSize {
    pub(crate) fn width(self) -> f32 {
        match self {
            GridSize::Small => 96.0,
            GridSize::Middle => 120.0,
            GridSize::Large => 144.0,
        }
    }

    pub(crate) fn step(self, delta: i32) -> GridSize {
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

pub(crate) enum Work {
    Thumb(PathBuf),
    Full(PathBuf),
    Gif(PathBuf),
}

pub(crate) enum WorkResult {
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

pub(crate) struct GifAnim {
    pub(crate) frames: Vec<(Duration, ColorImage)>,
    pub(crate) idx: usize,
    pub(crate) since_start: Duration,
    pub(crate) last_tick: Instant,
    pub(crate) tex: Option<TextureHandle>,
}
