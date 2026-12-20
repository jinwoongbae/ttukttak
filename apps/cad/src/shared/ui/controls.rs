//! Small pieces the screen is built from. The series' ribbon groups and
//! tool buttons come from `ttukttak_ui::controls`; here are menu items, small
//! buttons, section titles, toggles, tooltips.

use crate::shared::ui::icons::Icon;
use crate::shared::ui::theme;
use eframe::egui::{self, Color32, Stroke};
use ttukttak_ui::controls::words;

pub use ttukttak_ui::controls::{group_body, tool_button, tool_toggle, tooltip_box};

pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    ttukttak_ui::controls::menu_entry(ui, true, label, shortcut).clicked()
}

pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str) -> egui::Response {
    ttukttak_ui::controls::small_icon(ui, icon, false, tip)
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    ttukttak_ui::text::caption(ui, title);
    ui.add_space(2.0);
}

pub fn chip(ui: &mut egui::Ui, on: &mut bool, label: &str, key: &str) {
    let text = egui::RichText::new(label).size(12.0).color(if *on { Color32::WHITE } else { theme::TEXT_DIM });
    let r = ui.add(egui::Button::new(words(ui, text)).fill(if *on { theme::ACCENT_DIM } else { Color32::TRANSPARENT }).stroke(Stroke::new(1.0, if *on { theme::ACCENT } else { theme::BORDER })).corner_radius(10));
    if r.on_hover_text(format!("{label} 켜기/끄기 ({key})")).clicked() {
        *on = !*on;
    }
}

