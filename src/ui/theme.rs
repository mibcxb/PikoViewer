//! Fonts, theme and icon loading.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use egui::{Color32, FontFamily, TextureHandle, Vec2};

use crate::ui::tokens::{RADIUS_CONTROL, SPACE_2, SPACE_3, is_dark, pal};

/// Brand mark: lowercase `p` as a lens/viewfinder with an amber "pico" spark.
const LOGO_SVG: &[u8] = include_bytes!("../../assets/branding/logo-mark.svg");

fn render_logo(size: u32) -> Option<Vec<u8>> {
    let tree = resvg::usvg::Tree::from_data(LOGO_SVG, &resvg::usvg::Options::default()).ok()?;
    let scale = size as f32 / tree.size().width();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut rgba = pixmap.data().to_vec();
    // resvg/tiny-skia produce premultiplied RGBA; IconData and egui expect
    // straight/unmultiplied alpha.
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(rgba)
}

/// Window/taskbar icon rendered from the embedded SVG brand mark.
pub(crate) fn app_icon(size: u32) -> egui::IconData {
    let rgba = render_logo(size).unwrap_or_default();
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

pub(crate) fn install_logo(ctx: &egui::Context) -> TextureHandle {
    const SIZE: u32 = 160;
    let ci = match render_logo(SIZE) {
        Some(rgba) => {
            egui::ColorImage::from_rgba_unmultiplied([SIZE as usize, SIZE as usize], &rgba)
        }
        None => egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]),
    };
    ctx.load_texture("brand:logo", ci, egui::TextureOptions::LINEAR)
}

/// Icons are embedded at compile time so release binaries are self-contained
/// across Windows/macOS/Linux.
const ICON_SVGS: [(&str, &[u8]); 23] = [
    (
        "ic_folder_upward",
        include_bytes!("../../assets/icons/ic_folder_upward.svg"),
    ),
    (
        "ic_refresh",
        include_bytes!("../../assets/icons/ic_refresh.svg"),
    ),
    (
        "ic_search",
        include_bytes!("../../assets/icons/ic_search.svg"),
    ),
    (
        "ic_cancel",
        include_bytes!("../../assets/icons/ic_cancel.svg"),
    ),
    (
        "ic_zoom_in",
        include_bytes!("../../assets/icons/ic_zoom_in.svg"),
    ),
    (
        "ic_zoom_out",
        include_bytes!("../../assets/icons/ic_zoom_out.svg"),
    ),
    ("ic_sort", include_bytes!("../../assets/icons/ic_sort.svg")),
    ("ic_copy", include_bytes!("../../assets/icons/ic_copy.svg")),
    (
        "ic_folder",
        include_bytes!("../../assets/icons/ic_folder.svg"),
    ),
    (
        "ic_file_image",
        include_bytes!("../../assets/icons/ic_file_image.svg"),
    ),
    (
        "ic_arrow_circle_left",
        include_bytes!("../../assets/icons/ic_arrow_circle_left.svg"),
    ),
    (
        "ic_arrow_circle_right",
        include_bytes!("../../assets/icons/ic_arrow_circle_right.svg"),
    ),
    ("ic_home", include_bytes!("../../assets/icons/ic_home.svg")),
    (
        "ic_image",
        include_bytes!("../../assets/icons/ic_image.svg"),
    ),
    (
        "ic_desktop",
        include_bytes!("../../assets/icons/ic_desktop.svg"),
    ),
    (
        "ic_download",
        include_bytes!("../../assets/icons/ic_download.svg"),
    ),
    (
        "ic_folder_tree",
        include_bytes!("../../assets/icons/ic_folder_tree.svg"),
    ),
    (
        "ic_drive",
        include_bytes!("../../assets/icons/ic_drive.svg"),
    ),
    (
        "ic_settings",
        include_bytes!("../../assets/icons/ic_settings.svg"),
    ),
    ("ic_help", include_bytes!("../../assets/icons/ic_help.svg")),
    (
        "ic_about",
        include_bytes!("../../assets/icons/ic_about.svg"),
    ),
    ("ic_grid", include_bytes!("../../assets/icons/ic_grid.svg")),
    (
        "ic_server",
        include_bytes!("../../assets/icons/ic_server.svg"),
    ),
];

pub(crate) struct IconTex {
    pub(crate) tex: TextureHandle,
    pub(crate) size: Vec2,
}

pub(crate) struct Icons {
    map: HashMap<String, IconTex>,
}

impl Icons {
    pub(crate) fn texture(&self, name: &str) -> Option<&IconTex> {
        self.map.get(name)
    }
}

const BUNDLED_UI_FONT_NAME: &str = "sarasa_gothic_sc";
const BUNDLED_UI_FONT: &[u8] =
    include_bytes!("../../assets/fonts/SarasaGothicSC-Regular-Subset.ttf");

pub(crate) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        BUNDLED_UI_FONT_NAME.into(),
        egui::FontData::from_static(BUNDLED_UI_FONT).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, BUNDLED_UI_FONT_NAME.into());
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
    let mut loaded = false;
    for c in candidates {
        if let Ok(bytes) = fs::read(&c)
            && ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok()
        {
            fonts
                .font_data
                .insert("cjk".into(), egui::FontData::from_owned(bytes).into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            crate::dbg_fmt(format_args!("fonts: loaded CJK font {}", c.display()));
            loaded = true;
            break;
        }
    }
    if !loaded {
        crate::dbg_fmt(format_args!(
            "fonts: no CJK font found; Chinese may render as boxes"
        ));
    }
    ctx.set_fonts(fonts);
}

pub(crate) fn install_theme(ctx: &egui::Context) {
    let p = pal();
    let accent = p.accent;
    let fg = p.text;
    let border = p.border;
    let bg = p.bg;
    let white = p.surface;

    let mut v = if is_dark() {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.window_fill = bg;
    v.panel_fill = bg;
    v.faint_bg_color = p.surface_2;
    v.extreme_bg_color = white;
    // `selection.stroke` is the foreground color of selected text and
    // selected `selectable_label` widgets, so it must contrast with the
    // selection fill (a blue stroke on blue fill made selected options
    // unreadable). Use the deeper accent for the fill as well.
    v.selection.bg_fill = p.accent_hover;
    v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = p.accent_text;

    let w = |state: &mut egui::style::WidgetVisuals| {
        state.weak_bg_fill = white;
        state.bg_fill = white;
        state.fg_stroke = egui::Stroke::new(1.0_f32, fg);
        state.bg_stroke = egui::Stroke::new(1.0_f32, border);
        state.corner_radius = egui::CornerRadius::same(RADIUS_CONTROL);
    };
    w(&mut v.widgets.noninteractive);
    w(&mut v.widgets.inactive);
    v.handle_shape = egui::style::HandleShape::Circle;
    v.slider_trailing_fill = true;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, fg);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(RADIUS_CONTROL);
    v.widgets.active.weak_bg_fill = accent;
    v.widgets.active.bg_fill = accent;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    v.widgets.active.corner_radius = egui::CornerRadius::same(RADIUS_CONTROL);
    v.widgets.open.bg_fill = accent;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.open.corner_radius = egui::CornerRadius::same(RADIUS_CONTROL);

    ctx.set_visuals(v);
    let font_px = crate::ui::tokens::font_px;
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(SPACE_2, SPACE_2);
        s.spacing.button_padding = egui::vec2(SPACE_3, 6.0);
        s.spacing.interact_size.y = font_px(24.0).max(26.0);
        s.spacing.menu_margin = egui::Margin::same(6);
        s.animation_time = 0.12;
        s.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(font_px(9.0)),
        );
        s.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(font_px(13.0)),
        );
        s.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(font_px(13.0)),
        );
        s.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(font_px(18.0)),
        );
        s.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::monospace(font_px(13.0)),
        );
    });
}

pub(crate) fn install_icons(ctx: &egui::Context) -> Icons {
    let mut map = HashMap::new();
    for (name, raw_svg) in ICON_SVGS {
        // Normalize dark/white icon fills to white so callers can tint them for
        // either light or dark theme.
        let bytes = String::from_utf8_lossy(raw_svg)
            .replace("#1f1f1f", "#ffffff")
            .into_bytes();
        let Ok(tree) = resvg::usvg::Tree::from_data(&bytes, &resvg::usvg::Options::default())
        else {
            continue;
        };
        let mut pixmap = resvg::tiny_skia::Pixmap::new(80, 80).unwrap();
        let size = tree.size();
        let scale = 80.0 / size.width().max(size.height());
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let ci = egui::ColorImage::from_rgba_premultiplied([80, 80], pixmap.data());
        let tex = ctx.load_texture(format!("icon:{name}"), ci, egui::TextureOptions::LINEAR);
        map.insert(
            name.to_string(),
            IconTex {
                tex,
                size: egui::vec2(80.0, 80.0),
            },
        );
    }
    Icons { map }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_subset_font_loads_and_covers_locale_characters() {
        use ab_glyph::{Font, FontArc, GlyphId};
        let font = FontArc::try_from_slice(crate::ui::theme::BUNDLED_UI_FONT).unwrap();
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
