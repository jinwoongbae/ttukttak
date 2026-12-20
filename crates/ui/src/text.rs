//! The words that order a screen, from the top down: a panel's title, a
//! section's heading, a caption over a group, and a hint under something.
//! One look each, the same in every program.

use egui::{self, RichText, Sense, Stroke};

use crate::theme::{self, size, space};

/// The name at the top of a panel (레이어, 속성, 프로젝트), in 뚝딱체.
pub fn panel_title(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(RichText::new(text).font(theme::title_font(size::TITLE)).color(theme::TEXT))
}

/// A section's heading inside a panel; a line above it unless `first`.
pub fn section(ui: &mut egui::Ui, title: &str, first: bool) {
    if !first {
        ui.add_space(space::L);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, theme::BORDER));
        ui.add_space(space::M + space::XS);
    }
    ui.label(RichText::new(title).size(size::BODY).strong().color(theme::TEXT));
    ui.add_space(space::S);
}

/// A small name over a group of things (테마 색, 여백, 최근 문서).
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.add_space(space::S);
    ui.label(RichText::new(text).size(size::SMALL).color(theme::TEXT_DIM));
}

/// A line that explains, under or beside what it is about.
pub fn hint(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    ui.label(RichText::new(text.into()).size(size::SMALL).color(theme::TEXT_DIM))
}

/// What a list or panel says while it has nothing: dim words, centred, with
/// room above.
pub fn empty(ui: &mut egui::Ui, text: &str) {
    ui.add_space(space::XL);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(text).size(size::BODY).color(theme::TEXT_DIM));
    });
    ui.add_space(space::M);
}

/// The same, as a plain line at the left, for a short note in a panel
/// (선택된 객체 없음).
pub fn none(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(RichText::new(text).size(size::BODY).color(theme::TEXT_DIM))
}
