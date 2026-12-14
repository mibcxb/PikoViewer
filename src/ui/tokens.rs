#![allow(dead_code)]

//! Design tokens: colors, spacing, radii and type sizes.

pub(crate) mod light {
    use egui::Color32;

    pub(crate) const BG: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xF8);
    pub(crate) const SURFACE: Color32 = Color32::WHITE;
    pub(crate) const SURFACE_2: Color32 = Color32::from_rgb(0xEE, 0xF0, 0xF3);
    pub(crate) const HOVER: Color32 = Color32::from_rgb(0xEC, 0xF0, 0xF8);
    pub(crate) const BORDER: Color32 = Color32::from_rgb(0xE2, 0xE5, 0xEA);
    pub(crate) const BORDER_STRONG: Color32 = Color32::from_rgb(0xC9, 0xCE, 0xD6);
    pub(crate) const TEXT: Color32 = Color32::from_rgb(0x1D, 0x21, 0x29);
    pub(crate) const TEXT_2: Color32 = Color32::from_rgb(0x5C, 0x64, 0x70);
    pub(crate) const TEXT_MUTED: Color32 = Color32::from_rgb(0x5F, 0x67, 0x73);
    pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x3B, 0x82, 0xF6);
    pub(crate) const ACCENT_TEXT: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
    pub(crate) const ACCENT_HOVER: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);
    pub(crate) const SELECTION_BG: Color32 = Color32::from_rgb(0xDB, 0xEA, 0xFE);
    pub(crate) const FOCUS: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
    pub(crate) const DISABLED: Color32 = Color32::from_rgb(0x9C, 0xA3, 0xAF);
    pub(crate) const SCROLLBAR: Color32 = Color32::from_rgb(0xC7, 0xCB, 0xD1);
    pub(crate) const DANGER: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26);
    pub(crate) const WARNING: Color32 = Color32::from_rgb(0xB4, 0x53, 0x09);
}

pub(crate) mod dark {
    use egui::Color32;

    pub(crate) const CANVAS: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0E);
    pub(crate) const PANEL: Color32 = Color32::from_rgb(0x15, 0x17, 0x1A);
    pub(crate) const PANEL_2: Color32 = Color32::from_rgb(0x1D, 0x20, 0x24);
    pub(crate) const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x34);
    pub(crate) const TEXT: Color32 = Color32::from_rgb(0xED, 0xEE, 0xF0);
    pub(crate) const TEXT_2: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xAA);
    pub(crate) const TEXT_MUTED: Color32 = Color32::from_rgb(0x7D, 0x84, 0x8D);
    pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x0A, 0x84, 0xFF);
    pub(crate) const ACCENT_TEXT: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);
    pub(crate) const ACCENT_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(10, 132, 255, 41);
    pub(crate) const FOCUS: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);
}

pub(crate) const SPACE_1: f32 = 4.0;
pub(crate) const SPACE_2: f32 = 8.0;
pub(crate) const SPACE_3: f32 = 12.0;
pub(crate) const SPACE_4: f32 = 16.0;
pub(crate) const SPACE_6: f32 = 24.0;

pub(crate) const RADIUS_SM: u8 = 6;
pub(crate) const RADIUS_CONTROL: u8 = 8;
pub(crate) const RADIUS_MD: u8 = 10;
pub(crate) const RADIUS_LG: u8 = 14;

pub(crate) const HIT_MIN: f32 = 24.0;
pub(crate) const HIT_MAIN: f32 = 32.0;

pub(crate) const FONT_CAPTION: f32 = 11.0;
pub(crate) const FONT_BODY_SM: f32 = 12.0;
pub(crate) const FONT_BODY: f32 = 13.0;
pub(crate) const FONT_TITLE: f32 = 15.0;
pub(crate) const FONT_VIEWER_TITLE: f32 = 18.0;
pub(crate) const FONT_MONO: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    fn linear(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(c: Color32) -> f32 {
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    fn ratio(a: Color32, b: Color32) -> f32 {
        let (l1, l2) = (luminance(a), luminance(b));
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }

    #[test]
    fn body_and_muted_text_meet_aa() {
        assert!(ratio(light::TEXT, light::SURFACE) >= 4.5);
        assert!(ratio(light::TEXT_2, light::SURFACE) >= 4.5);
        assert!(ratio(light::TEXT_MUTED, light::SURFACE) >= 4.5);
        assert!(ratio(light::TEXT_MUTED, light::BG) >= 4.5);
        assert!(ratio(dark::TEXT, dark::CANVAS) >= 4.5);
        assert!(ratio(dark::TEXT_2, dark::CANVAS) >= 4.5);
        assert!(ratio(dark::TEXT_MUTED, dark::CANVAS) >= 4.5);
        assert!(ratio(dark::ACCENT_TEXT, dark::CANVAS) >= 4.5);
    }

    #[test]
    fn accent_is_fill_only_not_small_text() {
        assert!(ratio(light::ACCENT, light::SURFACE) < 4.5);
        assert!(ratio(light::ACCENT_TEXT, light::SURFACE) >= 4.5);
    }

    #[test]
    fn hit_targets_meet_minimum() {
        let min = std::hint::black_box(HIT_MIN);
        let main = std::hint::black_box(HIT_MAIN);
        assert!(min >= 24.0);
        assert!(main >= 32.0);
    }
}
