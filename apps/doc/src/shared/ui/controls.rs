//! Small pieces the screens are built from. The series' toolbar groups and
//! buttons come from `ttukttak_ui::controls`; here are the ones only a
//! document needs (B I U S, 가+/가-) and section titles.

use eframe::egui::{self, Color32, Rect, Sense};

pub use ttukttak_ui::controls::{BTN, group, small_frame, small_icon, tool_button};

use super::icons;
use super::theme;

/// The 글자 색 / 형광펜 split buttons.
pub const COLOR_W: f32 = 40.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Deco {
    Bold,
    Italic,
    Underline,
    Strike,
    Sup,
    Sub,
}

/// B I U S x² x₂, drawn by hand so every letter sits on the same line and the
/// marks (underline, strike, the small 2) land in the same place.
pub fn deco_button(ui: &mut egui::Ui, deco: Deco, on: bool, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(BTN, Sense::click());
    small_frame(ui, rect, &resp, on);
    let col = if on || resp.hovered() { Color32::WHITE } else { theme::TEXT };
    let p = ui.painter();
    let c = rect.center();
    let font = egui::FontId::proportional(14.0);
    let snap = |v: f32| (v * p.pixels_per_point()).round() / p.pixels_per_point();
    match deco {
        Deco::Bold => {
            // Fake bold: the letter twice, a hair apart.
            p.text(c + egui::vec2(-0.4, 0.0), egui::Align2::CENTER_CENTER, "B", font.clone(), col);
            p.text(c + egui::vec2(0.4, 0.0), egui::Align2::CENTER_CENTER, "B", font, col);
        }
        Deco::Italic => {
            let job = egui::text::LayoutJob::simple_singleline("I".into(), font, col);
            let mut job = job;
            job.sections[0].format.italics = true;
            let g = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(c - g.size() / 2.0, g, col);
        }
        Deco::Underline | Deco::Strike => {
            p.text(c, egui::Align2::CENTER_CENTER, if deco == Deco::Underline { "U" } else { "S" }, font, col);
            let y = snap(if deco == Deco::Underline { c.y + 7.5 } else { c.y + 0.5 });
            let k = Rect::from_min_max(egui::pos2(c.x - 5.5, y - 0.6), egui::pos2(c.x + 5.5, y + 0.6));
            p.rect_filled(k, 0.0, col);
        }
        Deco::Sup | Deco::Sub => {
            p.text(c + egui::vec2(-2.5, 0.5), egui::Align2::CENTER_CENTER, "x", egui::FontId::proportional(14.0), col);
            let dy = if deco == Deco::Sup { -4.5 } else { 5.0 };
            p.text(c + egui::vec2(4.5, dy), egui::Align2::CENTER_CENTER, "2", egui::FontId::proportional(9.0), if on { Color32::WHITE } else { theme::ACCENT });
        }
    }
    resp.on_hover_text(tip)
}

/// 가+ / 가-: the letter with a small crisp + or − beside it.
pub fn size_step_button(ui: &mut egui::Ui, up: bool, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(BTN, Sense::click());
    small_frame(ui, rect, &resp, false);
    let col = if resp.hovered() { Color32::WHITE } else { theme::TEXT };
    let p = ui.painter();
    let c = rect.center();
    p.text(c + egui::vec2(-2.5, 0.5), egui::Align2::CENTER_CENTER, "가", egui::FontId::proportional(if up { 14.0 } else { 11.5 }), col);
    let m = c + egui::vec2(7.0, -5.0);
    if up {
        icons::plus(p, m, 3.0, 1.5, theme::ACCENT);
    } else {
        icons::minus(p, m, 3.0, 1.5, theme::ACCENT);
    }
    resp.on_hover_text(tip)
}

pub fn section_title(ui: &mut egui::Ui, t: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(t).size(11.5).color(theme::TEXT_DIM));
}
