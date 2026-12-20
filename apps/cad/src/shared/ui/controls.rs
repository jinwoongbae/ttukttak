//! Small pieces the screen is built from. The series' ribbon groups and
//! tool buttons come from `ttukttak_ui::controls`; here are menu items, small
//! buttons, section titles, toggles, tooltips.

use crate::shared::ui::icons::{self, Icon};
use crate::shared::ui::theme;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, vec2};

pub use ttukttak_ui::controls::{group_body, tool_button, tool_toggle};

pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let r = ui.add(egui::Button::new(label).shortcut_text(shortcut).min_size(vec2(200.0, 0.0)));
    if r.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, Color32::from_rgb(56, 61, 70));
    }
    icons::paint(ui.painter(), rect.shrink(4.0), icon, if resp.hovered() { Color32::WHITE } else { theme::TEXT });
    resp.on_hover_text(tip)
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).small().strong().color(theme::TEXT_DIM));
    ui.add_space(2.0);
}

pub fn chip(ui: &mut egui::Ui, on: &mut bool, label: &str, key: &str) {
    let text = egui::RichText::new(label).size(12.0).color(if *on { Color32::WHITE } else { theme::TEXT_DIM });
    let r = ui.add(egui::Button::new(text).fill(if *on { theme::ACCENT_DIM } else { Color32::TRANSPARENT }).stroke(Stroke::new(1.0, if *on { theme::ACCENT } else { theme::BORDER })).corner_radius(10));
    if r.on_hover_text(format!("{label} 켜기/끄기 ({key})")).clicked() {
        *on = !*on;
    }
}

pub fn tooltip_box(p: &egui::Painter, at: Pos2, text: &str, color: Color32) {
    let galley = p.layout_no_wrap(text.to_string(), FontId::proportional(12.0), color);
    let r = Rect::from_min_size(at, galley.size() + vec2(10.0, 6.0));
    p.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(22, 25, 30, 235));
    p.rect_stroke(r, 4.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.galley(at + vec2(5.0, 3.0), galley, color);
}
