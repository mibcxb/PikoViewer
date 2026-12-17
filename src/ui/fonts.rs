//! UI font loading, custom font discovery and fallback chain registration.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use egui::{FontData, FontDefinitions, FontFamily};

use crate::model::UiFontPref;

pub(crate) const BUNDLED_UI_FONT: &[u8] =
    include_bytes!("../../assets/fonts/SarasaGothicSC-Regular-Subset.ttf");

const BUNDLED_FONT_KEY: &str = "piko_ui";
const SYSTEM_FONT_KEY: &str = "cjk";
const CUSTOM_FONT_KEY: &str = "custom_ui";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FontFileMarker {
    len: u64,
    modified: Option<SystemTime>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FontWarning {
    SystemMissing,
    CustomLoadFailed {
        name: String,
        marker: Option<FontFileMarker>,
    },
}

pub(crate) fn fonts_dir() -> PathBuf {
    crate::paths::app_data_dir(crate::paths::AppDirKind::Config).join("fonts")
}

pub(crate) fn is_valid_font_file_name(name: &str) -> bool {
    if name.is_empty()
        || name.len() > 255
        || name != name.trim()
        || name.contains("..")
        || name
            .chars()
            .any(|c| matches!(c, '/' | '\\' | '\0' | ':') || c.is_control())
    {
        return false;
    }
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty() && matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf")
}

pub(crate) fn normalize_ui_font_pref(pref: UiFontPref) -> UiFontPref {
    match pref {
        UiFontPref::Custom(name) if !is_valid_font_file_name(&name) => UiFontPref::Bundled,
        other => other,
    }
}

fn custom_font_marker_in(dir: &Path, name: &str) -> Option<FontFileMarker> {
    if !is_valid_font_file_name(name) {
        return None;
    }
    let meta = fs::metadata(dir.join(name)).ok()?;
    if !meta.is_file() {
        return None;
    }
    Some(FontFileMarker {
        len: meta.len(),
        modified: meta.modified().ok(),
    })
}

fn should_retry_custom_font_in(dir: &Path, warning: Option<&FontWarning>) -> bool {
    match warning {
        Some(FontWarning::CustomLoadFailed { name, marker }) => {
            let current = custom_font_marker_in(dir, name);
            current.is_some() && current.as_ref() != marker.as_ref()
        }
        _ => false,
    }
}

pub(crate) fn should_retry_custom_font(warning: Option<&FontWarning>) -> bool {
    should_retry_custom_font_in(&fonts_dir(), warning)
}

pub(crate) fn list_custom_fonts() -> Vec<String> {
    let Ok(entries) = fs::read_dir(fonts_dir()) else {
        return Vec::new();
    };
    let mut fonts: Vec<String> = entries
        .flatten()
        .filter(|entry| {
            entry
                .file_type()
                .map(|kind| kind.is_file())
                .unwrap_or(false)
        })
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_valid_font_file_name(name))
        .collect();
    fonts.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    fonts
}

fn system_cjk_candidates() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut candidates: Vec<PathBuf> = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "C:\\Windows\\Fonts\\simfang.ttf",
        "C:\\Windows\\Fonts\\simkai.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/Library/Fonts/Arial Unicode.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
        "/usr/share/fonts/opentype/source-han-sans/SourceHanSansCN-Regular.otf",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect();
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for query in ["sans-serif:lang=zh", "Noto Sans CJK SC"] {
            if let Ok(out) = std::process::Command::new("fc-match")
                .args(["-f", "%{file}", query])
                .output()
            {
                let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !p.is_empty() {
                    candidates.insert(0, PathBuf::from(p));
                }
            }
        }
    }
    candidates
}

fn load_system_cjk() -> Option<Vec<u8>> {
    for candidate in system_cjk_candidates() {
        if let Ok(bytes) = fs::read(&candidate)
            && ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok()
        {
            crate::dbg_fmt(format_args!(
                "fonts: loaded system CJK font {}",
                candidate.display()
            ));
            return Some(bytes);
        }
    }
    crate::dbg_fmt(format_args!(
        "fonts: no system CJK font found; using bundled subset fallback"
    ));
    None
}

fn load_custom_font(name: &str) -> Option<Vec<u8>> {
    if !is_valid_font_file_name(name) {
        return None;
    }
    let path = fonts_dir().join(name);
    let bytes = fs::read(&path).ok()?;
    ab_glyph::FontArc::try_from_vec(bytes.clone()).ok()?;
    crate::dbg_fmt(format_args!("fonts: loaded custom font {}", path.display()));
    Some(bytes)
}

fn remove_registered_keys(family: &mut Vec<String>) -> Vec<String> {
    let kept = family
        .iter()
        .filter(|key| {
            !matches!(
                key.as_str(),
                BUNDLED_FONT_KEY | SYSTEM_FONT_KEY | CUSTOM_FONT_KEY
            )
        })
        .cloned()
        .collect();
    std::mem::replace(family, kept)
}

pub(crate) fn install_fonts(ctx: &egui::Context, pref: &UiFontPref) -> Option<FontWarning> {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        BUNDLED_FONT_KEY.into(),
        FontData::from_static(BUNDLED_UI_FONT).into(),
    );

    let system_font = load_system_cjk();
    let has_system = system_font.is_some();
    if let Some(bytes) = system_font {
        fonts
            .font_data
            .insert(SYSTEM_FONT_KEY.into(), FontData::from_owned(bytes).into());
    }

    let mut warning = None;
    let mut custom_loaded = false;
    match pref {
        UiFontPref::Bundled => {}
        UiFontPref::System => {
            if !has_system {
                warning = Some(FontWarning::SystemMissing);
            }
        }
        UiFontPref::Custom(name) => {
            if let Some(bytes) = load_custom_font(name) {
                fonts
                    .font_data
                    .insert(CUSTOM_FONT_KEY.into(), FontData::from_owned(bytes).into());
                custom_loaded = true;
            } else {
                warning = Some(FontWarning::CustomLoadFailed {
                    name: name.clone(),
                    marker: custom_font_marker_in(&fonts_dir(), name),
                });
            }
        }
    }

    let mut proportional_order: Vec<String> = Vec::new();
    match pref {
        UiFontPref::Bundled => {
            proportional_order.push(BUNDLED_FONT_KEY.into());
            if has_system {
                proportional_order.push(SYSTEM_FONT_KEY.into());
            }
        }
        UiFontPref::System => {
            if has_system {
                proportional_order.push(SYSTEM_FONT_KEY.into());
                proportional_order.push(BUNDLED_FONT_KEY.into());
            } else {
                proportional_order.push(BUNDLED_FONT_KEY.into());
            }
        }
        UiFontPref::Custom(_) => {
            if custom_loaded {
                proportional_order.push(CUSTOM_FONT_KEY.into());
            }
            proportional_order.push(BUNDLED_FONT_KEY.into());
            if has_system {
                proportional_order.push(SYSTEM_FONT_KEY.into());
            }
        }
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        proportional_order.extend(remove_registered_keys(family));
        *family = proportional_order;
    }

    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        let mut monospace_order = remove_registered_keys(family);
        if has_system {
            monospace_order.push(SYSTEM_FONT_KEY.into());
        }
        monospace_order.push(BUNDLED_FONT_KEY.into());
        *family = monospace_order;
    }

    ctx.set_fonts(fonts);
    warning
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::UiFontPref;
    use ab_glyph::{Font, FontArc, GlyphId};

    #[test]
    fn valid_font_file_names_reject_paths_and_other_extensions() {
        assert!(is_valid_font_file_name("My Font.ttf"));
        assert!(is_valid_font_file_name("font.OTF"));
        assert!(!is_valid_font_file_name(""));
        assert!(!is_valid_font_file_name("../evil.ttf"));
        assert!(!is_valid_font_file_name("dir/font.ttf"));
        assert!(!is_valid_font_file_name("C:\\Windows\\font.ttf"));
        assert!(!is_valid_font_file_name("C:evil.ttf"));
        assert!(!is_valid_font_file_name("font.ttc"));
        assert!(!is_valid_font_file_name("font.woff2"));
    }

    #[test]
    fn invalid_custom_pref_normalizes_to_bundled_but_missing_valid_name_stays() {
        assert_eq!(
            normalize_ui_font_pref(UiFontPref::Custom("../x.ttf".into())),
            UiFontPref::Bundled
        );
        assert_eq!(
            normalize_ui_font_pref(UiFontPref::Custom("missing.ttf".into())),
            UiFontPref::Custom("missing.ttf".into())
        );
        assert_eq!(
            normalize_ui_font_pref(UiFontPref::System),
            UiFontPref::System
        );
    }

    #[test]
    fn missing_custom_font_reports_warning() {
        let ctx = egui::Context::default();
        let warning = install_fonts(
            &ctx,
            &UiFontPref::Custom("definitely-missing-piko-font.ttf".into()),
        );
        assert_eq!(
            warning,
            Some(FontWarning::CustomLoadFailed {
                name: "definitely-missing-piko-font.ttf".into(),
                marker: None,
            })
        );
    }

    #[test]
    fn restored_custom_font_triggers_retry_but_unchanged_corrupt_file_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let name = "restored.ttf";
        let missing_warning = FontWarning::CustomLoadFailed {
            name: name.into(),
            marker: None,
        };
        assert!(!should_retry_custom_font_in(
            dir.path(),
            Some(&missing_warning)
        ));

        let path = dir.path().join(name);
        std::fs::write(&path, b"not a font").unwrap();
        assert!(should_retry_custom_font_in(
            dir.path(),
            Some(&missing_warning)
        ));

        let marker = custom_font_marker_in(dir.path(), name);
        assert!(marker.is_some());
        let corrupt_warning = FontWarning::CustomLoadFailed {
            name: name.into(),
            marker: marker.clone(),
        };
        assert!(!should_retry_custom_font_in(
            dir.path(),
            Some(&corrupt_warning)
        ));

        std::fs::write(&path, b"not a font but changed length").unwrap();
        assert!(should_retry_custom_font_in(
            dir.path(),
            Some(&corrupt_warning)
        ));
        assert!(!should_retry_custom_font_in(
            dir.path(),
            Some(&FontWarning::SystemMissing)
        ));
    }

    #[test]
    fn bundled_font_installs_without_warning() {
        let ctx = egui::Context::default();
        assert_eq!(install_fonts(&ctx, &UiFontPref::Bundled), None);
    }

    #[test]
    fn bundled_subset_font_loads_and_covers_locale_characters() {
        let font = FontArc::try_from_slice(BUNDLED_UI_FONT).unwrap();
        let locale = include_str!("../../locales/en.json");
        for c in locale.chars().filter(|c| !c.is_control()) {
            assert_ne!(
                font.glyph_id(c),
                GlyphId(0),
                "bundled subset font is missing UI character {c:?}"
            );
        }
        for c in [
            '微', '图', '界', '面', '字', '体', 'P', '…', '→', '（', '）',
        ] {
            assert_ne!(font.glyph_id(c), GlyphId(0), "missing {c:?}");
        }
    }
}
