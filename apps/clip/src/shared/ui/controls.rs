//! Small pieces the screens are built from. The series' toolbar groups and
//! buttons come from `ttukttak_ui::controls`; here are side-panel sections
//! and rows, joined choice buttons, tabs, colour wells and labelled buttons.

use eframe::egui::{self, Color32, Rect, Sense, Stroke};

pub use ttukttak_ui::controls::{group, small_icon, tool_button};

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

/// A heading over one part of a side panel that is always open; a thin line
/// above it when it is not the `first`.
pub fn panel_heading(ui: &mut egui::Ui, title: &str, first: bool) {
    if !first {
        ui.add_space(12.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, theme::BORDER));
        ui.add_space(10.0);
    }
    ui.label(egui::RichText::new(title).size(13.0).strong().color(theme::TEXT));
    ui.add_space(4.0);
}

/// How wide the names in `setting_row` are, so every row's controls line up.
pub const ROW_LABEL_W: f32 = 76.0;

/// One setting: its name in a column of its own, then its controls.
pub fn setting_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(26.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ROW_LABEL_W, 26.0), Sense::hover());
        ui.painter().text(egui::pos2(r.left(), r.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), theme::TEXT_DIM);
        add(ui);
    });
    ui.add_space(2.0);
}

/// One choice out of a few, as joined buttons across the room left. Each
/// item: its value, its words, its tip (empty for none). `disabled`: why it
/// cannot be used now. The chosen value, when one is clicked.
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: Option<T>, items: &[(T, &str, &str)], disabled: Option<&str>) -> Option<T> {
    let (row, back) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), Sense::hover());
    let id = back.id;
    if let Some(why) = disabled {
        back.on_hover_text(why);
    }
    let p = ui.painter();
    let px = |v: f32| (v * p.pixels_per_point()).round() / p.pixels_per_point();
    // Every edge on a whole pixel, so the chosen box sits square in its slot.
    let n = items.len().max(1);
    let edge = |i: usize| px(row.left() + row.width() * i as f32 / n as f32);
    p.rect_filled(row, 5.0, Color32::from_rgb(38, 42, 48));
    p.rect_stroke(row, 5.0, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let mut picked = None;
    for (i, (v, label, tip)) in items.iter().enumerate() {
        let r = Rect::from_x_y_ranges(edge(i)..=edge(i + 1), row.y_range());
        let on = cur == Some(*v);
        let sense = if disabled.is_some() { Sense::hover() } else { Sense::click() };
        let mut resp = ui.interact(r, id.with(("segment", i)), sense);
        let inner = r.shrink(2.0);
        if on {
            p.rect_filled(inner, 4.0, if disabled.is_some() { theme::HOVER } else { theme::ACCENT_DIM });
            if disabled.is_none() {
                p.rect_stroke(inner, 4.0, Stroke::new(1.0, theme::ACCENT), egui::StrokeKind::Inside);
            }
        } else if resp.hovered() && disabled.is_none() {
            p.rect_filled(inner, 4.0, theme::HOVER);
        } else if i > 0 && cur != Some(items[i - 1].0) {
            // A hairline between two plain neighbours.
            p.vline(r.left(), r.shrink2(egui::vec2(0.0, 7.0)).y_range(), Stroke::new(1.0, theme::BORDER));
        }
        let col = if disabled.is_some() { theme::TEXT_DIM.gamma_multiply(0.7) } else if on { Color32::WHITE } else if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM };
        // The UI font sits low in its line; lift it so the letters are
        // centred in the box, not their line.
        p.text(egui::pos2(r.center().x, px(r.center().y - 1.5)), egui::Align2::CENTER_CENTER, *label, egui::FontId::proportional(12.5), col);
        if disabled.is_none() {
            resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if !tip.is_empty() {
                resp = resp.on_hover_text(*tip);
            }
            if resp.clicked() {
                picked = Some(*v);
            }
        }
    }
    picked
}

/// A colour well for an RGBA colour (not premultiplied): the series' palette.
pub fn color_button(ui: &mut egui::Ui, c: &mut [u8; 4]) -> egui::Response {
    ttukttak_ui::color::color_well(ui, c, true)
}

/// A panel's tabs: one row across the panel, the open one in bright text over
/// an accent line. The words never move, whatever the state.
pub fn tabs<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: &mut T, items: &[(T, &str)]) {
    let h = 30.0;
    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
    let w = row.width() / items.len().max(1) as f32;
    let p = ui.painter();
    p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, theme::BORDER));
    for (i, (v, label)) in items.iter().enumerate() {
        let r = Rect::from_min_size(egui::pos2(row.left() + i as f32 * w, row.top()), egui::vec2(w, h));
        let resp = ui.interact(r, ui.scope_id().with(("tab", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = *cur == *v;
        if resp.hovered() && !on {
            p.rect_filled(r.shrink2(egui::vec2(2.0, 3.0)), 4.0, theme::HOVER);
        }
        if on {
            p.rect_filled(Rect::from_min_max(egui::pos2(r.left() + 6.0, r.bottom() - 2.0), egui::pos2(r.right() - 6.0, r.bottom())), 0.0, theme::ACCENT);
        }
        let col = if on { Color32::WHITE } else if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM };
        p.text(r.center() - egui::vec2(0.0, 1.0), egui::Align2::CENTER_CENTER, *label, egui::FontId::proportional(13.5), col);
        if resp.clicked() {
            *cur = *v;
        }
    }
    ui.add_space(6.0);
}
