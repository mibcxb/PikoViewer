//! Reusable widgets built on the design tokens.

use egui::{Response, RichText, Ui, Vec2};

use crate::ui::theme::Icons;
use crate::ui::tokens::{
    FONT_BODY, FONT_BODY_SM, FONT_TITLE, HIT_MAIN, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_6, pal,
};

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

pub(crate) fn primary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(FONT_BODY).color(pal().surface))
            .fill(pal().accent_text)
            .corner_radius(RADIUS_CONTROL),
    )
}

/// Centered empty state. Returns true if the action button was clicked.
#[allow(dead_code)]
pub(crate) fn empty_state(ui: &mut Ui, title: &str, hint: &str, action: &str) -> bool {
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.add_space(SPACE_6);
        ui.label(
            RichText::new(title)
                .size(FONT_TITLE)
                .strong()
                .color(pal().text),
        );
        ui.add_space(SPACE_2);
        ui.label(RichText::new(hint).size(FONT_BODY_SM).color(pal().text_2));
        if !action.is_empty() {
            ui.add_space(SPACE_3);
            clicked = primary_button(ui, action).clicked();
        }
    });
    clicked
}
