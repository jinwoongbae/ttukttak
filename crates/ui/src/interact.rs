//! Every shared part that can be pressed answers the hand the same way:
//! pointed at, it looks different and shows the pointing hand; held down,
//! it turns a little deeper and reports nothing yet; let go, it reports the press; switched off, it
//! does none of that. One table, the same four checks for each.

#![allow(clippy::disallowed_methods)]

use egui::{CursorIcon, Event, Pos2, Shape};

use crate::theme::{self, Accent};

/// One part drawn: where to point, and whether it said it was pressed.
type Part = fn(&mut egui::Ui) -> (Pos2, bool);

fn r(resp: egui::Response) -> (Pos2, bool) {
    (resp.rect.center(), resp.clicked())
}

fn parts() -> Vec<(&'static str, Part)> {
    use crate::controls as c;
    use crate::icons::Common;
    use crate::widgets as w;
    vec![
        ("widgets::button", |ui| r(ui.add(w::button("열기")))),
        ("widgets::button small", |ui| r(ui.add(w::button("열기").small()))),
        ("widgets::choice", |ui| r(w::choice(ui, false, "1080p"))),
        ("widgets::radio", |ui| r(w::radio(ui, false, "가로"))),
        ("widgets::check", |ui| {
            let mut on = false;
            r(w::check(ui, &mut on, "격자"))
        }),
        ("widgets::menu", |ui| {
            let m = w::menu(ui, "파일", |ui| ui.label("x"));
            (m.response.rect.center(), m.response.clicked())
        }),
        ("widgets::Combo", |ui| {
            let m = w::Combo::from_id_salt("combo").selected_text("A4").show_ui(ui, |ui| ui.label("x"));
            (m.response.rect.center(), m.response.clicked())
        }),
        ("widgets::number", |ui| {
            let mut v = 10.0;
            r(ui.add(w::number(&mut v).unit(" px")))
        }),
        ("dialog::button", |ui| r(ui.add(crate::dialog::button("취소")))),
        ("dialog::primary", |ui| r(ui.add(crate::dialog::primary("저장")))),
        ("controls::close_button", |ui| r(c::close_button(ui, "닫기"))),
        ("controls::tool_button", |ui| r(c::tool_button(ui, Common::Open, "열기", ""))),
        ("controls::tool_toggle", |ui| r(c::tool_toggle(ui, Common::Eye, "보기", false, ""))),
        ("controls::small_icon", |ui| r(c::small_icon(ui, Common::Plus, false, ""))),
        ("controls::icon_text_button", |ui| r(c::icon_text_button(ui, Common::PopOut, "떼어내기", ""))),
        ("controls::toggle_chip", |ui| {
            let mut on = false;
            r(c::toggle_chip(ui, &mut on, "그리드", ""))
        }),
        ("controls::menu_entry", |ui| r(c::menu_entry(ui, true, "열기", "Ctrl+O"))),
        ("controls::list_row", |ui| r(c::list_row(ui, 200.0, theme::height::ROW, false).1)),
        ("controls::card", |ui| r(c::card(ui, egui::vec2(160.0, 60.0), false).1)),
        ("controls::panel_tabs", |ui| {
            let mut page = 0;
            let top = ui.cursor().top();
            let w = ui.available_width();
            c::panel_tabs(ui, &mut page, &[(0, "미디어"), (1, "글자"), (2, "전환")]);
            (egui::pos2(ui.min_rect().left() + w / 2.0, top + 13.0), page == 1)
        }),
        ("controls::segmented", |ui| {
            let top = ui.cursor().top();
            let left = ui.cursor().left();
            let got = c::segmented(ui, Some(0), &[(0, "720p", ""), (1, "1080p", ""), (2, "4K", "")], None);
            let w = ui.min_rect().width();
            (egui::pos2(left + w * 0.5, top + theme::height::CONTROL / 2.0), got == Some(1))
        }),
        ("controls::zoom_bar", |ui| {
            let mut v = 100.0;
            let z = ui.horizontal(|ui| c::zoom_bar(ui, &mut v, 25.0..=500.0, "축소", "확대"));
            (egui::pos2(z.response.rect.left() + 10.0, z.response.rect.center().y), z.inner.is_some())
        }),
        ("controls::fold", |ui| {
            let top = ui.cursor().top();
            let left = ui.cursor().left();
            let mut opened = false;
            c::fold(ui, "f", "색 보정", false, false, |_| opened = true);
            (egui::pos2(left + 60.0, top + theme::height::ROW / 2.0), opened)
        }),
        ("color::swatch_tile", |ui| r(crate::color::swatch_tile(ui, (200, 60, 60), egui::vec2(18.0, 18.0), false))),
        ("color::color_well", |ui| {
            let mut c = [200, 60, 60, 255];
            r(crate::color::color_well(ui, &mut c, false))
        }),
        ("controls::spot", |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::hover());
            let p = ui.painter().clone();
            r(c::spot(ui, &p, rect, egui::Id::unique("spot")))
        }),
        ("controls::tick_box", |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
            let p = ui.painter().clone();
            let mut on = false;
            r(c::tick_box(ui, &p, rect, egui::Id::unique("tick"), &mut on))
        }),
        ("controls::star_toggle", |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
            r(c::star_toggle(ui, rect, egui::Id::unique("star"), false))
        }),
        ("controls::arrow_end", |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 26.0), egui::Sense::hover());
            r(c::arrow_end(ui, rect, egui::Id::unique("arrow"), false))
        }),
        ("controls::split_button face", |ui| {
            let s = c::split_button(ui, egui::Id::unique("split"), egui::vec2(40.0, 26.0), 27.0, false);
            r(s.main_resp)
        }),
        ("controls::split_button arrow", |ui| {
            let s = c::split_button(ui, egui::Id::unique("split"), egui::vec2(40.0, 26.0), 27.0, false);
            r(s.arrow_resp)
        }),
        ("widgets::link", |ui| r(w::link(ui, "설정", 12.0))),
        ("tabs::show", |ui| {
            use crate::tabs::{Badge, Tab};
            let tabs = [
                Tab { name: "도면 1".into(), tip: String::new(), badge: Badge::Letters("D", egui::Color32::RED), dirty: false },
                Tab { name: "도면 2".into(), tip: String::new(), badge: Badge::Letters("D", egui::Color32::RED), dirty: false },
            ];
            let top = ui.cursor().top();
            let left = ui.cursor().left();
            let act = crate::tabs::show(ui, &tabs, 0, "새 탭");
            (egui::pos2(left + 8.0 + crate::tabs::TAB_W * 1.4, top + crate::tabs::TAB_H / 2.0), act.is_some())
        }),
    ]
}

/// What a frame drew, without where the text's letters went: fills,
/// strokes, colours, places.
fn look(shapes: Vec<egui::epaint::ClippedShape>) -> Vec<String> {
    fn walk(s: Shape, out: &mut Vec<String>) {
        match s {
            Shape::Vec(v) => v.into_iter().for_each(|s| walk(s, out)),
            Shape::Rect(r) => out.push(format!("rect {:?} {:?} {:?}", r.rect, r.fill, r.stroke)),
            Shape::Circle(c) => out.push(format!("circle {:?} {:?} {:?} {:?}", c.center, c.radius, c.fill, c.stroke)),
            Shape::Text(t) => out.push(format!("text {} {:?} {:?} {:?}", t.galley.job.text, t.pos, t.fallback_color, t.override_text_color)),
            Shape::Path(p) => out.push(format!("path {:?} {:?} {:?}", p.points, p.fill, p.stroke)),
            Shape::LineSegment { points, stroke } => out.push(format!("line {points:?} {stroke:?}")),
            Shape::Mesh(m) => out.push(format!("mesh {}", m.vertices.iter().map(|v| format!("{:?}", v.color)).collect::<String>())),
            other => out.push(format!("{other:?}")),
        }
    }
    let mut out = Vec::new();
    shapes.into_iter().for_each(|c| walk(c.shape, &mut out));
    out
}

struct Seen {
    look: Vec<String>,
    cursor: CursorIcon,
    acted: bool,
}

/// Draws `part` over a few frames with the pointer doing `hand`, on or off.
fn run(part: Part, enabled: bool, hand: &[Vec<Event>]) -> (Seen, Pos2) {
    let ctx = egui::Context::default();
    theme::apply(&ctx, Accent { main: egui::Color32::RED, dim: egui::Color32::DARK_RED }, theme::system_korean_font());
    let mut at = Pos2::ZERO;
    let mut last = None;
    let mut acted = false;
    let frames: Vec<Vec<Event>> = std::iter::once(Vec::new()).chain(hand.iter().cloned()).collect();
    for evs in frames {
        let events = evs
            .into_iter()
            .map(|e| match e {
                Event::PointerMoved(p) if p == Pos2::ZERO => Event::PointerMoved(at),
                Event::PointerButton { pos, button, pressed, modifiers } if pos == Pos2::ZERO => Event::PointerButton { pos: at, button, pressed, modifiers },
                e => e,
            })
            .collect();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (p, a) = part(ui);
                at = p;
                acted |= a;
            });
        });
        out.textures_delta.clear();
        last = Some(out);
    }
    let out = last.unwrap();
    (Seen { look: look(out.shapes), cursor: out.platform_output.cursor_icon, acted }, at)
}

fn moved() -> Event {
    Event::PointerMoved(Pos2::ZERO)
}
fn button(pressed: bool) -> Event {
    Event::PointerButton { pos: Pos2::ZERO, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
}

#[test]
fn every_shared_part_answers_the_hand_the_same_way() {
    let rest = vec![vec![], vec![], vec![]];
    let hover = vec![vec![moved()], vec![moved()], vec![]];
    let held = vec![vec![moved()], vec![moved()], vec![button(true)], vec![]];
    let click = vec![vec![moved()], vec![moved()], vec![button(true)], vec![button(false)], vec![]];
    let mut wrong = Vec::new();
    for (name, part) in parts() {
        let (r0, _) = run(part, true, &rest);
        let (h, _) = run(part, true, &hover);
        let (d, _) = run(part, true, &held);
        let (c, _) = run(part, true, &click);
        if h.look == r0.look {
            wrong.push(format!("{name}: looks the same when pointed at"));
        }
        if h.cursor != CursorIcon::PointingHand && !(name == "widgets::number" && h.cursor == CursorIcon::Text) {
            wrong.push(format!("{name}: pointed at, the cursor is {:?}", h.cursor));
        }
        if d.acted {
            wrong.push(format!("{name}: reports a press while still held"));
        }
        if d.look == h.look {
            wrong.push(format!("{name}: looks the same while held down as when pointed at"));
        }
        if !c.acted {
            wrong.push(format!("{name}: a press was not reported"));
        }
        let (off_r, _) = run(part, false, &rest);
        let (off_h, _) = run(part, false, &hover);
        let (off_c, _) = run(part, false, &click);
        if off_h.look != off_r.look {
            wrong.push(format!("{name}: switched off, it still lights up when pointed at"));
        }
        if off_h.cursor == CursorIcon::PointingHand {
            wrong.push(format!("{name}: switched off, it still shows the pointing hand"));
        }
        if off_c.acted {
            wrong.push(format!("{name}: switched off, a press still went through"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
