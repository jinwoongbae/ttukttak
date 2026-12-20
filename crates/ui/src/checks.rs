//! Checks that the shared parts put their words where the eye expects:
//! each part is drawn headless with the real Korean UI font, and the ink of
//! its words is measured against the box it sits in. A part that drifts by
//! more than a pixel fails here instead of on screen.

use egui::{Color32, Rect, Shape};

use crate::controls::ink_span;
use crate::theme::{self, Accent};

const ACCENT: Accent = Accent { main: Color32::from_rgb(234, 88, 74), dim: Color32::from_rgb(112, 46, 42) };

/// What `add` drew, flattened, after a first frame that installs the fonts.
fn draw(add: impl FnMut(&mut egui::Ui)) -> Vec<Shape> {
    draw_pointing(None, add)
}

/// Like `draw`, with the pointer resting at `at`.
fn draw_pointing(at: Option<egui::Pos2>, mut add: impl FnMut(&mut egui::Ui)) -> Vec<Shape> {
    let ctx = egui::Context::default();
    theme::apply(&ctx, ACCENT, theme::system_korean_font());
    let input = || egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
        events: at.map(|p| vec![egui::Event::PointerMoved(p)]).unwrap_or_default(),
        ..Default::default()
    };
    ctx.run_ui(input(), |ui| add(ui)).textures_delta.clear();
    let mut out = ctx.run_ui(input(), |ui| add(ui));
    out.textures_delta.clear();
    let mut shapes = Vec::new();
    for c in out.shapes {
        flatten(c.shape, &mut shapes);
    }
    shapes
}

fn flatten(s: Shape, out: &mut Vec<Shape>) {
    match s {
        Shape::Vec(v) => v.into_iter().for_each(|s| flatten(s, out)),
        s => out.push(s),
    }
}

/// The words drawn and where their ink starts and ends, top to bottom.
fn texts(shapes: &[Shape]) -> Vec<(String, f32, f32)> {
    shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Text(t) => {
                let (top, bottom) = ink_span(&t.galley);
                Some((t.galley.text().to_string(), t.pos.y + top, t.pos.y + bottom))
            }
            _ => None,
        })
        .collect()
}

fn ink(shapes: &[Shape], text: &str) -> (f32, f32) {
    let t = texts(shapes).into_iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("'{text}' was not drawn"));
    (t.1, t.2)
}

fn rects(shapes: &[Shape], pick: impl Fn(&egui::epaint::RectShape) -> bool) -> Vec<Rect> {
    shapes.iter().filter_map(|s| if let Shape::Rect(r) = s { pick(r).then_some(r.rect) } else { None }).collect()
}

/// `ink` sits in the middle of `top..bottom` within `slack` points.
fn centred(what: &str, ink: (f32, f32), top: f32, bottom: f32, slack: f32) {
    let off = (ink.0 + ink.1) / 2.0 - (top + bottom) / 2.0;
    assert!(off.abs() <= slack, "{what}: ink {:.1}..{:.1} in {top:.1}..{bottom:.1} is {off:+.2} off the middle", ink.0, ink.1);
}

#[test]
fn labels_sit_in_the_middle_of_their_box_at_every_size() {
    let words = ["사용 중", "1080p", "30", "Gemini", "세로", "한글 기본", "×0.5"];
    for size in [10.5, 11.5, 12.5, 13.5, 16.0, 22.0] {
        for h in [18.0, 22.0, 26.0, 28.0] {
            let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, h));
            let shapes = draw(|ui| {
                for w in words {
                    crate::controls::text_centered(ui.painter(), rect, w, egui::FontId::proportional(size), Color32::WHITE);
                }
            });
            for w in words {
                centred(&format!("'{w}' at {size}pt in {h}"), ink(&shapes, w), rect.top(), rect.bottom(), 0.6);
            }
        }
    }
}

#[test]
fn joined_buttons_centre_their_words_in_the_chosen_box_and_the_track() {
    let shapes = draw(|ui| {
        ui.set_width(300.0);
        crate::controls::segmented(ui, Some(1), &[(0, "720p", ""), (1, "1080p", ""), (2, "4K", "")], None);
        crate::controls::segmented(ui, Some(false), &[(false, "세로", ""), (true, "가로", "")], None);
    });
    let chosen = rects(&shapes, |r| r.stroke.color == ACCENT.main);
    assert_eq!(chosen.len(), 2, "one chosen box per row");
    centred("1080p in its box", ink(&shapes, "1080p"), chosen[0].top(), chosen[0].bottom(), 0.6);
    centred("세로 in its box", ink(&shapes, "세로"), chosen[1].top(), chosen[1].bottom(), 0.6);
    let tracks = rects(&shapes, |r| r.fill == theme::SURFACE);
    centred("720p in the track", ink(&shapes, "720p"), tracks[0].top(), tracks[0].bottom(), 0.6);
    centred("가로 in the track", ink(&shapes, "가로"), tracks[1].top(), tracks[1].bottom(), 0.6);
}

#[test]
fn a_badge_centres_its_words_and_sits_level_with_the_words_beside_it() {
    let font = egui::FontId::proportional(12.0);
    let shapes = draw(|ui| {
        let p = ui.painter();
        p.text(egui::pos2(10.0, 20.0), egui::Align2::LEFT_TOP, "맑은 고딕", font.clone(), Color32::WHITE);
        let mid = crate::controls::letters_middle(p, &font, 20.0);
        crate::controls::badge(p, egui::pos2(80.0, mid), "사용 중", ACCENT.dim, Color32::WHITE);
    });
    let pill = rects(&shapes, |r| r.fill == ACCENT.dim)[0];
    centred("badge words in the pill", ink(&shapes, "사용 중"), pill.top(), pill.bottom(), 0.6);
    centred("pill beside its neighbour", ink(&shapes, "맑은 고딕"), pill.top(), pill.bottom(), 1.0);
}

#[test]
fn panel_tabs_at_a_panels_top_centre_their_words_between_the_edge_and_the_line() {
    let mut page = 0;
    let shapes = draw(|ui| {
        egui::Frame::new().inner_margin(7).show(ui, |ui| crate::controls::panel_tabs(ui, &mut page, &[(0, "미디어"), (1, "글자"), (2, "전환")]));
    });
    let line = rects(&shapes, |r| r.fill == ACCENT.main)[0];
    centred("미디어 between edge and line", ink(&shapes, "미디어"), 0.0, line.top(), 1.0);
    // Pointed at, a tab's hover box sits round its words, at the top of a
    // panel and lower down.
    for top in [7.0, 60.0] {
        let f = |ui: &mut egui::Ui| {
            let mut page = 0;
            ui.add_space(top - 7.0);
            egui::Frame::new().inner_margin(7).show(ui, |ui| crate::controls::panel_tabs(ui, &mut page, &[(0, "미디어"), (1, "글자"), (2, "전환")]));
        };
        let plain = draw(f);
        let x = ink_x(&plain, "글자");
        let shapes = draw_pointing(Some(egui::pos2(x, top + 13.0)), f);
        let hover = rects(&shapes, |r| r.fill == theme::HOVER);
        assert_eq!(hover.len(), 1, "one hover box at {top}");
        centred(&format!("글자 in its hover box at {top}"), ink(&shapes, "글자"), hover[0].top(), hover[0].bottom(), 0.6);
    }
}

/// Where a word's ink is across: the middle of it.
fn ink_x(shapes: &[Shape], word: &str) -> f32 {
    shapes
        .iter()
        .find_map(|s| match s {
            Shape::Text(t) if t.galley.job.text == word => Some(t.pos.x + t.galley.size().x / 2.0),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no '{word}'"))
}

#[test]
fn list_rows_and_setting_rows_centre_their_words() {
    let mut gap = 0.0;
    let shapes = draw(|ui| {
        gap = ui.spacing().item_spacing.y;
        let (r, _) = crate::controls::list_row(ui, 200.0, theme::height::ROW, true);
        crate::controls::row_text(ui.painter(), r, crate::controls::ROW_INSET, "2026년 12월 21일", Color32::WHITE);
        crate::controls::setting_row(ui, "초당 프레임", |ui| {
            ui.label("x");
        });
    });
    let row = rects(&shapes, |r| r.fill == ACCENT.dim)[0];
    centred("list row words", ink(&shapes, "2026년 12월 21일"), row.top(), row.bottom(), 0.6);
    let (t, b) = ink(&shapes, "초당 프레임");
    let top = row.bottom() + gap;
    centred("setting row name", (t, b), top, top + theme::height::CONTROL, 0.6);
}

#[test]
fn file_tabs_centre_their_names() {
    use crate::tabs::{Badge, Tab};
    let shapes = draw(|ui| {
        let tabs = [
            Tab { name: "새 문서".into(), dirty: false, tip: String::new(), badge: Badge::Blank },
            Tab { name: "도면 1층".into(), dirty: false, tip: String::new(), badge: Badge::Letters("DWG", Color32::from_rgb(200, 70, 60)) },
        ];
        crate::tabs::show(ui, &tabs, 0, "새 탭");
    });
    let tab = rects(&shapes, |r| r.fill == theme::RAISED)[0];
    centred("open tab's name", ink(&shapes, "새 문서"), tab.top(), tab.bottom(), 0.6);
    let badge = rects(&shapes, |r| r.fill == Color32::from_rgb(200, 70, 60).gamma_multiply(0.7))[0];
    centred("badge letters", ink(&shapes, "DWG"), badge.top(), badge.bottom(), 0.6);
}

#[test]
fn dialog_buttons_centre_their_words() {
    let shapes = draw(|ui| {
        ui.add(crate::dialog::button("저장 안 함"));
        ui.add(crate::dialog::primary("저장"));
        ui.add_enabled(false, crate::dialog::button("1080p"));
    });
    for (t, top, bottom) in texts(&shapes) {
        let b = rects(&shapes, |r| r.rect.top() <= top && r.rect.bottom() >= bottom)[0];
        centred(&format!("dialog button '{t}'"), (top, bottom), b.top(), b.bottom(), 0.6);
    }
}

/// The shared buttons, choices, check boxes, drop-down fields and menu titles
/// centre their words' ink like every other label.
#[test]
fn shared_widgets_centre_their_words() {
    use crate::widgets::{Combo, button, check, choice, menu};
    let mut on = true;
    let shapes = draw(|ui| {
        ui.add(button("1080p"));
        ui.add(button("되돌리기"));
        ui.add(button(egui::RichText::new("크게 30").size(16.0).strong()));
        ui.add(button("작게 4K").small());
        ui.add(button("채운 버튼").fill(ACCENT.dim));
        check(ui, &mut on, "격자 맞춤");
        Combo::from_id_salt("c").selected_text("A4 (210×297)").show_ui(ui, |_| {});
        choice(ui, true, "고른 24");
        menu(ui, "파일", |_| {});
        ui.add(button("열기").shortcut_text("Ctrl+O").fill(theme::WIDGET));
        let mut v = 1080.0;
        ui.add(crate::widgets::number(&mut v).unit(" px"));
        crate::controls::progress(ui, 0.4, None);
        let mut on = true;
        crate::controls::toggle_chip(ui, &mut on, "객체 스냅", "");
        crate::controls::icon_text_button(ui, crate::icons::Common::PopOut, "떼어내기 1080p", "");
    });
    let boxes = rects(&shapes, |r| r.fill != Color32::TRANSPARENT);
    let all = texts(&shapes);
    assert_eq!(all.len(), 15, "every widget drew its words: {all:?}");
    for (t, top, bottom) in all {
        if t == "파일" {
            continue; // a menu title has no frame until hovered
        }
        let b = boxes.iter().filter(|b| b.top() <= top && b.bottom() >= bottom).min_by(|a, b| a.height().total_cmp(&b.height()));
        let b = b.unwrap_or_else(|| panic!("no box around '{t}'"));
        centred(&format!("widget '{t}'"), (top, bottom), b.top(), b.bottom(), 0.6);
    }
}

/// A scroll bar never lies over what scrolls: the words of a long list end
/// before the bar's strip begins.
#[test]
fn scroll_bars_keep_clear_of_what_scrolls() {
    let (mut room, mut bar) = (0.0, 0.0);
    let shapes = draw(|ui| {
        bar = ui.spacing().scroll.allocated_width();
        ui.set_width(200.0);
        let out = egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
            for i in 0..30 {
                let (r, _) = crate::controls::list_row(ui, ui.available_width(), theme::height::ROW, i == 0);
                crate::controls::row_text(ui.painter(), r, crate::controls::ROW_INSET, "가나다", Color32::WHITE);
            }
        });
        room = out.inner_rect.right();
    });
    assert!(bar >= 8.0, "the bar has its own strip ({bar})");
    let row = rects(&shapes, |r| r.fill == ACCENT.dim)[0];
    assert!(row.right() <= room + 0.5, "row ends at {} past the scrolled room {room}", row.right());
    let bar_left = shapes.iter().filter_map(|s| if let Shape::Rect(r) = s { (r.rect.width() <= 10.0 && r.rect.height() > 10.0).then_some(r.rect.left()) } else { None }).fold(f32::INFINITY, f32::min);
    assert!(bar_left >= row.right(), "bar at {bar_left} lies over the row ending at {}", row.right());
}

/// A card's title and hint sit as a pair in the middle of their room, at
/// every card height, the title above.
#[test]
fn a_cards_title_and_hint_sit_in_the_middle() {
    for h in [40.0, 48.0, 62.0, 80.0] {
        let room = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, h));
        let shapes = draw(|ui| {
            crate::controls::title_and_hint(ui.painter(), room, 20.0, ("1080p 가로", 13.0, theme::TEXT), ("유튜브 · 16:9", 10.5, theme::TEXT_DIM));
        });
        let t = texts(&shapes);
        assert_eq!(t.len(), 2, "two lines: {t:?}");
        assert!(t[0].2 < t[1].1, "title above the hint: {t:?}");
        centred(&format!("pair at {h}"), (t[0].1, t[1].2), room.top(), room.bottom(), 0.6);
    }
}

/// A newly chosen panel tab's line slides there: part way at first, then
/// all the way under it.
#[test]
fn a_panel_tabs_line_slides_to_the_chosen_tab() {
    let ctx = egui::Context::default();
    theme::apply(&ctx, ACCENT, theme::system_korean_font());
    let line = |page: u8| {
        let mut page = page;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0))), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| crate::controls::panel_tabs(ui, &mut page, &[(0, "미디어"), (1, "글자"), (2, "전환")]));
        out.textures_delta.clear();
        let mut shapes = Vec::new();
        out.shapes.into_iter().for_each(|c| flatten(c.shape, &mut shapes));
        rects(&shapes, |r| r.fill == ACCENT.main)[0]
    };
    let first = line(0);
    line(0);
    line(2);
    let moving = line(2);
    let mut end = moving;
    for _ in 0..40 {
        end = line(2);
    }
    assert!(moving.left() > first.left() + 1.0 && moving.left() < end.left() - 1.0, "part way: {first:?} {moving:?} {end:?}");
    assert!(end.left() > 200.0 - 1.0, "under the third tab at last: {end:?}");
}
