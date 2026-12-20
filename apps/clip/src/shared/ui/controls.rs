//! Small pieces the screens are built from. The series' toolbar groups and
//! buttons come from `ttukttak_ui::controls`; here are side-panel sections
//! and rows, joined choice buttons, tabs, colour wells and labelled buttons.

use eframe::egui::{self, Color32, Rect, Sense};

pub use ttukttak_ui::controls::{group, panel_tabs as tabs, segmented, setting_row, small_icon, tool_button};
pub use ttukttak_ui::text::section as panel_heading;

use super::icons::{self, Icon};
use super::theme;

/// A small button with an icon before its words.
pub fn icon_label_button(ui: &mut egui::Ui, icon: Icon, label: &str, tip: &str) -> egui::Response {
    let font = egui::FontId::proportional(12.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, theme::TEXT);
    let size = egui::vec2(6.0 + 16.0 + 4.0 + galley.size().x + 8.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, 4.0, if resp.hovered() { theme::HOVER } else { Color32::from_rgb(38, 42, 48) });
    let col = if resp.hovered() { Color32::WHITE } else { theme::TEXT };
    let ir = Rect::from_center_size(egui::pos2(rect.left() + 6.0 + 8.0, rect.center().y), egui::vec2(16.0, 16.0));
    icons::paint(p, ir, icon, col, theme::ACCENT);
    p.galley(egui::pos2(ir.right() + 4.0, rect.center().y - galley.size().y / 2.0), galley, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
}

/// A fold-away part of a side panel; on a page of its own (see `set_flat`)
/// a plain heading over its body, always open.
pub fn section(ui: &mut egui::Ui, title: &str, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    if ui.data(|d| d.get_temp::<bool>(flat_id())).unwrap_or(false) {
        ui.label(egui::RichText::new(title).strong().color(theme::TEXT));
        ui.add_space(2.0);
        body(ui);
        ui.add_space(6.0);
    } else {
        egui::CollapsingHeader::new(egui::RichText::new(title).strong()).default_open(open).show(ui, body);
    }
}

fn flat_id() -> egui::Id {
    egui::Id::unique("controls::flat_sections")
}

/// Sections drawn from now on are plain headings (`true`) or fold away.
pub fn set_flat(ui: &egui::Ui, flat: bool) {
    ui.data_mut(|d| d.insert_temp(flat_id(), flat));
}

/// A colour well for an RGBA colour (not premultiplied): the series' palette.
pub fn color_button(ui: &mut egui::Ui, c: &mut [u8; 4]) -> egui::Response {
    ttukttak_ui::color::color_well(ui, c, true)
}

