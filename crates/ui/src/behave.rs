//! The shared widgets still do what egui's did: driven with real pointer
//! events (move, press, release), frame by frame, headless.

use egui::{Event, PointerButton, Pos2, Rect as R, Response};

/// A rect that starts empty, so test state can be `Default`.
#[derive(Clone, Copy)]
struct Rect(R);
impl Default for Rect {
    fn default() -> Self {
        Self(R::NOTHING)
    }
}
impl Rect {
    fn center(&self) -> Pos2 {
        self.0.center()
    }
}
impl From<R> for Rect {
    fn from(r: R) -> Self {
        Self(r)
    }
}

use crate::theme::{self, Accent};
use crate::widgets::{Combo, button, check, choose, menu, radio_value};

struct Sim {
    ctx: egui::Context,
    events: Vec<Event>,
}

impl Sim {
    fn new() -> Self {
        let ctx = egui::Context::default();
        theme::apply(&ctx, Accent { main: egui::Color32::RED, dim: egui::Color32::DARK_RED }, theme::system_korean_font());
        Self { ctx, events: Vec::new() }
    }

    /// One frame with the events queued so far; the cursor it asked for.
    fn frame<T>(&mut self, st: &mut T, add: fn(&mut egui::Ui, &mut T)) -> egui::CursorIcon {
        let input = egui::RawInput {
            screen_rect: Some(R::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))),
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| add(ui, st));
        out.textures_delta.clear();
        out.platform_output.cursor_icon
    }

    fn hover(&mut self, at: Pos2) {
        self.events.push(Event::PointerMoved(at));
    }

    fn press(&mut self, at: Pos2, pressed: bool) {
        self.events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() });
    }

    /// Moves there, presses, releases (three frames, like a hand), then one
    /// more frame for what the click opened or closed to show.
    fn click<T>(&mut self, at: Pos2, st: &mut T, add: fn(&mut egui::Ui, &mut T)) {
        self.hover(at);
        self.frame(st, add);
        self.press(at, true);
        self.frame(st, add);
        self.press(at, false);
        self.frame(st, add);
        self.frame(st, add);
    }
}

#[derive(Default)]
struct Clicks {
    rect: Rect,
    clicks: u32,
}

#[test]
fn a_button_reports_its_click() {
    let mut s = Sim::new();
    let mut st = Clicks::default();
    let f: fn(&mut egui::Ui, &mut Clicks) = |ui, st| {
        let r: Response = ui.add(button("저장"));
        st.rect = r.rect.into();
        st.clicks += r.clicked() as u32;
    };
    s.frame(&mut st, f);
    s.click(st.rect.center(), &mut st, f);
    assert_eq!(st.clicks, 1);
}

#[derive(Default)]
struct Picks {
    on: bool,
    pick: u8,
    round: u8,
    rects: [Rect; 3],
}

#[test]
fn a_check_box_flips_and_choices_pick() {
    let mut s = Sim::new();
    let mut st = Picks::default();
    let f: fn(&mut egui::Ui, &mut Picks) = |ui, st| {
        st.rects[0] = check(ui, &mut st.on, "격자 맞춤").rect.into();
        st.rects[1] = choose(ui, &mut st.pick, 2, "둘째").rect.into();
        st.rects[2] = radio_value(ui, &mut st.round, 7, "문서 전체").rect.into();
    };
    s.frame(&mut st, f);
    let r = st.rects;
    for rect in r {
        s.click(rect.center(), &mut st, f);
    }
    assert!(st.on, "check box turned on");
    assert_eq!(st.pick, 2, "choice picked");
    assert_eq!(st.round, 7, "radio picked");
    s.click(r[0].center(), &mut st, f);
    assert!(!st.on, "check box turned off again");
}

#[derive(Default)]
struct Drop {
    paper: &'static str,
    field: Rect,
    items: Vec<Rect>,
    open: bool,
}

#[test]
fn a_drop_down_opens_picks_and_closes() {
    let mut s = Sim::new();
    let mut st = Drop { paper: "A4", ..Default::default() };
    let f: fn(&mut egui::Ui, &mut Drop) = |ui, st| {
        let mut items = Vec::new();
        let r = Combo::from_id_salt("paper").width(150.0).selected_text(st.paper).show_ui(ui, |ui| {
            items = ["A4", "B5", "Letter"].iter().map(|n| choose(ui, &mut st.paper, *n, *n).rect.into()).collect();
        });
        st.field = r.response.rect.into();
        st.open = r.inner.is_some();
        if st.open {
            st.items = items;
        }
    };
    s.frame(&mut st, f);
    assert!(!st.open);
    s.click(st.field.center(), &mut st, f);
    assert!(st.open, "the list opened");
    assert_eq!(st.items.len(), 3);
    s.click(st.items[1].center(), &mut st, f);
    assert_eq!(st.paper, "B5", "picked from the list");
    assert!(!st.open, "the list closed after picking");
}

#[derive(Default)]
struct Bar {
    titles: [Rect; 2],
    shown: [bool; 2],
    entry: Rect,
    ran: u32,
}

#[test]
fn a_menu_bar_opens_switches_on_hover_and_runs_an_entry() {
    let mut s = Sim::new();
    let mut st = Bar::default();
    let f: fn(&mut egui::Ui, &mut Bar) = |ui, st| {
        egui::MenuBar::new().ui(ui, |ui| {
            let a = menu(ui, "파일", |ui| {
                crate::controls::menu_entry(ui, true, "열기", "Ctrl+O");
            });
            st.titles[0] = a.response.rect.into();
            st.shown[0] = a.inner.is_some();
            let b = menu(ui, "편집", |ui| {
                let r = crate::controls::menu_entry(ui, true, "되돌리기", "Ctrl+Z");
                st.entry = r.rect.into();
                st.ran += r.clicked() as u32;
            });
            st.titles[1] = b.response.rect.into();
            st.shown[1] = b.inner.is_some();
        });
    };
    s.frame(&mut st, f);
    let t = st.titles;
    s.click(t[0].center(), &mut st, f);
    assert_eq!(st.shown, [true, false], "파일 opened");
    s.hover(t[1].center());
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.shown, [false, true], "hovering 편집 switched to it");
    s.click(st.entry.center(), &mut st, f);
    assert_eq!(st.ran, 1, "the entry ran");
    assert_eq!(st.shown, [false, false], "the menu closed");
}

#[test]
fn long_words_are_cut_to_fit_when_asked() {
    let mut s = Sim::new();
    let mut width = 0.0;
    s.frame(&mut width, |ui, w| {
        ui.set_max_width(120.0);
        *w = ui.add(button("아주 긴 글꼴 이름이 들어가는 버튼입니다").truncate()).rect.width();
    });
    assert!(width <= 121.0, "button kept to its room: {width}");
}

#[derive(Default)]
struct Spots {
    rects: Vec<Rect>,
    text: String,
}

/// Pointing at anything you click shows the hand, whoever drew it; things
/// you drag and text fields keep their own cursor; nothing under the pointer
/// keeps the arrow.
#[test]
fn clickable_things_show_the_pointing_hand() {
    use egui::CursorIcon::*;
    let mut s = Sim::new();
    let mut st = Spots::default();
    let f: fn(&mut egui::Ui, &mut Spots) = |ui, st| {
        st.rects.clear();
        st.rects.push(ui.add(button("저장")).rect.into());
        st.rects.push(crate::controls::list_row(ui, 200.0, 28.0, false).1.rect.into());
        st.rects.push(ui.allocate_exact_size(egui::vec2(60.0, 20.0), egui::Sense::click()).1.rect.into());
        st.rects.push(ui.allocate_exact_size(egui::vec2(60.0, 20.0), egui::Sense::click_and_drag()).1.rect.into());
        st.rects.push(ui.text_edit_singleline(&mut st.text).rect.into());
        st.rects.push(ui.add_enabled(false, button("못 누름")).rect.into());
        st.rects.push(ui.allocate_exact_size(egui::vec2(60.0, 20.0), egui::Sense::hover()).1.rect.into());
    };
    s.frame(&mut st, f);
    let spots: Vec<Pos2> = st.rects.iter().map(|r| r.center()).collect();
    let want = [PointingHand, PointingHand, PointingHand, Default, Text, Default, Default];
    let names = ["button", "list row", "hand-made click area", "drag area", "text field", "disabled button", "hover only"];
    for ((at, want), name) in spots.into_iter().zip(want).zip(names) {
        s.hover(at);
        s.frame(&mut st, f);
        let got = s.frame(&mut st, f);
        assert_eq!(got, want, "{name}");
    }
}

#[derive(Default)]
struct Num {
    v: f64,
    n: u32,
    rect: Rect,
    int_rect: Rect,
}

/// The number field: dragging right raises it within its range, a click
/// lets you type a value (with or without its unit), a double click goes
/// back to its reset value.
#[test]
fn a_number_field_drags_takes_typing_and_resets() {
    use crate::widgets::number;
    let mut s = Sim::new();
    let mut st = Num { v: 10.0, n: 5, ..Default::default() };
    let f: fn(&mut egui::Ui, &mut Num) = |ui, st| {
        st.rect = ui.add(number(&mut st.v).range(0.0..=40.0).speed(0.5).unit(" px").reset(12.0)).rect.into();
        st.int_rect = ui.add(number(&mut st.n).range(1..=60).unit(" 칸")).rect.into();
    };
    s.frame(&mut st, f);
    let c = st.rect.center();
    // Drag 20 points right at 0.5 a point: +10.
    s.hover(c);
    s.frame(&mut st, f);
    s.press(c, true);
    s.frame(&mut st, f);
    for dx in [5.0, 10.0, 20.0] {
        s.hover(c + egui::vec2(dx, 0.0));
        s.frame(&mut st, f);
    }
    s.press(c + egui::vec2(20.0, 0.0), false);
    s.frame(&mut st, f);
    assert_eq!(st.v, 20.0, "dragged up");
    // Far past the end stays at the end.
    s.press(c, true);
    s.frame(&mut st, f);
    s.hover(c + egui::vec2(400.0, 0.0));
    s.frame(&mut st, f);
    s.press(c + egui::vec2(400.0, 0.0), false);
    s.frame(&mut st, f);
    assert_eq!(st.v, 40.0, "kept within the range");
    // Click, type, Enter.
    s.click(c, &mut st, f);
    s.frame(&mut st, f);
    s.events.push(Event::Text("7.5 px".into()));
    s.frame(&mut st, f);
    s.events.push(Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.v, 7.5, "typed value taken, unit ignored");
    // Double click goes back to 12.
    s.hover(c);
    s.frame(&mut st, f);
    for _ in 0..2 {
        s.press(c, true);
        s.frame(&mut st, f);
        s.press(c, false);
        s.frame(&mut st, f);
    }
    s.frame(&mut st, f);
    assert_eq!(st.v, 12.0, "double click reset");
    // Whole numbers stay whole while dragging.
    let ci = st.int_rect.center();
    s.press(ci, true);
    s.frame(&mut st, f);
    s.hover(ci + egui::vec2(7.0, 0.0));
    s.frame(&mut st, f);
    s.press(ci + egui::vec2(7.0, 0.0), false);
    s.frame(&mut st, f);
    assert!(st.n > 5, "whole number raised: {}", st.n);
}
