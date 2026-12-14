//! Core enums, worker messages and UI animation state.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{ColorImage, TextureHandle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub(crate) enum SortType {
    #[default]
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

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub(crate) enum GridSize {
    Small,
    #[default]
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

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecodeError {
    Unsupported,
    Io,
    Decode,
    TooLarge,
    NotFound,
}

impl DecodeError {
    pub(crate) fn message(self) -> &'static str {
        match self {
            DecodeError::Unsupported => "Unsupported format",
            DecodeError::Io => "Cannot read file",
            DecodeError::Decode => "Cannot decode image",
            DecodeError::TooLarge => "Image too large",
            DecodeError::NotFound => "File not found",
        }
    }
}

pub(crate) enum Work {
    Thumb {
        path: PathBuf,
        request_id: u64,
        generation: u64,
    },
    Full {
        path: PathBuf,
        request_id: u64,
    },
    Gif {
        path: PathBuf,
        request_id: u64,
    },
}

pub(crate) enum WorkResult {
    Thumb {
        path: PathBuf,
        request_id: u64,
        generation: u64,
        img: Result<ColorImage, DecodeError>,
    },
    Full {
        path: PathBuf,
        request_id: u64,
        img: Result<ColorImage, DecodeError>,
        w: usize,
        h: usize,
    },
    Preview {
        path: PathBuf,
        request_id: u64,
        img: Result<ColorImage, DecodeError>,
    },
    Gif {
        path: PathBuf,
        request_id: u64,
        frames: Result<Vec<(Duration, ColorImage)>, DecodeError>,
    },
}

pub(crate) struct GifAnim {
    pub(crate) frames: Vec<(Duration, ColorImage)>,
    pub(crate) idx: usize,
    pub(crate) since_start: Duration,
    pub(crate) last_tick: Instant,
    pub(crate) tex: Option<TextureHandle>,
    pub(crate) drawn_idx: Option<usize>,
}
