//! Core enums, worker messages and UI animation state.

use std::path::{Path, PathBuf};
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

pub(crate) const SLIDE_FADE_MS: u64 = 220;

pub(crate) fn shuffle_indices(n: usize, seed: u64) -> Vec<usize> {
    let mut out: Vec<usize> = (0..n).collect();
    if n <= 1 {
        return out;
    }
    let mut state = if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed
    };
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for i in (1..n).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        out.swap(i, j);
    }
    out
}

pub(crate) fn shuffled_excluding(
    media: &[PathBuf],
    current: Option<&Path>,
    seed: u64,
) -> Vec<PathBuf> {
    let pool: Vec<PathBuf> = media
        .iter()
        .filter(|p| current != Some(p.as_path()))
        .cloned()
        .collect();
    shuffle_indices(pool.len(), seed)
        .into_iter()
        .map(|i| pool[i].clone())
        .collect()
}

pub(crate) fn fade_overlay_alpha(elapsed_ms: u64) -> u8 {
    if elapsed_ms >= SLIDE_FADE_MS {
        0
    } else {
        (255 * (SLIDE_FADE_MS - elapsed_ms) / SLIDE_FADE_MS) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn shuffle_indices_is_permutation_and_deterministic() {
        assert_eq!(shuffle_indices(0, 1), Vec::<usize>::new());
        assert_eq!(shuffle_indices(1, 1), vec![0]);
        let a = shuffle_indices(10, 42);
        let b = shuffle_indices(10, 42);
        assert_eq!(a, b);
        let mut sorted = a.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..10).collect::<Vec<_>>());
        let base = shuffle_indices(10, 1);
        assert!((2..=10).any(|s| shuffle_indices(10, s) != base));
    }

    #[test]
    fn shuffled_excluding_omits_current() {
        let media = vec![
            PathBuf::from("a.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("c.jpg"),
        ];
        let out = shuffled_excluding(&media, Some(Path::new("b.jpg")), 7);
        assert_eq!(out.len(), 2);
        assert!(out.contains(&PathBuf::from("a.jpg")));
        assert!(out.contains(&PathBuf::from("c.jpg")));
        assert!(!out.contains(&PathBuf::from("b.jpg")));
    }

    #[test]
    fn fade_overlay_alpha_endpoints_and_monotonic() {
        assert_eq!(fade_overlay_alpha(0), 255);
        assert_eq!(fade_overlay_alpha(SLIDE_FADE_MS), 0);
        assert_eq!(fade_overlay_alpha(SLIDE_FADE_MS + 100), 0);
        let samples: Vec<u8> = [0, 50, 100, 150, SLIDE_FADE_MS]
            .into_iter()
            .map(fade_overlay_alpha)
            .collect();
        assert!(samples.windows(2).all(|w| w[0] >= w[1]));
        assert!(samples[1] > 0 && samples[1] < 255);
    }
}
