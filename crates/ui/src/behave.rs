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

/// The number field only takes typing: dragging leaves it alone, a click
/// lets you type (with or without its unit), Enter takes it within its
/// range, Esc leaves it as it was.
#[test]
fn a_number_field_takes_typing_only() {
    use crate::widgets::number;
    let mut s = Sim::new();
    let mut st = Num { v: 10.0, n: 5, ..Default::default() };
    let f: fn(&mut egui::Ui, &mut Num) = |ui, st| {
        st.rect = ui.add(number(&mut st.v).range(0.0..=40.0).unit(" px")).rect.into();
        st.int_rect = ui.add(number(&mut st.n).range(1..=60).unit(" 칸")).rect.into();
    };
    let enter = || Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    let esc = || Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    s.frame(&mut st, f);
    let c = st.rect.center();
    // Dragging does nothing.
    s.hover(c);
    s.frame(&mut st, f);
    s.press(c, true);
    s.frame(&mut st, f);
    s.hover(c + egui::vec2(60.0, 0.0));
    s.frame(&mut st, f);
    s.press(c + egui::vec2(60.0, 0.0), false);
    s.frame(&mut st, f);
    s.events.push(esc());
    s.frame(&mut st, f);
    assert_eq!(st.v, 10.0, "dragging leaves it alone");
    // Click, type over it, Enter.
    s.click(c, &mut st, f);
    s.events.push(Event::Text("7.5 px".into()));
    s.frame(&mut st, f);
    s.events.push(enter());
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.v, 7.5, "typed value taken, unit ignored");
    // Past the range: kept at its end.
    s.click(c, &mut st, f);
    s.events.push(Event::Text("99".into()));
    s.frame(&mut st, f);
    s.events.push(enter());
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.v, 40.0, "kept within the range");
    // Esc leaves it.
    s.click(c, &mut st, f);
    s.events.push(Event::Text("3".into()));
    s.frame(&mut st, f);
    s.events.push(esc());
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.v, 40.0, "Esc kept the old value");
    // Whole numbers stay whole.
    s.click(st.int_rect.center(), &mut st, f);
    s.events.push(Event::Text("12.7".into()));
    s.frame(&mut st, f);
    s.events.push(enter());
    s.frame(&mut st, f);
    s.frame(&mut st, f);
    assert_eq!(st.n, 13, "rounded to a whole number");
}

#[derive(Default)]
struct ZoomSt {
    v: f32,
    got: Vec<crate::controls::Zoom>,
    rect: Rect,
}

/// The zoom bar: − and + hand back which end was pressed, left to right.
#[test]
fn a_zoom_bar_reports_its_ends() {
    use crate::controls::{Zoom, zoom_bar};
    let mut s = Sim::new();
    let mut st = ZoomSt { v: 100.0, ..Default::default() };
    let f: fn(&mut egui::Ui, &mut ZoomSt) = |ui, st| {
        let r = ui.horizontal(|ui| zoom_bar(ui, &mut st.v, 25.0..=500.0, "축소", "확대"));
        st.rect = r.response.rect.into();
        if let Some(z) = r.inner {
            st.got.push(z);
        }
    };
    s.frame(&mut st, f);
    let r = st.rect.0;
    s.click(egui::pos2(r.left() + 10.0, r.center().y), &mut st, f);
    s.click(egui::pos2(r.right() - 10.0, r.center().y), &mut st, f);
    assert_eq!(st.got, vec![Zoom::Out, Zoom::In]);
    assert_eq!(st.v, 100.0, "the buttons leave the value to the program");
}

#[derive(Default)]
struct DropSt {
    button: Rect,
    list: Option<Rect>,
}

/// A drop-down list: a press opens it under the button, a click inside
/// leaves it open, a click outside shuts it.
#[test]
fn a_drop_down_list_opens_and_shuts_on_outside_clicks() {
    let mut s = Sim::new();
    let mut st = DropSt::default();
    let f: fn(&mut egui::Ui, &mut DropSt) = |ui, st| {
        let b = ui.add(crate::widgets::button("목록"));
        st.button = b.rect.into();
        st.list = crate::widgets::drop_down(&b).show(|ui| {
            ui.label("안쪽");
            ui.allocate_space(egui::vec2(120.0, 60.0));
            Rect(ui.min_rect())
        });
    };
    s.frame(&mut st, f);
    assert!(st.list.is_none(), "shut to begin with");
    s.click(st.button.center(), &mut st, f);
    let list = st.list.expect("open after a press").0;
    assert!(list.top() >= st.button.0.bottom() - 1.0 && (list.left() - st.button.0.left()).abs() < 12.0, "under the button's left edge: {list:?} vs {:?}", st.button.0);
    s.click(list.center(), &mut st, f);
    assert!(st.list.is_some(), "a click inside leaves it open");
    s.click(egui::pos2(700.0, 500.0), &mut st, f);
    assert!(st.list.is_none(), "a click outside shuts it");
}

#[derive(Default)]
struct Parts {
    on: bool,
    chip: Rect,
    head: Rect,
    body_shown: bool,
}

/// A toggle chip flips on each press; a fold opens and shuts on its title.
#[test]
fn a_chip_flips_and_a_fold_opens_and_shuts() {
    let mut s = Sim::new();
    let mut st = Parts::default();
    let f: fn(&mut egui::Ui, &mut Parts) = |ui, st| {
        st.chip = crate::controls::toggle_chip(ui, &mut st.on, "그리드", "켜기/끄기").rect.into();
        let top = ui.cursor().top();
        st.body_shown = false;
        let mut shown = false;
        crate::controls::fold(ui, "f", "색 보정", false, false, |ui| {
            shown = true;
            ui.label("안");
        });
        st.body_shown = shown;
        st.head = R::from_min_size(egui::pos2(0.0, top), egui::vec2(200.0, theme::height::ROW)).into();
    };
    s.frame(&mut st, f);
    s.click(st.chip.center(), &mut st, f);
    assert!(st.on, "on after one press");
    s.click(st.chip.center(), &mut st, f);
    assert!(!st.on, "off after another");
    assert!(!st.body_shown, "a fold starts shut when asked");
    s.click(st.head.center(), &mut st, f);
    assert!(st.body_shown, "open after a press on its title");
    s.click(st.head.center(), &mut st, f);
    assert!(!st.body_shown, "shut again");
}
