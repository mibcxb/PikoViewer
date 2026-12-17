//! Design tokens: colors, spacing, radii and type sizes.

pub(crate) mod light {
    use egui::Color32;

    pub(crate) const BG: Color32 = Color32::from_rgb(0xF8, 0xFA, 0xFC);
    pub(crate) const SURFACE: Color32 = Color32::WHITE;
    pub(crate) const SURFACE_2: Color32 = Color32::from_rgb(0xF1, 0xF5, 0xFD);
    pub(crate) const HOVER: Color32 = Color32::from_rgb(0xEF, 0xF6, 0xFF);
    pub(crate) const BORDER: Color32 = Color32::from_rgb(0xE4, 0xEC, 0xFC);
    pub(crate) const BORDER_STRONG: Color32 = Color32::from_rgb(0xCB, 0xD5, 0xE1);
    pub(crate) const TEXT: Color32 = Color32::from_rgb(0x0F, 0x17, 0x2A);
    pub(crate) const TEXT_2: Color32 = Color32::from_rgb(0x47, 0x55, 0x69);
    pub(crate) const TEXT_MUTED: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B);
    pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x3B, 0x82, 0xF6);
    pub(crate) const ACCENT_TEXT: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
    pub(crate) const ACCENT_HOVER: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);
    pub(crate) const SELECTION_BG: Color32 = Color32::from_rgb(0xDB, 0xEA, 0xFE);
    pub(crate) const DANGER: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26);
}

pub(crate) mod dark {
    use egui::Color32;

    pub(crate) const CANVAS: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0E);
    pub(crate) const PANEL: Color32 = Color32::from_rgb(0x15, 0x17, 0x1A);
    pub(crate) const PANEL_2: Color32 = Color32::from_rgb(0x1D, 0x20, 0x24);
    pub(crate) const HOVER: Color32 = Color32::from_rgb(0x22, 0x27, 0x2E);
    pub(crate) const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x34);
    pub(crate) const BORDER_STRONG: Color32 = Color32::from_rgb(0x3A, 0x40, 0x48);
    pub(crate) const SELECTION_BG: Color32 = Color32::from_rgb(0x1E, 0x3A, 0x5F);
    pub(crate) const TEXT: Color32 = Color32::from_rgb(0xED, 0xEE, 0xF0);
    pub(crate) const TEXT_2: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xAA);
    pub(crate) const TEXT_MUTED: Color32 = Color32::from_rgb(0x7D, 0x84, 0x8D);
    pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x0A, 0x84, 0xFF);
    pub(crate) const ACCENT_TEXT: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);
}

/// Runtime UI palette switchable between light and dark browser themes.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) bg: egui::Color32,
    pub(crate) surface: egui::Color32,
    pub(crate) surface_2: egui::Color32,
    pub(crate) hover: egui::Color32,
    pub(crate) border: egui::Color32,
    pub(crate) border_strong: egui::Color32,
    pub(crate) text: egui::Color32,
    pub(crate) text_2: egui::Color32,
    pub(crate) text_muted: egui::Color32,
    pub(crate) accent: egui::Color32,
    pub(crate) accent_text: egui::Color32,
    pub(crate) accent_hover: egui::Color32,
    pub(crate) selection_bg: egui::Color32,
    pub(crate) danger: egui::Color32,
}

const LIGHT_PALETTE: Palette = Palette {
    bg: light::BG,
    surface: light::SURFACE,
    surface_2: light::SURFACE_2,
    hover: light::HOVER,
    border: light::BORDER,
    border_strong: light::BORDER_STRONG,
    text: light::TEXT,
    text_2: light::TEXT_2,
    text_muted: light::TEXT_MUTED,
    accent: light::ACCENT,
    accent_text: light::ACCENT_TEXT,
    accent_hover: light::ACCENT_HOVER,
    selection_bg: light::SELECTION_BG,
    danger: light::DANGER,
};

const DARK_PALETTE: Palette = Palette {
    bg: dark::CANVAS,
    surface: dark::PANEL,
    surface_2: egui::Color32::from_rgb(0x11, 0x13, 0x16),
    hover: dark::HOVER,
    border: dark::BORDER,
    border_strong: dark::BORDER_STRONG,
    text: dark::TEXT,
    text_2: dark::TEXT_2,
    text_muted: dark::TEXT_MUTED,
    accent: dark::ACCENT,
    accent_text: dark::ACCENT_TEXT,
    accent_hover: egui::Color32::from_rgb(0x38, 0x9B, 0xFF),
    selection_bg: dark::SELECTION_BG,
    danger: egui::Color32::from_rgb(0xF8, 0x71, 0x71),
};

static DARK_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn set_dark(dark: bool) {
    DARK_MODE.store(dark, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn is_dark() -> bool {
    DARK_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) const DEFAULT_FONT_SCALE: f32 = 1.10;
pub(crate) const MIN_FONT_SCALE: f32 = 0.85;
pub(crate) const MAX_FONT_SCALE: f32 = 1.50;
static FONT_SCALE_BITS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(DEFAULT_FONT_SCALE.to_bits());

pub(crate) fn clamp_font_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
    } else {
        DEFAULT_FONT_SCALE
    }
}

pub(crate) fn set_font_scale(scale: f32) -> f32 {
    let scale = clamp_font_scale(scale);
    FONT_SCALE_BITS.store(scale.to_bits(), std::sync::atomic::Ordering::Relaxed);
    scale
}

pub(crate) fn font_scale() -> f32 {
    f32::from_bits(FONT_SCALE_BITS.load(std::sync::atomic::Ordering::Relaxed))
}

pub(crate) fn font_px(px: f32) -> f32 {
    px * font_scale()
}

pub(crate) fn parse_font_scale_percent(input: &str) -> Option<f32> {
    let trimmed = input.trim();
    let number = trimmed.strip_suffix('%').unwrap_or(trimmed).trim();
    let percent: f32 = number.parse().ok()?;
    percent
        .is_finite()
        .then(|| clamp_font_scale(percent / 100.0))
}

pub(crate) fn pal() -> &'static Palette {
    if is_dark() {
        &DARK_PALETTE
    } else {
        &LIGHT_PALETTE
    }
}

pub(crate) const SPACE_2: f32 = 8.0;
pub(crate) const SPACE_3: f32 = 12.0;

pub(crate) const RADIUS_CONTROL: u8 = 8;

pub(crate) const HIT_MAIN: f32 = 32.0;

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
    fn font_scale_clamps_out_of_range_values() {
        assert_eq!(clamp_font_scale(0.1), MIN_FONT_SCALE);
        assert_eq!(clamp_font_scale(9.0), MAX_FONT_SCALE);
        assert_eq!(clamp_font_scale(f32::NAN), DEFAULT_FONT_SCALE);
        assert_eq!(clamp_font_scale(1.25), 1.25);
    }

    #[test]
    fn font_scale_percent_input_accepts_displayed_format() {
        assert!((parse_font_scale_percent("135%").unwrap() - 1.35).abs() < 1e-6);
        assert!((parse_font_scale_percent(" 120 % ").unwrap() - 1.2).abs() < 1e-6);
        assert!((parse_font_scale_percent("110").unwrap() - 1.10).abs() < 1e-6);
        assert_eq!(parse_font_scale_percent("10"), Some(MIN_FONT_SCALE));
        assert_eq!(parse_font_scale_percent("abc"), None);
        assert_eq!(parse_font_scale_percent("NaN"), None);
    }
}
