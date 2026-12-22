//! Pieces every 뚝딱 program builds its screens from: ribbon groups with a
//! caption and a divider, big tool buttons, small icon buttons. They draw in
//! the program's accent, read from the look `theme::apply` set.

use egui::{self, Color32, Rect, Sense, Stroke, StrokeKind};

use crate::icons::Paint;
use crate::theme::{self, Accent};

/// The program's accent, as `theme::apply` set it.
pub fn accent(ui: &egui::Ui) -> Accent {
    let s = &ui.visuals().selection;
    Accent { main: s.stroke.color, dim: s.bg_fill }
}

/// Words centred in `rect`: their own letters' ink in the middle (not their
/// line, which the Korean UI fonts sit low in), on a whole pixel. The one way
/// to put a label in a box.
pub fn text_centered(p: &egui::Painter, rect: Rect, text: &str, font: egui::FontId, color: Color32) {
    let g = p.layout_no_wrap(text.to_string(), font, color);
    let (top, bottom) = ink_span(&g);
    let x = rect.center().x - g.size().x / 2.0;
    let y = rect.center().y - (top + bottom) / 2.0;
    p.galley(snap(p, egui::pos2(x, y)), g, color);
}

/// Words with their left at `left` and their ink's middle on `rect`'s.
pub fn text_left(p: &egui::Painter, rect: Rect, left: f32, text: &str, font: egui::FontId, color: Color32) {
    let g = p.layout_no_wrap(text.to_string(), font, color);
    let (top, bottom) = ink_span(&g);
    p.galley(snap(p, egui::pos2(left, rect.center().y - (top + bottom) / 2.0)), g, color);
}

/// Words with their right at `right` and their ink's middle on `rect`'s.
pub fn text_right(p: &egui::Painter, rect: Rect, right: f32, text: &str, font: egui::FontId, color: Color32) {
    let g = p.layout_no_wrap(text.to_string(), font, color);
    let (top, bottom) = ink_span(&g);
    p.galley(snap(p, egui::pos2(right - g.size().x, rect.center().y - (top + bottom) / 2.0)), g, color);
}

/// One line of a [`title_and_hint`]: its words, size and colour.
pub type Line<'a> = (&'a str, f32, Color32);

/// A card's two lines: a title over a quieter hint, left at `left`, the
/// pair (by their ink, `space::S` apart) in the middle of `rect`'s height.
/// Gives back the middle of the title's letters (for a badge beside it).
pub fn title_and_hint(p: &egui::Painter, rect: Rect, left: f32, title: Line, hint: Line) -> f32 {
    let lay = |(t, size, col): Line| p.layout_no_wrap(t.to_string(), egui::FontId::proportional(size), col);
    let (gt, gh) = (lay(title), lay(hint));
    let ((tt, tb), (ht, hb)) = (ink_span(&gt), ink_span(&gh));
    let gap = theme::space::S + 1.0;
    let total = (tb - tt) + gap + (hb - ht);
    let top = rect.center().y - total / 2.0;
    p.galley(snap(p, egui::pos2(left, top - tt)), gt, title.2);
    p.galley(snap(p, egui::pos2(left, top + (tb - tt) + gap - ht)), gh, hint.2);
    top + (tb - tt) / 2.0
}

/// Letters whose tails hang below the line; their tails are left out when
/// centring, so "1080p" sits like "1080".
const TAILS: &str = "gjpqy,;()[]{}|/_";

/// From the top of a laid-out line, where its letters' ink starts and ends
/// (tails left out); the line's own top and bottom when it has no ink.
pub(crate) fn ink_span(g: &egui::Galley) -> (f32, f32) {
    let (mut top, mut bottom) = (f32::INFINITY, f32::NEG_INFINITY);
    for row in &g.rows {
        for gl in &row.row.glyphs {
            if gl.uv_rect.size.y <= 0.0 {
                continue;
            }
            let t = row.pos.y + gl.pos.y + gl.uv_rect.offset.y;
            let b = if TAILS.contains(gl.chr) { row.pos.y + gl.pos.y } else { t + gl.uv_rect.size.y };
            top = top.min(t);
            bottom = bottom.max(b);
        }
    }
    if top.is_finite() { (top, bottom) } else { (0.0, g.size().y) }
}

/// `pos` on a whole pixel; a half pixel left over goes above the words,
/// not below (the eye's middle is a little above the true one).
pub(crate) fn snap(p: &egui::Painter, pos: egui::Pos2) -> egui::Pos2 {
    let ppp = p.pixels_per_point();
    egui::pos2((pos.x * ppp).round() / ppp, (pos.y * ppp + 0.4).floor() / ppp)
}

/// An "✕": two strokes `arm` long each way from `centre`.
pub fn close_mark(p: &egui::Painter, centre: egui::Pos2, arm: f32, width: f32, color: Color32) {
    let k = Stroke::new(width, color);
    p.line_segment([centre - egui::vec2(arm, arm), centre + egui::vec2(arm, arm)], k);
    p.line_segment([centre + egui::vec2(-arm, arm), centre + egui::vec2(arm, -arm)], k);
}

/// The fill of a part under the hand: `hover` when pointed at, a little
/// deeper while held down, else `rest`.
pub fn hand_fill(resp: &egui::Response, rest: Color32, hover: Color32) -> Color32 {
    if resp.is_pointer_button_down_on() {
        theme::pressed(hover)
    } else if resp.hovered() {
        hover
    } else {
        rest
    }
}

/// A spot to press at `rect` (an icon in a row of a list or a track head):
/// lit under the pointer, deeper while held, drawn on `p`. The caller
/// paints what is in it on top.
pub fn spot(ui: &mut egui::Ui, p: &egui::Painter, rect: Rect, id: egui::Id) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    p.rect_filled(rect, theme::radius::BUTTON, hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
    resp
}

/// A tick box at `rect` (a 13-wide box in its middle): ticked in the
/// accent; the press flips `on`.
pub fn tick_box(ui: &mut egui::Ui, p: &egui::Painter, rect: Rect, id: egui::Id, on: &mut bool) -> egui::Response {
    let mut resp = ui.interact(rect, id, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let a = accent(ui);
    let bx = Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0));
    if *on {
        p.rect_filled(bx, 3.0, hand_fill(&resp, a.main, a.main));
        let c = bx.center();
        p.add(egui::Shape::line(vec![c + egui::vec2(-3.5, 0.0), c + egui::vec2(-1.0, 2.8), c + egui::vec2(3.8, -3.0)], Stroke::new(1.8, Color32::WHITE)));
    } else {
        p.rect_filled(bx, 3.0, hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
        p.rect_stroke(bx, 3.0, Stroke::new(1.2, if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM }), StrokeKind::Inside);
    }
    resp
}

/// The ★ that puts a thing in the favourites, at `rect`: filled in the
/// highlight colour when `on`.
pub fn star_toggle(ui: &mut egui::Ui, rect: Rect, id: egui::Id, on: bool) -> egui::Response {
    let p = ui.painter().clone();
    let resp = spot(ui, &p, rect, id);
    let col = if on { theme::HIGHLIGHT } else if resp.hovered() { theme::TEXT } else { Color32::from_gray(90) };
    crate::icons::star(&p, rect.center(), (rect.height() * 0.35).min(8.0), on, col);
    resp.on_hover_text(if on { "즐겨찾기에서 빼기" } else { "즐겨찾기에 넣기" })
}

/// The ▾ end of a box that opens a list, at `rect` (the box's right end):
/// lit under the pointer or while its list is `open`, deeper while held.
pub fn arrow_end(ui: &mut egui::Ui, rect: Rect, id: egui::Id, open: bool) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    let r = theme::radius::BUTTON as u8;
    let fill = if resp.is_pointer_button_down_on() { theme::pressed(theme::HOVER_STRONG) } else if resp.hovered() || open { theme::HOVER_STRONG } else { Color32::TRANSPARENT };
    p.rect_filled(rect, egui::CornerRadius { nw: 0, sw: 0, ne: r, se: r }, fill);
    drop_arrow(p, rect.center(), if resp.hovered() || open { Color32::WHITE } else { theme::TEXT_DIM });
    resp
}

/// A button of two parts, as in Word's colour buttons: the face (`main_w`
/// wide) does the thing, the ▾ end opens a list. The caller paints the
/// face's picture in `main`.
pub struct Split {
    pub main: Rect,
    pub main_resp: egui::Response,
    pub arrow_resp: egui::Response,
}

pub fn split_button(ui: &mut egui::Ui, id: egui::Id, size: egui::Vec2, main_w: f32, open: bool) -> Split {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let main = Rect::from_min_max(rect.min, egui::pos2(rect.left() + main_w, rect.bottom()));
    let arrow = Rect::from_min_max(egui::pos2(main.right(), rect.top()), rect.max);
    let main_resp = ui.interact(main, id.with("main"), Sense::click());
    let lit = ui.is_enabled() && (main_resp.hovered() || ui.rect_contains_pointer(arrow) || open);
    if lit {
        let p = ui.painter();
        p.rect_filled(rect, theme::radius::BUTTON, theme::HOVER);
        if main_resp.is_pointer_button_down_on() {
            let r = theme::radius::BUTTON as u8;
            p.rect_filled(main, egui::CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, theme::pressed(theme::HOVER));
        }
        p.vline(main.right(), rect.y_range().shrink(4.0), Stroke::new(1.0, theme::BORDER_STRONG));
    }
    let arrow_resp = arrow_end(ui, arrow, id.with("arrow"), open);
    Split { main, main_resp: main_resp.on_hover_cursor(egui::CursorIcon::PointingHand), arrow_resp: arrow_resp.on_hover_cursor(egui::CursorIcon::PointingHand) }
}

/// The close button of a window, panel or popup: an ✕ in a control-sized
/// square that lights under the pointer.
pub fn close_button(ui: &mut egui::Ui, tip: &str) -> egui::Response {
    let size = theme::height::CONTROL;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, theme::radius::BUTTON, hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
    close_mark(p, rect.center(), (size * 0.21).round(), 1.5, if resp.hovered() { Color32::WHITE } else { theme::TEXT_DIM });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
}

/// A ribbon group: its tools, a caption underneath, a divider after. In a
/// wrapping row a group that will not fit goes whole to the next row.
pub fn group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    // Its width as last drawn decides.
    let id = egui::Id::unique(("toolbar-group", title));
    let room = ui.max_rect().right() - ui.cursor().left();
    if let Some(w) = ui.data(|d| d.get_temp::<f32>(id))
        && w > room
        && ui.cursor().left() > ui.max_rect().left() + 10.0
    {
        ui.end_row();
    }
    let known = ui.data(|d| d.get_temp::<f32>(id)).is_some();
    let w = group_body(ui, title, add);
    ui.data_mut(|d| d.insert_temp(id, w));
    if !known {
        // Width not known yet: this frame's rows may be wrong, so draw it again
        // before anything shows.
        ui.ctx().request_discard("toolbar group measured");
    }
}

/// Draws a group where it stands (no wrapping); how wide it came out, with
/// its divider.
pub fn group_body(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) -> f32 {
    let body = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            ui.set_min_height(56.0);
            add(ui);
        });
        let (r, _) = ui.allocate_exact_size(egui::vec2(row.response.rect.width(), 16.0), Sense::hover());
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, title, egui::FontId::proportional(11.0), theme::TEXT_DIM);
    });
    ui.add_space(5.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, 66.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, theme::BORDER));
    ui.add_space(5.0);
    // The group and its divider (measured apart: the divider may have wrapped).
    body.response.rect.width() + 11.0
}

/// A big ribbon button: the icon over its name.
pub fn tool_button(ui: &mut egui::Ui, icon: impl Paint, label: &str, tip: &str) -> egui::Response {
    tool_toggle(ui, icon, label, false, tip)
}

/// A big ribbon button that shows whether it is `on` (say the tool in use).
pub fn tool_toggle(ui: &mut egui::Ui, icon: impl Paint, label: &str, on: bool, tip: &str) -> egui::Response {
    let a = accent(ui);
    // As wide as its name needs, never narrower than 42, so short names sit closer.
    let text_w = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.5), Color32::WHITE).size().x);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2((text_w + 10.0).max(42.0).round(), 56.0), Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(rect, 6.0, a.dim);
        p.rect_stroke(rect, 6.0, Stroke::new(1.0, a.main), StrokeKind::Inside);
    } else {
        p.rect_filled(rect, 6.0, hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
    }
    let col = if on { Color32::WHITE } else if resp.hovered() { Color32::from_rgb(240, 244, 250) } else { theme::TEXT };
    let ir = Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 19.0), egui::vec2(24.0, 24.0));
    // Not usable now: all grey, no accent, so it reads as off at a glance.
    let live = ui.is_enabled();
    let (col, mark) = if live { (col, a.main) } else { (theme::TEXT_DIM, theme::TEXT_DIM) };
    icon.paint(p, ir, col, mark);
    let text = if on { Color32::WHITE } else if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM };
    p.text(egui::pos2(rect.center().x, rect.bottom() - 10.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(11.5), text);
    resp.on_hover_text(tip)
}

/// The size of the ribbon's small buttons; every row of them shares it.
pub const BTN: egui::Vec2 = egui::vec2(theme::height::CONTROL, theme::height::CONTROL);

/// The background of a small button: accent when `on`, a tint under the pointer.
pub fn small_frame(ui: &egui::Ui, rect: Rect, resp: &egui::Response, on: bool) {
    let a = accent(ui);
    let p = ui.painter();
    if on {
        p.rect_filled(rect, theme::radius::BUTTON, hand_fill(resp, a.dim, a.dim));
        p.rect_stroke(rect, theme::radius::BUTTON, Stroke::new(1.0, a.main), StrokeKind::Inside);
    } else {
        p.rect_filled(rect, theme::radius::BUTTON, hand_fill(resp, Color32::TRANSPARENT, theme::HOVER));
    }
}

/// A small icon button, `BTN` big.
pub fn small_icon(ui: &mut egui::Ui, icon: impl Paint, on: bool, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(BTN, Sense::click());
    small_frame(ui, rect, &resp, on);
    let col = if on || resp.hovered() { Color32::WHITE } else { theme::TEXT };
    icon.paint(ui.painter(), rect.shrink2(egui::vec2(5.0, 3.5)), col, accent(ui).main);
    resp.on_hover_text(tip)
}

/// One entry of a menu: its words, its shortcut at the right (empty for
/// none), greyed when not `enabled`. Clicking it closes the menu.
pub fn menu_entry(ui: &mut egui::Ui, enabled: bool, label: &str, shortcut: &str) -> egui::Response {
    let r = ui.add_enabled(enabled, crate::widgets::button(label).shortcut_text(shortcut).min_size(egui::vec2(MENU_W, 0.0)));
    if r.clicked() {
        ui.close();
    }
    r
}

/// How wide menu entries are at least, so the shortcuts line up.
pub const MENU_W: f32 = 200.0;

/// The small ▾ of a button that opens a list, centred on `c`.
pub fn drop_arrow(p: &egui::Painter, c: egui::Pos2, color: Color32) {
    p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-3.5, -1.75), c + egui::vec2(3.5, -1.75), c + egui::vec2(0.0, 2.25)], color, Stroke::NONE));
}

/// A field to type a search into, `width` wide (`f32::INFINITY` for all
/// the room), with the grey words `hint` while empty.
pub fn search_field(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32) -> egui::Response {
    ui.add(egui::TextEdit::singleline(text).hint_text(format!("🔍 {hint}")).desired_width(width))
}

/// Where the letters of a line of `font` drawn with its top at `top` have
/// their middle: put a badge or an icon beside them there.
pub fn letters_middle(p: &egui::Painter, font: &egui::FontId, top: f32) -> f32 {
    let h = p.layout_no_wrap("가".into(), font.clone(), Color32::WHITE).size().y;
    top + h / 2.0 + theme::text_lift(p.ctx(), font.size)
}

/// A small pill of words (사용 중, 무료) with its left edge at `left.x`
/// and its middle at `left.y` (`letters_middle` of the words beside it);
/// the room it took.
pub fn badge(p: &egui::Painter, left: egui::Pos2, text: &str, fill: Color32, color: Color32) -> Rect {
    let ppp = p.pixels_per_point();
    let top = ((left.y - 9.0) * ppp).round() / ppp;
    let r = Rect::from_min_size(egui::pos2(left.x, top), badge_size(p, text));
    p.rect_filled(r, 9.0, fill);
    text_centered(p, r, text, badge_font(), color);
    r
}

/// How big `badge` makes a pill of `text`.
pub fn badge_size(p: &egui::Painter, text: &str) -> egui::Vec2 {
    let w = p.layout_no_wrap(text.to_string(), badge_font(), Color32::WHITE).size().x;
    egui::vec2((w + 14.0).round(), 18.0)
}

fn badge_font() -> egui::FontId {
    egui::FontId::proportional(theme::size::SMALL - 1.0)
}

/// The toolbar under the menu: its groups in one row that slides sideways
/// when the window is too narrow for it, the same in every program.
pub fn toolbar_row(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(theme::space::S);
    egui::ScrollArea::horizontal().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(theme::space::S);
            add(ui);
        });
    });
}

/// Which end of a [`zoom_bar`] was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    In,
    Out,
}

/// The zoom bar every program shows: − a slider +, left to right, the same
/// size everywhere. The slider changes `value` itself (on a log scale over
/// `range`); a press of − or + is handed back so each program zooms its
/// own way (around the playhead, by its own step).
pub fn zoom_bar(ui: &mut egui::Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>, out_tip: &str, in_tip: &str) -> Option<Zoom> {
    const SLIDER_W: f32 = 100.0;
    let gap = theme::space::XS;
    let size = egui::vec2(BTN.x * 2.0 + SLIDER_W + gap * 2.0, BTN.y);
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.spacing_mut().slider_width = SLIDER_W;
        let mut asked = None;
        if small_icon(ui, crate::icons::Common::Minus, false, out_tip).clicked() {
            asked = Some(Zoom::Out);
        }
        ui.add(egui::Slider::new(value, range).logarithmic(true).show_value(false).trailing_fill(true));
        if small_icon(ui, crate::icons::Common::Plus, false, in_tip).clicked() {
            asked = Some(Zoom::In);
        }
        asked
    })
    .inner
}

/// How far a long job has got, `fraction` 0..=1, across the room there is:
/// a rounded track filled in the program's accent, with the percent (or
/// `words`, when given) in the middle.
pub fn progress(ui: &mut egui::Ui, fraction: f32, words: Option<&str>) -> egui::Response {
    let f = fraction.clamp(0.0, 1.0);
    let size = egui::vec2(ui.available_width(), 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    let r = theme::radius::BUTTON;
    p.rect_filled(rect, r, theme::SUNKEN);
    if f > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * f).max(r * 2.0));
        p.rect_filled(fill, r, accent(ui).dim);
    }
    p.rect_stroke(rect, r, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let text = words.map(str::to_string).unwrap_or_else(|| format!("{:.0}%", f * 100.0));
    text_centered(p, rect, &text, egui::FontId::proportional(theme::size::BUTTON), theme::TEXT);
    if f < 1.0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    resp
}

/// A small button with an icon before its words (붙이기, 떼어내기).
pub fn icon_text_button(ui: &mut egui::Ui, icon: impl Paint, label: &str, tip: &str) -> egui::Response {
    const ICON: f32 = 16.0;
    let font = egui::FontId::proportional(theme::size::BUTTON);
    let text_w = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), theme::TEXT).size().x;
    let pad = theme::space::M;
    let size = egui::vec2(pad + ICON + theme::space::S + text_w + pad, theme::height::CONTROL);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hot = resp.hovered();
    let p = ui.painter();
    p.rect(rect, theme::radius::BUTTON, hand_fill(&resp, theme::WIDGET, theme::HOVER_STRONG), Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let col = if hot { Color32::WHITE } else { theme::TEXT };
    let ir = Rect::from_center_size(egui::pos2(rect.left() + pad + ICON / 2.0, rect.center().y), egui::vec2(ICON, ICON));
    icon.paint(p, ir, col, accent(ui).main);
    text_left(p, rect, ir.right() + theme::space::S, label, font, col);
    resp.on_hover_text(tip)
}

/// A pill that is on or off (그리드, 직교): pressing it flips `on`.
pub fn toggle_chip(ui: &mut egui::Ui, on: &mut bool, label: &str, tip: &str) -> egui::Response {
    let font = egui::FontId::proportional(theme::size::SMALL);
    let text_w = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), theme::TEXT).size().x;
    let size = egui::vec2(text_w + 2.0 * theme::space::M + 2.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let a = accent(ui);
    let hot = resp.hovered();
    let (fill, edge, col) = if *on {
        (hand_fill(&resp, a.dim, a.dim), a.main, Color32::WHITE)
    } else {
        (hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER), if hot { theme::BORDER_STRONG } else { theme::BORDER }, if hot { theme::TEXT } else { theme::TEXT_DIM })
    };
    let p = ui.painter();
    p.rect(rect, rect.height() / 2.0, fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    text_centered(p, rect, label, font, col);
    resp.on_hover_text(tip)
}

/// A part of a panel that folds away under its title (▸ closed, ▾ open).
/// `id` names it; it starts `open`. With `flat`, a plain title over a body
/// that is always there.
pub fn fold(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, title: &str, open: bool, flat: bool, body: impl FnOnce(&mut egui::Ui)) {
    let font = egui::FontId::proportional(theme::size::BODY);
    if flat {
        ui.label(egui::RichText::new(title).font(font).strong().color(theme::TEXT));
        ui.add_space(theme::space::XS);
        body(ui);
        ui.add_space(theme::space::M);
        return;
    }
    let key = ui.scope_id().with(("fold", id));
    let mut is_open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(open);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), theme::height::ROW), Sense::click());
    if resp.clicked() {
        is_open = !is_open;
        ui.data_mut(|d| d.insert_temp(key, is_open));
    }
    let hot = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, theme::radius::BUTTON, hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
    let col = if hot { Color32::WHITE } else { theme::TEXT };
    let c = egui::pos2(rect.left() + 8.0, rect.center().y);
    let pts = if is_open { vec![c + egui::vec2(-4.0, -2.0), c + egui::vec2(4.0, -2.0), c + egui::vec2(0.0, 3.0)] } else { vec![c + egui::vec2(-2.0, -4.0), c + egui::vec2(3.0, 0.0), c + egui::vec2(-2.0, 4.0)] };
    p.add(egui::Shape::convex_polygon(pts, theme::TEXT_DIM, Stroke::NONE));
    text_left(p, rect, rect.left() + 20.0, title, egui::FontId::new(theme::size::BODY, egui::FontFamily::Proportional), col);
    if is_open {
        ui.add_space(theme::space::XS);
        body(ui);
        ui.add_space(theme::space::S);
    }
}

/// A bar floating over the work, its top middle at `top`, in `tone` (the
/// colour of what it is about: a warning amber while a block is open).
pub fn overlay_bar<R>(ctx: &egui::Context, id: impl std::hash::Hash + std::fmt::Debug, top: egui::Pos2, tone: Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Area::new(egui::Id::unique(("ttukttak-overlay-bar", id)))
        .order(egui::Order::Foreground)
        .fixed_pos(top)
        .pivot(egui::Align2::CENTER_TOP)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::PANEL_DARK.lerp_to_gamma(tone, 0.12).gamma_multiply(0.95))
                .stroke(Stroke::new(1.0, tone))
                .corner_radius(theme::radius::CARD as u8)
                .inner_margin(egui::Margin::symmetric(theme::space::PANEL as i8, theme::space::S as i8 + 1))
                .show(ui, |ui| ui.horizontal(|ui| add(ui)).inner)
                .inner
        })
        .inner
}

/// The frame of the menu bar at the very top.
pub fn menu_bar_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL_DARK).inner_margin(egui::Margin::symmetric(theme::space::M as i8, theme::space::XS as i8))
}

/// The frame of the toolbar under the menu (with [`toolbar_row`] inside).
pub fn toolbar_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::PANEL)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .inner_margin(egui::Margin { left: theme::space::S as i8, right: theme::space::S as i8, top: 0, bottom: theme::space::S as i8 })
}

/// The frame of a thin bar of its own: the find bar, the command line, the
/// row of buttons over the timeline.
pub fn strip_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(theme::space::L as i8 - 2, theme::space::S as i8))
}

/// The frame of a big panel along an edge (the timeline): its edge line,
/// no room inside (its own rows bring theirs).
pub fn edge_panel_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER))
}

/// The frame of a side panel (layers, properties, media): the same room
/// inside on every side, in every program.
pub fn side_panel_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::same(theme::space::PANEL as i8))
}

/// The frame of a bar floating over the canvas (view buttons): see-through
/// dark, so the work shows around it.
pub fn floating_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::PANEL_DARK.gamma_multiply(0.92))
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::radius::CARD as u8)
        .inner_margin(egui::Margin::same(3))
}

/// The frame of a small window that pops up by the work (한자 고르기): a
/// shadow under it.
pub fn popup_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::PANEL)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::radius::WINDOW as u8)
        .inner_margin(egui::Margin::same(8))
        .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(90) })
}

/// A note drawn by the pointer on the canvas (a length, a snap), its top
/// left at `at`.
pub fn tooltip_box(p: &egui::Painter, at: egui::Pos2, text: &str, color: Color32) {
    let galley = p.layout_no_wrap(text.to_string(), egui::FontId::proportional(theme::size::BUTTON - 0.5), color);
    let r = Rect::from_min_size(at, galley.size() + egui::vec2(10.0, 6.0));
    p.rect_filled(r, theme::radius::BUTTON, theme::PANEL_DARK.gamma_multiply(0.92));
    p.rect_stroke(r, theme::radius::BUTTON, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.galley(at + egui::vec2(5.0, 3.0), galley, color);
}

/// Room left of a list row's words.
pub const ROW_INSET: f32 = 10.0;

/// One clickable row of a list or menu-like popup, `width` × `height`
/// (`theme::height::ROW` for one line): lit under the pointer, in the
/// accent when `selected`. The caller draws what is in it; its place and
/// response.
pub fn list_row(ui: &mut egui::Ui, width: f32, height: f32, selected: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let a = accent(ui).dim;
    let fill = if selected { hand_fill(&resp, a, a) } else { hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER) };
    ui.painter().rect_filled(rect, theme::radius::CARD, fill);
    (rect, resp)
}

/// The words of a list row, from its left at `ROW_INSET` (or `left` when
/// something is drawn before them), centred as every label is.
pub fn row_text(p: &egui::Painter, rect: Rect, left: f32, text: &str, color: Color32) {
    text_left(p, rect, rect.left() + left, text, egui::FontId::proportional(theme::size::BODY), color);
}

/// A card to click (a choice with a picture and words): `size`, lit under
/// the pointer, in the accent when `selected`. The caller draws what is on
/// it; its place and response.
pub fn card(ui: &mut egui::Ui, size: egui::Vec2, selected: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let a = accent(ui);
    let (fill, line) = if selected {
        (hand_fill(&resp, a.dim, a.dim), a.main)
    } else {
        (hand_fill(&resp, theme::SURFACE, theme::HOVER), if resp.hovered() { theme::BORDER_STRONG } else { theme::BORDER })
    };
    ui.painter().rect(rect, theme::radius::CARD, fill, Stroke::new(1.0, line), StrokeKind::Inside);
    (rect, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
}

/// A card's ground for a card whose pointer is handled elsewhere (a row
/// that is also dragged): lit when `hovered`, deeper while `held`.
pub fn card_ground_held(p: &egui::Painter, rect: Rect, hovered: bool, held: bool) {
    let fill = if held { theme::pressed(theme::HOVER) } else if hovered { theme::HOVER } else { theme::SURFACE };
    let line = if hovered || held { theme::BORDER_STRONG } else { theme::BORDER };
    p.rect(rect, theme::radius::CARD, fill, Stroke::new(1.0, line), StrokeKind::Inside);
}

/// A card's ground where nothing is clicked (a tile of facts), or for a
/// card that handles the pointer itself: lit when `hovered`.
pub fn card_ground(p: &egui::Painter, rect: Rect, hovered: bool) {
    let (fill, line) = if hovered { (theme::HOVER, theme::BORDER_STRONG) } else { (theme::SURFACE, theme::BORDER) };
    p.rect(rect, theme::radius::CARD, fill, Stroke::new(1.0, line), StrokeKind::Inside);
}

/// How wide the names in `setting_row` are, so every row's controls line up.
pub const ROW_LABEL_W: f32 = 76.0;

/// One setting: its name in a column of its own, then its controls.
pub fn setting_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(theme::height::CONTROL);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ROW_LABEL_W, theme::height::CONTROL), Sense::hover());
        row_text(ui.painter(), r, 0.0, label, theme::TEXT_DIM);
        add(ui);
    });
    ui.add_space(2.0);
}

/// How long a panel tab's line takes to slide to a newly chosen tab.
const TAB_SLIDE: f32 = 0.18;

/// A panel's pages (미디어 · 글자 · 전환): one row across the panel, the open
/// one in bright words over an accent line, which slides when another is
/// chosen. The words never move.
pub fn panel_tabs<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: &mut T, items: &[(T, &str)]) {
    let a = accent(ui);
    let h = 26.0;
    let (row, back) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
    // At the top of a panel the panel's own margin is room above the words
    // too: centre them between the panel's edge and the line.
    let edge = ui.clip_rect().top();
    let words_top = if row.top() - edge <= 12.0 { edge } else { row.top() };
    let w = row.width() / items.len().max(1) as f32;
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, theme::BORDER));
    let mut picked = None;
    for (i, (v, label)) in items.iter().enumerate() {
        let r = Rect::from_min_size(egui::pos2(row.left() + i as f32 * w, row.top()), egui::vec2(w, h));
        let resp = ui.interact(r, back.id.with(("tab", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = *cur == *v;
        // The words' room; the hover box sits around them, its middle theirs.
        let words = Rect::from_x_y_ranges(r.x_range(), words_top..=r.bottom() - 1.0);
        if resp.hovered() && !on {
            let half = r.bottom() - 3.0 - words.center().y;
            p.rect_filled(Rect::from_x_y_ranges(r.x_range().shrink(2.0), words.center().y - half..=words.center().y + half), theme::radius::BUTTON, hand_fill(&resp, theme::HOVER, theme::HOVER));
        }
        let col = if on { Color32::WHITE } else if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM };
        text_centered(&p, words, label, egui::FontId::proportional(theme::size::BODY), col);
        if resp.clicked() {
            picked = Some(*v);
        }
    }
    if let Some(v) = picked {
        *cur = v;
    }
    // The line under the chosen tab slides to a newly chosen one.
    if let Some(i) = items.iter().position(|(v, _)| *v == *cur) {
        let (l, rr) = (row.left() + i as f32 * w + 6.0, row.left() + (i + 1) as f32 * w - 6.0);
        let l = ctx.animate_value_with_time(back.id.with("line-l"), l, TAB_SLIDE);
        let rr = ctx.animate_value_with_time(back.id.with("line-r"), rr, TAB_SLIDE);
        p.rect_filled(Rect::from_min_max(egui::pos2(l, row.bottom() - 2.0), egui::pos2(rr, row.bottom())), 0.0, a.main);
    }
    ui.add_space(theme::space::S + theme::space::XS);
}

/// A part of a row that comes and goes as there is room for it. When
/// `show` turns on it grows from nothing and fades in; when it turns off it
/// shrinks and fades out, instead of jumping. Its full width, as drawn, is
/// the answer (none while it is gone), to tell next time whether it fits.
pub fn reveal(ui: &mut egui::Ui, id: egui::Id, show: bool, add: impl FnOnce(&mut egui::Ui)) -> Option<f32> {
    let t = ui.ctx().animate_bool_with_time_and_easing(id, show, TAB_SLIDE, egui::emath::easing::cubic_out);
    if t <= 0.0 {
        return None;
    }
    let known: Option<f32> = ui.data(|d| d.get_temp(id));
    let room = ui.available_rect_before_wrap();
    // Only the part grown so far shows, from the side the row starts at.
    let grown = known.unwrap_or(0.0) * t;
    let shown = if ui.layout().main_dir() == egui::Direction::RightToLeft {
        Rect::from_x_y_ranges(room.right() - grown..=room.right(), room.y_range())
    } else {
        Rect::from_x_y_ranges(room.left()..=room.left() + grown, room.y_range())
    };
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(room).layout(*ui.layout()));
    child.set_clip_rect(child.clip_rect().intersect(shown));
    child.multiply_opacity(t);
    add(&mut child);
    let full = child.min_rect().width();
    ui.data_mut(|d| d.insert_temp(id, full));
    if known.is_none() {
        // Measured unseen this frame; it grows from the next.
        ui.ctx().request_repaint();
    }
    ui.allocate_space(egui::vec2(grown, child.min_rect().height()));
    Some(full)
}

/// One choice out of a few, as joined buttons across the room left. Each
/// item: its value, its words, its tip (empty for none). `cur`: the chosen
/// one (none for a value that is none of them). `disabled`: why it cannot be
/// used now. The value clicked, if one was.
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: Option<T>, items: &[(T, &str, &str)], disabled: Option<&str>) -> Option<T> {
    let n = items.len().max(1) as f32;
    let w = ui.available_width();
    joined(ui, cur, items, disabled, &vec![w / n; items.len()])
}

/// The joined buttons, `widths` each: a dark track, the chosen one in the
/// accent, hairlines between plain neighbours.
fn joined<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: Option<T>, items: &[(T, &str, &str)], disabled: Option<&str>, widths: &[f32]) -> Option<T> {
    let a = accent(ui);
    let total: f32 = widths.iter().sum();
    let (row, back) = ui.allocate_exact_size(egui::vec2(total, theme::height::CONTROL), Sense::hover());
    let id = back.id;
    if let Some(why) = disabled {
        back.on_hover_text(why);
    }
    let p = ui.painter();
    let ppp = p.pixels_per_point();
    let px = |v: f32| (v * ppp).round() / ppp;
    // Every edge on a whole pixel, so the chosen box sits square in its slot.
    let mut edges = vec![px(row.left())];
    let mut x = row.left();
    for w in widths {
        x += w;
        edges.push(px(x));
    }
    p.rect_filled(row, theme::radius::CARD, theme::SURFACE);
    p.rect_stroke(row, theme::radius::CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    let mut picked = None;
    for (i, (v, label, tip)) in items.iter().enumerate() {
        let r = Rect::from_x_y_ranges(edges[i]..=edges[i + 1], row.y_range());
        let on = cur == Some(*v);
        let sense = if disabled.is_some() { Sense::hover() } else { Sense::click() };
        let mut resp = ui.interact(r, id.with(("segment", i)), sense);
        let inner = r.shrink(2.0);
        if on {
            p.rect_filled(inner, theme::radius::BUTTON, if disabled.is_some() { theme::HOVER } else { hand_fill(&resp, a.dim, a.dim) });
            if disabled.is_none() {
                p.rect_stroke(inner, theme::radius::BUTTON, Stroke::new(1.0, a.main), StrokeKind::Inside);
            }
        } else if resp.hovered() && disabled.is_none() {
            p.rect_filled(inner, theme::radius::BUTTON, hand_fill(&resp, theme::HOVER, theme::HOVER));
        } else if i > 0 && cur != Some(items[i - 1].0) {
            p.vline(r.left(), r.shrink2(egui::vec2(0.0, 7.0)).y_range(), Stroke::new(1.0, theme::BORDER));
        }
        let col = if disabled.is_some() { theme::TEXT_OFF } else if on { Color32::WHITE } else if resp.hovered() { theme::TEXT } else { theme::TEXT_DIM };
        text_centered(p, r, label, egui::FontId::proportional(theme::size::BUTTON), col);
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

/// The cursor while the view itself is being dragged (panned or turned), so
/// it is plain that the drawing is held and moves with the mouse: the
/// grabbing hand (on Windows, which has no such cursor, the four arrows).
/// Call it on each frame of the drag.
pub fn holding_view(ctx: &egui::Context) {
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
}

#[cfg(test)]
mod tests {
    use egui::Color32;

    #[test]
    fn buttons_draw_in_the_programs_accent() {
        let ctx = egui::Context::default();
        let want = crate::theme::Accent { main: Color32::from_rgb(1, 2, 3), dim: Color32::from_rgb(4, 5, 6) };
        crate::theme::apply(&ctx, want, None);
        let mut got = None;
        let mut o = ctx.run_ui(egui::RawInput::default(), |ui| got = Some(super::accent(ui)));
        o.textures_delta.clear();
        let got = got.unwrap();
        assert_eq!((got.main, got.dim), (want.main, want.dim));
    }
}
