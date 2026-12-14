//! Fonts, theme and icon loading.

use std::collections::HashMap;
use std::fs;

use egui::{Color32, FontFamily};
use egui_extras::RetainedImage;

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
        if let Ok(bytes) = fs::read(c) {
            if ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok() {
                fonts
                    .font_data
                    .insert("cjk".into(), egui::FontData::from_owned(bytes));
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    fonts.families.entry(family).or_default().push("cjk".into());
                }
                break;
            }
        }
    }
    ctx.set_fonts(fonts);
}

pub(crate) fn install_theme(ctx: &egui::Context) {
    let accent = Color32::from_rgb(0, 122, 255);
    let fg = Color32::from_rgb(45, 45, 52);
    let border = Color32::from_rgb(226, 226, 233);
    let bg = Color32::from_rgb(247, 247, 250);
    let white = Color32::WHITE;

    let mut v = egui::Visuals::light();
    v.window_fill = bg;
    v.panel_fill = bg;
    v.faint_bg_color = Color32::from_rgb(241, 241, 245);
    v.extreme_bg_color = white;
    v.selection.bg_fill = accent;
    v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(0, 90, 200));
    v.hyperlink_color = accent;

    let w = |state: &mut egui::style::WidgetVisuals| {
        state.weak_bg_fill = white;
        state.bg_fill = white;
        state.fg_stroke = egui::Stroke::new(1.0_f32, fg);
        state.bg_stroke = egui::Stroke::new(1.0_f32, border);
        state.rounding = egui::Rounding::same(8.0);
    };
    w(&mut v.widgets.noninteractive);
    w(&mut v.widgets.inactive);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(236, 240, 248);
    v.widgets.hovered.bg_fill = Color32::from_rgb(236, 240, 248);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, fg);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(168, 188, 220));
    v.widgets.hovered.rounding = egui::Rounding::same(8.0);
    v.widgets.active.weak_bg_fill = accent;
    v.widgets.active.bg_fill = accent;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    v.widgets.active.rounding = egui::Rounding::same(8.0);
    v.widgets.open.bg_fill = accent;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.open.rounding = egui::Rounding::same(8.0);

    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.menu_margin = egui::Margin::same(6.0);
        s.animation_time = 0.12;
    });
}

pub(crate) fn install_icons(ctx: &egui::Context) -> HashMap<String, RetainedImage> {
    let names = [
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
    ];
    let mut map = HashMap::new();
    for n in names {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("icons")
            .join(format!("{}.svg", n));
        if let Ok(bytes) = fs::read(&p) {
            if let Ok(img) = RetainedImage::from_svg_bytes(n, &bytes) {
                map.insert(n.to_string(), img);
            }
        }
    }
    ctx.request_repaint();
    map
}
