//! Small pieces the screen is built from. The series' ribbon groups and
//! tool buttons come from `ttukttak_ui::controls`; here are menu items, small
//! buttons, section titles, toggles, tooltips.

use crate::shared::ui::icons::Icon;
use eframe::egui;

pub use ttukttak_ui::controls::{group_body, tool_button, tool_toggle, tooltip_box};

pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    ttukttak_ui::controls::menu_entry(ui, true, label, shortcut).clicked()
}

pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str) -> egui::Response {
    ttukttak_ui::controls::small_icon(ui, icon, false, tip)
}


