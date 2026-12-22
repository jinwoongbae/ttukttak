//! The row of open files (documents, drawings, projects) under the toolbar:
//! one tab each with its kind, name and close button, and a new-tab button.
//! Each program says how a file's kind looks and what its files are called.

use egui::{self, Color32, Painter, Rect, Sense, Stroke};

use crate::controls::{accent, text_centered};
use crate::icons;
use crate::theme::{self, radius};

/// How big a tab is.
pub const TAB_W: f32 = 196.0;
pub const TAB_H: f32 = 34.0;

/// Draws a badge in the box given, faded by the factor.
pub type Painting<'a> = dyn Fn(&Painter, Rect, f32) + 'a;

/// The mark at a tab's left that says what kind of file it is.
pub enum Badge<'a> {
    /// A few letters on a colour: "W", "한", "DXF".
    Letters(&'a str, Color32),
    /// A blank sheet with a folded corner: a new file never saved.
    Blank,
    /// An icon drawn by the program (on the 24-unit icon grid, margins
    /// and all), in the box given, faded by the factor.
    Paint(Box<Painting<'a>>),
}

/// One tab as shown.
pub struct Tab<'a> {
    pub name: String,
    /// Changed since saved: a dot in place of the close button.
    pub dirty: bool,
    /// Shown under the pointer (say the file's path).
    pub tip: String,
    pub badge: Badge<'a>,
}

pub enum Action {
    Switch(usize),
    Close(usize),
    New,
}

/// The frame of the status bar along the window's bottom.
pub fn status_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL_DARK).stroke(Stroke::new(1.0, theme::BORDER)).inner_margin(egui::Margin::symmetric(10, 4))
}

/// The frame of the panel the tab row sits in.
pub fn panel_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL_DARK).stroke(Stroke::new(1.0, theme::BORDER)).inner_margin(egui::Margin::symmetric(0, 1))
}

/// The tabs, `active` the one shown, and the new-tab button whose tip is
/// `new_tip` ("새 문서 (Ctrl+N)"); what was clicked.
pub fn show(ui: &mut egui::Ui, tabs: &[Tab], active: usize, new_tip: &str) -> Option<Action> {
    let mut action = None;
    egui::ScrollArea::horizontal().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(theme::space::M);
            let mut rects = Vec::new();
            let mut hov = None;
            for (i, t) in tabs.iter().enumerate() {
                let (rect, hovered, act) = tab(ui, i, t, i == active);
                rects.push(rect);
                if hovered {
                    hov = Some(i);
                }
                if act.is_some() {
                    action = act;
                }
            }
            dividers(ui, &rects, active, hov);
            ui.add_space(6.0);
            if new_button(ui, new_tip) {
                action = Some(Action::New);
            }
        });
    });
    action
}

/// One tab: the kind, the name (cut with "…"), and the close button (a dot
/// while unsaved and not pointed at). Its place, whether it is pointed at,
/// and what was clicked.
fn tab(ui: &mut egui::Ui, i: usize, t: &Tab, active: bool) -> (Rect, bool, Option<Action>) {
    let a = accent(ui);
    let mut action = None;
    let (outer, resp) = ui.allocate_exact_size(egui::vec2(TAB_W, TAB_H), Sense::click());
    let rect = outer.shrink2(egui::vec2(3.0, 4.0));
    let hovered = resp.hovered();
    let x_rect = Rect::from_center_size(egui::pos2(rect.right() - 15.0, rect.center().y), egui::vec2(18.0, 18.0));
    let x_resp = ui.interact(x_rect, ui.scope_id().with(("tab-x", i)), Sense::click());
    // Pointing at its ✕ is pointing at the tab too.
    let hovered = hovered || x_resp.hovered();
    let p = ui.painter();
    if active {
        p.rect_filled(rect.translate(egui::vec2(0.0, 1.0)), radius::WINDOW, Color32::from_black_alpha(60));
        p.rect_filled(rect, radius::WINDOW, theme::RAISED);
        p.rect_stroke(rect, radius::WINDOW, Stroke::new(1.0, theme::BORDER_STRONG), egui::StrokeKind::Inside);
    } else if hovered {
        let fill = if resp.is_pointer_button_down_on() { theme::pressed(theme::SURFACE) } else { theme::SURFACE };
        p.rect_filled(rect, radius::WINDOW, fill);
    }
    let faded = if active || hovered { 1.0 } else { 0.7 };
    let badge = paint_badge(p, rect, &t.badge, faded);
    // The name, cut with "…" when long.
    let text_col = if active { Color32::WHITE } else if hovered { theme::TEXT } else { theme::TEXT_DIM };
    let max_w = x_rect.left() - badge.right() - 12.0;
    let font = egui::FontId::proportional(theme::size::BUTTON);
    let mut job = egui::text::LayoutJob::single_section(t.name.clone(), egui::TextFormat { font_id: font.clone(), color: text_col, ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: max_w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let (ink_top, ink_bottom) = crate::controls::ink_span(&galley);
    p.galley(crate::controls::snap(p, egui::pos2(badge.right() + 8.0, rect.center().y - (ink_top + ink_bottom) / 2.0)), galley, text_col);
    // The close button; a dot instead while unsaved and not pointed at.
    if t.dirty && !hovered && !x_resp.hovered() {
        p.circle_filled(x_rect.center(), 3.5, a.main);
    } else if active || hovered || x_resp.hovered() {
        if x_resp.hovered() {
            p.circle_filled(x_rect.center(), 9.0, crate::controls::hand_fill(&x_resp, theme::BORDER_STRONG, theme::BORDER_STRONG));
        }
        crate::controls::close_mark(p, x_rect.center(), 3.5, 1.3, if x_resp.hovered() { Color32::WHITE } else { theme::TEXT_DIM });
    }
    if x_resp.clicked() || resp.middle_clicked() {
        action = Some(Action::Close(i));
    } else if resp.clicked() {
        action = Some(Action::Switch(i));
    }
    resp.on_hover_text(if t.dirty { format!("{}\n바뀐 내용을 아직 저장하지 않았습니다", t.tip) } else { t.tip.clone() });
    x_resp.on_hover_text("닫기 (Ctrl+W)");
    (outer, hovered, action)
}

/// The kind mark at the tab's left; the room it took.
fn paint_badge(p: &Painter, rect: Rect, badge: &Badge, faded: f32) -> Rect {
    let left = rect.left() + 9.0;
    let square = Rect::from_min_size(egui::pos2(left, rect.center().y - 8.0), egui::vec2(16.0, 16.0));
    match badge {
        Badge::Letters(text, col) => {
            let font = egui::FontId::proportional(if text.chars().count() > 1 { 9.0 } else { 10.5 });
            let w = p.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x;
            let r = Rect::from_min_size(square.min, egui::vec2((w + 7.0).max(16.0).round(), 16.0));
            p.rect_filled(r, radius::BUTTON, col.gamma_multiply(faded));
            text_centered(p, r, text, font, Color32::WHITE);
            r
        }
        Badge::Blank => {
            let o = square.left_top();
            let pt = |x: f32, y: f32| o + egui::vec2(x, y);
            let k = Stroke::new(1.2, theme::TEXT_DIM.gamma_multiply(faded));
            p.add(egui::Shape::closed_line(vec![pt(3.0, 1.0), pt(10.0, 1.0), pt(13.5, 4.5), pt(13.5, 15.0), pt(3.0, 15.0)], k));
            p.add(egui::Shape::line(vec![pt(10.0, 1.0), pt(10.0, 4.5), pt(13.5, 4.5)], k));
            square
        }
        Badge::Paint(f) => {
            // Icons keep a margin inside their box: a larger box makes their
            // marks as big as the letters and the blank sheet.
            f(p, square.expand(3.0), faded);
            square
        }
    }
}

/// Lines between tabs, not beside the active one or the one pointed at.
fn dividers(ui: &egui::Ui, rects: &[Rect], active: usize, hov: Option<usize>) {
    let near = |j: usize| j == active || Some(j) == hov;
    for (i, r) in rects.iter().enumerate().skip(1) {
        if !near(i) && !near(i - 1) {
            ui.painter().vline(r.left(), r.y_range().shrink(10.0), Stroke::new(1.0, theme::BORDER));
        }
    }
}

/// The new-tab button, as tall as the tabs; true when clicked.
fn new_button(ui: &mut egui::Ui, tip: &str) -> bool {
    let (outer, resp) = ui.allocate_exact_size(egui::vec2(TAB_H, TAB_H), Sense::click());
    let r = outer.shrink2(egui::vec2(3.0, 4.0));
    let p = ui.painter();
    let (fill, line, plus) = if resp.is_pointer_button_down_on() {
        (theme::pressed(theme::RAISED), theme::BORDER_STRONG, Color32::WHITE)
    } else if resp.hovered() {
        (theme::RAISED, theme::BORDER_STRONG, Color32::WHITE)
    } else {
        (theme::SUNKEN, theme::BORDER, theme::TEXT)
    };
    p.rect_filled(r, radius::WINDOW, fill);
    p.rect_stroke(r, radius::WINDOW, Stroke::new(1.0, line), egui::StrokeKind::Inside);
    icons::plus(p, r.center(), 6.0, 2.0, plus);
    resp.on_hover_text(tip).clicked()
}
