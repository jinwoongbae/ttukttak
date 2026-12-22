//! 글자 색 and 형광펜: the button with its colour, and the palette under it.

use eframe::egui::{self, Color32, Rect, Stroke};

use crate::entities::document::model::Color;
use crate::shared::ui::controls::*;
use crate::shared::ui::{icons, theme};
pub use ttukttak_ui::color::{custom_color, swatch};
use ttukttak_ui::color::{more_row, theme_palette};

/// Highlighter colours (Word's set, which docx can store as real highlights).
pub const MARKERS: [(u8, u8, u8); 15] = [
    (255, 255, 0), (0, 255, 0), (0, 255, 255), (255, 0, 255), (0, 0, 255),
    (255, 0, 0), (0, 0, 128), (0, 128, 128), (0, 128, 0), (128, 0, 128),
    (128, 0, 0), (128, 128, 0), (128, 128, 128), (192, 192, 192), (255, 192, 203),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Ink {
    Text,
    Marker,
    /// 칸 배경: the fill of table cells.
    Fill,
}

/// A split button as in Word: the letter puts on the pen's colour, the arrow
/// opens the palette (whose pick becomes the pen). Returns the colour to put
/// on, `Some(None)` meaning none.
pub fn color_button(ui: &mut egui::Ui, kind: Ink, pen: &mut Option<Color>, recent: &mut Vec<Color>, mine: &mut Vec<Color>, current: Option<Color>, tip: &str) -> Option<Option<Color>> {
    let id = egui::Id::unique(match kind {
        Ink::Text => "ink-text",
        Ink::Marker => "ink-marker",
        Ink::Fill => "ink-fill",
    });
    let open = egui::Popup::is_id_open(ui.ctx(), id.with("pop"));
    let split = ttukttak_ui::controls::split_button(ui, id, egui::vec2(COLOR_W, BTN.y), 27.0, open);
    let (main_resp, arrow_resp) = (split.main_resp, split.arrow_resp);
    let pen_col = pen.map(|c| Color32::from_rgb(c.0, c.1, c.2));
    // Greyed with the rest when it cannot be used now.
    paint_face(ui, kind, split.main, pen_col.map(|c| if ui.is_enabled() { c } else { c.gamma_multiply(0.3) }));
    let what = match kind {
        Ink::Text => "글자 색",
        Ink::Marker => "형광펜",
        Ink::Fill => "칸 배경색",
    };
    let main_resp = main_resp.on_hover_text(format!("{tip}: 이 색 칠하기"));
    let arrow_resp = arrow_resp.on_hover_text(format!("{what} 고르기"));
    let mut picked = None;
    if main_resp.clicked() {
        picked = Some(*pen);
    }
    let mut chosen: Option<Option<Color>> = None;
    let cur = current.map(|c| (c.0, c.1, c.2));
    ttukttak_ui::widgets::drop_down(&arrow_resp).id(id.with("pop")).show(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        let sz = 18.0;
        ui.set_width(10.0 * sz + 9.0 * 4.0);
        ui.set_max_width(10.0 * sz + 9.0 * 4.0);
        let mut got = match kind {
            Ink::Text => text_palette(ui, sz, cur),
            Ink::Marker => marker_palette(ui, sz, cur),
            Ink::Fill => fill_palette(ui, sz, cur),
        };
        got = my_colors(ui, mine, current.or(*pen), cur, sz).or(got);
        got = recent_colors(ui, recent, cur, sz).or(got);
        ui.add_space(4.0);
        ui.separator();
        got = more_colors(ui, id, current, pen_col, mine).or(got);
        chosen = got;
        if chosen.is_some() {
            ui.data_mut(|d| d.insert_temp(id.with("more"), false));
            ui.close();
        }
    });
    if let Some(c) = chosen {
        *pen = c;
        if let Some(col) = c
            && !matches!(kind, Ink::Marker)
        {
            recent.retain(|r| *r != col);
            recent.insert(0, col);
            recent.truncate(10);
        }
        picked = Some(c);
    }
    picked
}


/// The button's face: the letter with the pen's colour, the arrow, lit when
/// pointed at or open.
#[allow(clippy::too_many_arguments)]
fn paint_face(ui: &egui::Ui, kind: Ink, main: Rect, pen_col: Option<Color32>) {
    let p = ui.painter();
    // Both buttons share one 18-wide footprint: the letter at the same size
    // and height, the colour under it (a bar) or around it (the marker).
    let mid = main.center() + egui::vec2(1.0, 0.0);
    let font = egui::FontId::proportional(13.0);
    // Letters centred as every label is (the Korean font sits low).
    let letter_y = mid.y - ttukttak_ui::theme::text_lift(ui.ctx(), font.size);
    match kind {
        Ink::Text => {
            p.text(egui::pos2(mid.x, letter_y), egui::Align2::CENTER_CENTER, "가", font, theme::TEXT);
            let bar = Rect::from_min_max(egui::pos2(mid.x - 9.0, mid.y + 7.0), egui::pos2(mid.x + 9.0, mid.y + 10.0));
            p.rect_filled(bar, 1.0, pen_col.unwrap_or(Color32::BLACK));
        }
        Ink::Marker => {
            let back = Rect::from_min_max(egui::pos2(mid.x - 9.0, mid.y - 10.0), egui::pos2(mid.x + 9.0, mid.y + 10.0));
            match pen_col {
                Some(c) => {
                    p.rect_filled(back, 3.0, c);
                }
                None => {
                    p.rect_stroke(back, 3.0, Stroke::new(1.0, theme::TEXT_DIM), egui::StrokeKind::Inside);
                }
            }
            p.text(egui::pos2(mid.x, letter_y), egui::Align2::CENTER_CENTER, "가", font, if pen_col.is_some() { Color32::BLACK } else { theme::TEXT });
        }
        Ink::Fill => {
            // A cell of a table, filled with the pen's colour.
            let cell = Rect::from_min_max(egui::pos2(mid.x - 9.0, mid.y - 9.0), egui::pos2(mid.x + 9.0, mid.y + 9.0));
            let k = Stroke::new(1.0, theme::TEXT_DIM);
            if let Some(c) = pen_col {
                p.rect_filled(Rect::from_min_max(cell.center(), cell.max), 0.0, c);
            }
            p.rect_stroke(cell, 1.5, k, egui::StrokeKind::Inside);
            p.line_segment([egui::pos2(cell.left(), cell.center().y), egui::pos2(cell.right(), cell.center().y)], k);
            p.line_segment([egui::pos2(cell.center().x, cell.top()), egui::pos2(cell.center().x, cell.bottom())], k);
        }
    }
}

/// 칸 배경: none, then the theme colours with their tints.
fn fill_palette(ui: &mut egui::Ui, sz: f32, cur: Option<(u8, u8, u8)>) -> Option<Option<Color>> {
    let mut chosen = None;
    let (r, resp) = ttukttak_ui::controls::list_row(ui, ui.available_width(), ttukttak_ui::theme::height::ROW, false);
    let sw = Rect::from_center_size(egui::pos2(r.left() + 14.0, r.center().y), egui::vec2(16.0, 16.0));
    ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, theme::TEXT_DIM), egui::StrokeKind::Inside);
    ui.painter().line_segment([sw.left_bottom(), sw.right_top()], Stroke::new(1.2, theme::DANGER));
    ttukttak_ui::controls::row_text(ui.painter(), r, sw.right() + 10.0 - r.left(), "색 없음", theme::TEXT);
    if resp.clicked() {
        chosen = Some(None);
    }
    if let Some(c) = theme_palette(ui, sz, cur) {
        chosen = Some(Some(Color(c.0, c.1, c.2)));
    }
    chosen
}

/// 글자 색: 자동 (black), the theme colours with their tints, the standard ones.
fn text_palette(ui: &mut egui::Ui, sz: f32, cur: Option<(u8, u8, u8)>) -> Option<Option<Color>> {
    let mut chosen = None;
    // "자동" = black, as Hangul and Word start with.
    let (r, resp) = ttukttak_ui::controls::list_row(ui, ui.available_width(), ttukttak_ui::theme::height::ROW, false);
    let sw = Rect::from_center_size(egui::pos2(r.left() + 14.0, r.center().y), egui::vec2(16.0, 16.0));
    ui.painter().rect_filled(sw, 3.0, Color32::BLACK);
    ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
    ttukttak_ui::controls::row_text(ui.painter(), r, sw.right() + 10.0 - r.left(), "자동 (검정)", theme::TEXT);
    if resp.clicked() {
        chosen = Some(Some(Color(0, 0, 0)));
    }
    if let Some(c) = theme_palette(ui, sz, cur) {
        chosen = Some(Some(Color(c.0, c.1, c.2)));
    }
    chosen
}

/// 형광펜: none, and the marker colours.
fn marker_palette(ui: &mut egui::Ui, sz: f32, cur: Option<(u8, u8, u8)>) -> Option<Option<Color>> {
    let mut chosen = None;
    let (r, resp) = ttukttak_ui::controls::list_row(ui, ui.available_width(), ttukttak_ui::theme::height::ROW, false);
    let sw = Rect::from_center_size(egui::pos2(r.left() + 14.0, r.center().y), egui::vec2(16.0, 16.0));
    ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, theme::TEXT_DIM), egui::StrokeKind::Inside);
    ui.painter().line_segment([sw.left_bottom(), sw.right_top()], Stroke::new(1.2, theme::DANGER));
    ttukttak_ui::controls::row_text(ui.painter(), r, sw.right() + 10.0 - r.left(), "형광펜 없음", theme::TEXT);
    if resp.clicked() {
        chosen = Some(None);
    }
    ttukttak_ui::text::caption(ui, "형광펜 색");
    for row in MARKERS.chunks(5) {
        ui.horizontal(|ui| {
            for &c in row {
                if swatch(ui, c, 2.0 * sz + 4.0, cur == Some(c), "") {
                    chosen = Some(Some(Color(c.0, c.1, c.2)));
                }
            }
        });
    }
    chosen
}

/// 내 색: kept colours; the + tile keeps `keep` (the colour in use),
/// right-click removes.
fn my_colors(ui: &mut egui::Ui, mine: &mut Vec<Color>, keep: Option<Color>, cur: Option<(u8, u8, u8)>, sz: f32) -> Option<Option<Color>> {
    let mut chosen = None;
    ttukttak_ui::text::caption(ui, "내 색");
    let mut remove = None;
    let mut add = false;
    let tiles: Vec<Option<Color>> = mine.iter().map(|c| Some(*c)).chain(std::iter::once(None)).collect();
    for row in tiles.chunks(10) {
        ui.horizontal(|ui| {
            for t in row {
                match t {
                    Some(c) => {
                        let k = (c.0, c.1, c.2);
                        let resp = ttukttak_ui::color::swatch_tile(ui, k, egui::vec2(sz, sz), cur == Some(k));
                        let resp = resp.on_hover_text(format!("#{:02X}{:02X}{:02X}\n오른쪽 클릭: 내 색에서 빼기", c.0, c.1, c.2));
                        if resp.clicked() {
                            chosen = Some(Some(*c));
                        }
                        if resp.secondary_clicked() {
                            remove = Some(*c);
                        }
                    }
                    None => {
                        let (r, resp) = ttukttak_ui::controls::list_row(ui, sz, sz, false);
                        let p = ui.painter();
                        let hot = resp.hovered();
                        p.rect_stroke(r, 3.0, Stroke::new(1.0, if hot { theme::ACCENT } else { theme::TEXT_DIM }), egui::StrokeKind::Inside);
                        icons::plus(p, r.center(), 4.5, 1.5, if hot { theme::ACCENT } else { theme::TEXT_DIM });
                        let tip = match keep {
                            Some(c) => format!("지금 색(#{:02X}{:02X}{:02X})을 내 색에 넣기", c.0, c.1, c.2),
                            None => "넣을 색이 없습니다".into(),
                        };
                        if resp.on_hover_text(tip).clicked() {
                            add = true;
                        }
                    }
                }
            }
        });
    }
    if mine.is_empty() {
        ui.label(egui::RichText::new("+ 를 누르면 지금 색을 넣어 둡니다").size(11.0).color(theme::TEXT_DIM));
    }
    if let Some(c) = remove {
        mine.retain(|m| *m != c);
    }
    if add && let Some(c) = keep {
        keep_color(mine, c);
    }
    chosen
}

/// 최근에 쓴 색, when there are any.
fn recent_colors(ui: &mut egui::Ui, recent: &[Color], cur: Option<(u8, u8, u8)>, sz: f32) -> Option<Option<Color>> {
    let mut chosen = None;
    if !recent.is_empty() {
        ttukttak_ui::text::caption(ui, "최근에 쓴 색");
        ui.horizontal(|ui| {
            for &c in recent {
                let c = (c.0, c.1, c.2);
                if swatch(ui, c, sz, cur == Some(c), "") {
                    chosen = Some(Some(Color(c.0, c.1, c.2)));
                }
            }
        });
    }
    chosen
}

/// 다른 색…: a chooser that opens inside the palette.
fn more_colors(ui: &mut egui::Ui, id: egui::Id, current: Option<Color>, pen_col: Option<Color32>, mine: &mut Vec<Color>) -> Option<Option<Color>> {
    let mut chosen = None;
    let more_id = id.with("more");
    let mut more = ui.data(|d| d.get_temp::<bool>(more_id).unwrap_or(false));
    if more_row(ui, more) {
        more = !more;
        ui.data_mut(|d| d.insert_temp(more_id, more));
    }
    if more {
        let start = current.map(|c| Color32::from_rgb(c.0, c.1, c.2)).or(pen_col).unwrap_or(Color32::BLACK);
        match custom_color(ui, id.with("custom"), start, true) {
            Some((c, false)) => chosen = Some(Some(Color(c.r(), c.g(), c.b()))),
            Some((c, true)) => keep_color(mine, Color(c.r(), c.g(), c.b())),
            None => {}
        }
    }
    chosen
}


/// Puts a colour in "내 색" (once; at most 20, the oldest dropped).
pub fn keep_color(mine: &mut Vec<Color>, c: Color) {
    if !mine.contains(&c) {
        mine.push(c);
        if mine.len() > 20 {
            mine.remove(0);
        }
    }
}

/// The colours the 글자 색 / 형광펜 buttons put on, colours used lately and
/// the user's own ("내 색"); the last two are kept between runs.
pub struct Pens {
    pub text: Option<Color>,
    pub marker: Option<Color>,
    pub fill: Option<Color>,
    pub recent: Vec<Color>,
    pub mine: Vec<Color>,
}

impl Pens {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Pens {
        let get = |k: &str| storage.and_then(|st| st.get_string(k)).map(|v| super::lib::parse_colors(&v)).unwrap_or_default();
        Pens { text: Some(Color(255, 0, 0)), marker: Some(Color(255, 255, 0)), fill: Some(Color(242, 242, 242)), recent: get("recent_colors"), mine: get("my_colors") }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string("my_colors", super::lib::hex_list(&self.mine));
        storage.set_string("recent_colors", super::lib::hex_list(&self.recent));
    }

    /// The 글자 색 or 형광펜 button with its palette; `current` is the colour
    /// here. Some(colour) when one was put on (None: taken off).
    pub fn button(&mut self, ui: &mut egui::Ui, kind: Ink, current: Option<Color>, tip: &str) -> Option<Option<Color>> {
        let pen = match kind {
            Ink::Text => &mut self.text,
            Ink::Marker => &mut self.marker,
            Ink::Fill => &mut self.fill,
        };
        color_button(ui, kind, pen, &mut self.recent, &mut self.mine, current, tip)
    }
}
