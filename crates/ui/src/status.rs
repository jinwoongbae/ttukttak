//! What goes in the bar at the bottom of every program: one row, things on
//! the left and on the right, the same gap and text size everywhere.
//!
//! ```ignore
//! status::bar(ui, |ui| { status::text(ui, "1 / 3쪽"); status::dim(ui, "HWPX"); },
//!                 |ui| { status::dim(ui, "객체 31"); });
//! ```

use egui::{Response, RichText};

use crate::theme::{self, size, space};

/// The row: `left` from the left edge, `right` from the right edge (its
/// first item furthest right).
pub fn bar(ui: &mut egui::Ui, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = space::M;
        left(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            right(ui);
        });
    });
}

fn words(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).size(size::BUTTON)
}

/// Plain words (the page, the status line).
pub fn text(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    ui.label(words(t).color(theme::TEXT))
}

/// Quieter words (file kind, counts).
pub fn dim(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    ui.label(words(t).color(theme::TEXT_DIM))
}

/// Numbers that must not jiggle as they change (coordinates).
pub fn mono(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    ui.label(RichText::new(t.into()).monospace().color(theme::TEXT_DIM))
}

/// Something to notice (a warning, a failed save).
pub fn warn(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    ui.label(words(t).color(theme::WARN))
}

/// A mark in the program's accent (● 고침).
pub fn mark(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    let a = crate::controls::accent(ui).main;
    ui.label(words(t).color(a))
}

/// The program's version, first in `right` so it sits at the far right,
/// followed by a [`divider`]: so the version installed on any computer can
/// be told at a glance. Pass `env!("CARGO_PKG_VERSION")` of the program.
pub fn version(ui: &mut egui::Ui, v: &str) {
    ui.label(RichText::new(format!("v{v}")).size(size::SMALL).color(theme::TEXT_DIM)).on_hover_text("프로그램 버전");
    divider(ui);
}

/// A thin upright line between groups.
pub fn divider(ui: &mut egui::Ui) {
    let h = size::BUTTON + space::S;
    let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, h), egui::Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0, theme::BORDER_STRONG));
}
