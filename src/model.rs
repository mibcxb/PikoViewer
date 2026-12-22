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
    FileType,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub(crate) enum ThemePref {
    #[default]
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub(crate) enum WheelMode {
    #[default]
    Zoom,
    Navigate,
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
            GridSize::Small => 112.0,
            GridSize::Middle => 144.0,
            GridSize::Large => 176.0,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum UiFontPref {
    #[default]
    Bundled,
    System,
    Custom(String),
}

pub(crate) enum DecodeError {
    Decode,
}

impl DecodeError {
    pub(crate) fn message(self) -> String {
        match self {
            DecodeError::Decode => crate::i18n::t("无法解码该文件"),
        }
    }
}

pub(crate) enum Work {
    Thumb {
        path: PathBuf,
        request_id: u64,
        generation: u64,
        size: u32,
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

#[derive(Clone, Default)]
pub(crate) struct FileMetaInfo {
    pub(crate) dims: Option<(u32, u32)>,
    pub(crate) size: Option<u64>,
    pub(crate) modified_secs: Option<u64>,
    pub(crate) exif: Option<String>,
    pub(crate) hint: Option<String>,
}

pub(crate) struct GifAnim {
    pub(crate) frames: Vec<(Duration, ColorImage)>,
    pub(crate) idx: usize,
    pub(crate) since_start: Duration,
    pub(crate) last_tick: Instant,
    pub(crate) tex: Option<TextureHandle>,
    pub(crate) drawn_idx: Option<usize>,
}
