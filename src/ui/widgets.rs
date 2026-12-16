//! Reusable widgets built on the design tokens.

use egui::{Ui, Vec2};

use crate::ui::theme::Icons;
use crate::ui::tokens::{HIT_MAIN, pal};

pub(crate) fn icon_button(ui: &mut Ui, icons: &Icons, name: &str, tip: &str) -> bool {
    if let Some(icon) = icons.texture(name) {
        let img = egui::Image::new(egui::load::SizedTexture::new(
            icon.tex.id(),
            icon.size * 0.25,
        ))
        .tint(pal().text);
        ui.add(
            egui::Button::image(img)
                .frame(false)
                .min_size(Vec2::splat(HIT_MAIN)),
        )
        .on_hover_text(tip)
        .clicked()
    } else {
        ui.add(egui::Button::new(tip)).clicked()
    }
}
