//! Fonts, theme and icon loading.

use std::collections::HashMap;
use std::fs;

use egui::{Color32, FontFamily, TextureHandle, Vec2};

use crate::ui::tokens::{RADIUS_CONTROL, SPACE_2, SPACE_3, is_dark, pal};

pub(crate) const ICON_NAMES: [&str; 18] = [
    "ic_folder_upward",
    "ic_refresh",
    "ic_search",
    "ic_cancel",
    "ic_zoom_in",
    "ic_zoom_out",
    "ic_sort",
    "ic_copy",
    "ic_folder",
    "ic_file_image",
    "ic_arrow_circle_left",
    "ic_arrow_circle_right",
    "ic_home",
    "ic_image",
    "ic_desktop",
    "ic_download",
    "ic_folder_tree",
    "ic_drive",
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

pub(crate) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "C:\\Windows\\Fonts\\simfang.ttf",
        "C:\\Windows\\Fonts\\simkai.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
        "/usr/share/fonts/opentype/source-han-sans/SourceHanSansCN-Regular.otf",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
    ];
    for c in candidates {
        if let Ok(bytes) = fs::read(c)
            && ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok()
        {
            fonts
                .font_data
                .insert("cjk".into(), egui::FontData::from_owned(bytes).into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            break;
        }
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
    v.selection.bg_fill = accent;
    v.selection.stroke = egui::Stroke::new(1.0_f32, p.accent_hover);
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
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(SPACE_2, SPACE_2);
        s.spacing.button_padding = egui::vec2(SPACE_3, 6.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.animation_time = 0.12;
    });
}

pub(crate) fn install_icons(ctx: &egui::Context) -> Icons {
    let mut map = HashMap::new();
    for name in ICON_NAMES {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("icons")
            .join(format!("{}.svg", name));
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        // Normalize dark/white icon fills to white so callers can tint them for
        // either light or dark theme.
        let bytes = String::from_utf8_lossy(&bytes)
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
