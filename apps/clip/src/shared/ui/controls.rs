//! Small pieces the screens are built from. The series' toolbar groups and
//! buttons come from `ttukttak_ui::controls`; here are side-panel sections
//! and rows, joined choice buttons, tabs, colour wells and labelled buttons.

use eframe::egui;

pub use ttukttak_ui::controls::{group, panel_tabs as tabs, segmented, setting_row, small_icon, tool_button};

use super::icons::Icon;

/// A small button with an icon before its words.
pub fn icon_label_button(ui: &mut egui::Ui, icon: Icon, label: &str, tip: &str) -> egui::Response {
    ttukttak_ui::controls::icon_text_button(ui, icon, label, tip)
}

/// A fold-away part of a side panel; on a page of its own (see `set_flat`)
/// a plain heading over its body, always open.
pub fn section(ui: &mut egui::Ui, title: &str, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    let flat = ui.data(|d| d.get_temp::<bool>(flat_id())).unwrap_or(false);
    ttukttak_ui::controls::fold(ui, title, title, open, flat, body);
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

