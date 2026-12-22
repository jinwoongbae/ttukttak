//! The buttons, choices, check boxes, drop-down fields and menu titles every
//! program uses. egui still does what they do (clicks, frames, popups, a menu
//! bar's hover switching); the words in them are drawn here, their ink in the
//! middle like every other label. Programs use these, never egui's own
//! (clippy.toml forbids those outside this module).
#![allow(clippy::disallowed_methods)]

use std::sync::Arc;

use egui::{Atom, Color32, Galley, Response, Stroke, TextStyle, TextWrapMode, Ui, Vec2, WidgetText};

use crate::controls::{ink_span, snap};

/// `text` as a piece egui lays out like words but leaves for us to draw.
fn words<'a>(ui: &Ui, text: impl Into<WidgetText>, style: TextStyle, width: Option<f32>) -> Atom<'a> {
    let mode = if width.is_some() { TextWrapMode::Truncate } else { TextWrapMode::Extend };
    let g: Arc<Galley> = text.into().into_galley(ui, Some(mode), width.unwrap_or(f32::INFINITY), style);
    let size = g.size();
    Atom::paint(size, move |ui, args| {
        let p = ui.painter();
        let (top, bottom) = ink_span(&g);
        let at = egui::pos2(args.rect.left(), args.rect.center().y - (top + bottom) / 2.0);
        p.galley(snap(p, at), g.clone(), args.fallback_text_color);
    })
}

/// A button: `ui.add(button("저장"))`; `.small()`, `.fill(..)`, `.frame(false)`…
/// as on egui's.
pub fn button(text: impl Into<WidgetText>) -> Button {
    Button { text: text.into(), shortcut: None, small: false, fill: None, stroke: None, frame: None, min: Vec2::ZERO, truncate: false, radius: None, selected: false }
}

pub struct Button {
    text: WidgetText,
    shortcut: Option<String>,
    small: bool,
    fill: Option<Color32>,
    stroke: Option<Stroke>,
    frame: Option<bool>,
    min: Vec2,
    truncate: bool,
    radius: Option<egui::CornerRadius>,
    selected: bool,
}

impl Button {
    /// A shortcut shown dimmed at the right (menu entries).
    pub fn shortcut_text(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    /// In the small size (egui's `small_button`).
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
    pub fn fill(mut self, c: impl Into<Color32>) -> Self {
        self.fill = Some(c.into());
        self
    }
    pub fn stroke(mut self, s: impl Into<Stroke>) -> Self {
        self.stroke = Some(s.into());
        self
    }
    pub fn frame(mut self, on: bool) -> Self {
        self.frame = Some(on);
        self
    }
    pub fn min_size(mut self, v: Vec2) -> Self {
        self.min = v;
        self
    }
    /// Cut long words with "…" to fit the room left.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
    pub fn corner_radius(mut self, r: impl Into<egui::CornerRadius>) -> Self {
        self.radius = Some(r.into());
        self
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
}

impl egui::Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = if self.small { TextStyle::Small } else { TextStyle::Button };
        let width = self.truncate.then(|| (ui.available_width() - 2.0 * ui.spacing().button_padding.x).max(10.0));
        let label = words(ui, self.text, style.clone(), width);
        let mut b = match self.shortcut.filter(|s| !s.is_empty()) {
            Some(s) => {
                let dim = egui::RichText::new(s).color(ui.visuals().weak_text_color());
                egui::Button::new((label, Atom::grow(), words(ui, dim, style, None)))
            }
            None => egui::Button::new(label),
        }
        .min_size(self.min)
        .selected(self.selected);
        if self.small {
            b = b.small();
        }
        if let Some(c) = self.fill {
            b = b.fill(c);
        }
        if let Some(s) = self.stroke {
            b = b.stroke(s);
        }
        if let Some(f) = self.frame {
            b = b.frame(f);
        }
        if let Some(r) = self.radius {
            b = b.corner_radius(r);
        }
        ui.add(b)
    }
}

/// A choice in a list that is on or off (egui's `selectable_label`).
pub fn choice(ui: &mut Ui, selected: bool, text: impl Into<WidgetText>) -> Response {
    let w = words(ui, text, TextStyle::Button, None);
    ui.selectable_label(selected, w)
}

/// Sets `current` to `value` when picked (egui's `selectable_value`).
pub fn choose<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, text: impl Into<WidgetText>) -> Response {
    let mut r = choice(ui, *current == value, text);
    if r.clicked() && *current != value {
        *current = value;
        r.mark_changed();
    }
    r
}

/// A round choice of several (egui's `radio`).
pub fn radio(ui: &mut Ui, selected: bool, text: impl Into<WidgetText>) -> Response {
    let w = words(ui, text, TextStyle::Button, None);
    ui.radio(selected, w)
}

/// Sets `current` to `value` when picked (egui's `radio_value`).
pub fn radio_value<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, text: impl Into<WidgetText>) -> Response {
    let mut r = radio(ui, *current == value, text);
    if r.clicked() && *current != value {
        *current = value;
        r.mark_changed();
    }
    r
}

/// A check box with its words.
pub fn check(ui: &mut Ui, on: &mut bool, text: impl Into<WidgetText>) -> Response {
    let text = text.into();
    if text.is_empty() {
        return ui.checkbox(on, "");
    }
    let w = words(ui, text, TextStyle::Button, None);
    ui.checkbox(on, w)
}

/// A title in the menu bar, or a button that opens a menu (egui's `menu_button`).
pub fn menu<R>(ui: &mut Ui, title: impl Into<WidgetText>, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<Option<R>> {
    let w = words(ui, title, TextStyle::Button, None);
    let (r, inner) = egui::containers::menu::MenuButton::from_button(egui::Button::new(w)).ui(ui, add);
    egui::InnerResponse::new(inner.map(|i| i.inner), r)
}

/// A drop-down field: `Combo::from_id_salt("paper").width(150.0)
/// .selected_text(name).show_ui(ui, |ui| ...)`, as egui's `ComboBox`.
pub struct Combo<'a> {
    combo: egui::ComboBox<'a>,
    text: WidgetText,
    width: Option<f32>,
    height: Option<f32>,
    fit: bool,
}

impl Combo<'_> {
    pub fn from_id_salt(salt: impl egui::AsIdSalt) -> Self {
        Self { combo: egui::ComboBox::from_id_salt(salt), text: WidgetText::default(), width: None, height: None, fit: false }
    }
    /// As wide as the chosen words need, not cut short (where the field
    /// sits in a row that makes room for it).
    pub fn fit(mut self) -> Self {
        self.fit = true;
        self
    }
    pub fn selected_text(mut self, text: impl Into<WidgetText>) -> Self {
        self.text = text.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    /// The most the open list grows before it scrolls.
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    pub fn show_ui<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<Option<R>> {
        let arrow = ui.spacing().icon_width + ui.spacing().icon_spacing + 2.0 * ui.spacing().button_padding.x;
        let width = if self.fit {
            let font = TextStyle::Button.resolve(ui.style());
            let text = self.text.text().to_owned();
            ui.fonts_mut(|f| f.layout_no_wrap(text, font, egui::Color32::WHITE).size().x) + arrow + 2.0
        } else {
            self.width.unwrap_or(ui.spacing().combo_width)
        };
        // The words get the field's room less the arrow's.
        let room = width - arrow;
        let w = words(ui, self.text, TextStyle::Button, Some(room.max(10.0)));
        let mut c = self.combo.width(width).selected_text(w);
        if let Some(h) = self.height {
            c = c.height(h);
        }
        c.show_ui(ui, add)
    }
}

/// A number field: `ui.add(number(&mut v).range(0.0..=40.0).unit(" px"))`.
/// Click it and type; Enter or a click elsewhere takes the value (kept in
/// its range), Esc leaves it as it was. Its words are drawn like every
/// other label.
pub fn number<N: egui::emath::Numeric>(value: &mut N) -> Number<'_, N> {
    Number { value, range: f64::MIN..=f64::MAX, decimals: 2, prefix: String::new(), unit: String::new(), width: None }
}

pub struct Number<'a, N: egui::emath::Numeric> {
    value: &'a mut N,
    range: std::ops::RangeInclusive<f64>,
    decimals: usize,
    prefix: String,
    unit: String,
    width: Option<f32>,
}

impl<N: egui::emath::Numeric> Number<'_, N> {
    pub fn range(mut self, r: std::ops::RangeInclusive<N>) -> Self {
        self.range = r.start().to_f64()..=r.end().to_f64();
        self
    }
    /// The most digits after the point (fewer when they are zeros).
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = n;
        self
    }
    /// Shown after the number: " px", " 초", " mm".
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = u.into();
        self
    }
    /// Shown before the number: "×".
    pub fn prefix(mut self, p: impl Into<String>) -> Self {
        self.prefix = p.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    fn shown(&self, v: f64) -> String {
        let places = if N::INTEGRAL { 0 } else { self.decimals };
        let mut s = format!("{v:.places$}");
        if s.contains('.') {
            s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        if s == "-0" {
            s = "0".into();
        }
        s
    }

    fn fit(&self, v: f64) -> f64 {
        let v = v.clamp(*self.range.start(), *self.range.end());
        let places = if N::INTEGRAL { 0 } else { self.decimals } as i32;
        let k = 10f64.powi(places);
        (v * k).round() / k
    }
}

/// A number field being typed into: the words so far, and whether it was
/// opened this frame (it then takes the keyboard and selects the number).
#[derive(Clone)]
struct Typing(String, bool);

impl<N: egui::emath::Numeric> egui::Widget for Number<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        use crate::theme;
        let id = ui.next_auto_id();
        let now = self.value.to_f64();
        let label = format!("{}{}{}", self.prefix, self.shown(now), self.unit);
        let font = egui::FontId::proportional(theme::size::BODY);
        let text_w = ui.painter().layout_no_wrap(label.clone(), font.clone(), Color32::WHITE).size().x;
        let w = self.width.unwrap_or((text_w + 20.0).max(56.0).round());
        let size = egui::vec2(w, ui.spacing().interact_size.y);

        if let Some(Typing(mut text, fresh)) = ui.data(|d| d.get_temp::<Typing>(id)) {
            let edit = egui::TextEdit::singleline(&mut text).id(id).align(egui::Align2::CENTER_CENTER).font(font).margin(egui::vec2(4.0, 2.0));
            // Same id as the field, so the text box is the field.
            let mut r = ui.add_sized(size, edit);
            if fresh {
                r.request_focus();
                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                    let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
                    state.cursor.set_char_range(Some(all));
                    state.store(ui.ctx(), id);
                }
            }
            let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
            if esc {
                ui.data_mut(|d| d.remove::<Typing>(id));
            } else if enter || r.lost_focus() {
                let cleaned: String = text.replace(',', ".").chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
                if let Ok(v) = cleaned.parse::<f64>() {
                    let v = self.fit(v);
                    if v != now {
                        *self.value = N::from_f64(v);
                        r.mark_changed();
                    }
                }
                ui.data_mut(|d| d.remove::<Typing>(id));
            } else {
                ui.data_mut(|d| d.insert_temp(id, Typing(text, false)));
            }
            return r;
        }

        let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
        let on = ui.is_enabled();
        if r.clicked() && on {
            ui.data_mut(|d| d.insert_temp(id, Typing(self.shown(now), true)));
            ui.ctx().request_repaint();
        }
        let hot = on && r.hovered();
        let p = ui.painter();
        let fill = if !on { theme::SUNKEN } else { crate::controls::hand_fill(&r, theme::WIDGET, theme::HOVER_STRONG) };
        p.rect(rect, theme::radius::BUTTON, fill, Stroke::new(1.0, if hot { theme::BORDER_STRONG } else { theme::BORDER }), egui::StrokeKind::Inside);
        crate::controls::text_centered(p, rect, &label, font, if on { theme::TEXT } else { theme::TEXT_OFF });
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        r
    }
}

/// The list that drops down under a button: `drop_down(&resp).show(|ui| ..)`.
/// It opens and shuts as the button is pressed, sits under its left edge,
/// and stays open until a click outside it (call `ui.close()` after a pick).
pub fn drop_down(button: &Response) -> DropDown<'_> {
    DropDown { button, id: None }
}

pub struct DropDown<'a> {
    button: &'a Response,
    id: Option<egui::Id>,
}

impl DropDown<'_> {
    /// A fixed name, for opening it from elsewhere.
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn show<R>(self, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let mut pop = egui::Popup::from_toggle_button_response(self.button).align(egui::RectAlign::BOTTOM_START).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if let Some(id) = self.id {
            pop = pop.id(id);
        }
        pop.show(add).map(|r| r.inner)
    }
}

/// Words to press that lead somewhere (설정, 내 서버 쓰기): quiet, lit and
/// underlined under the pointer, deeper while held.
pub fn link(ui: &mut Ui, text: &str, size: f32) -> Response {
    use crate::theme;
    let font = egui::FontId::proportional(size);
    let g = ui.painter().layout_no_wrap(text.to_string(), font.clone(), theme::TEXT_DIM);
    let (rect, resp) = ui.allocate_exact_size(g.size() + egui::vec2(0.0, 2.0), egui::Sense::click());
    let on = ui.is_enabled();
    let col = if !on {
        theme::TEXT_OFF
    } else if resp.is_pointer_button_down_on() {
        theme::pressed(theme::TEXT)
    } else if resp.hovered() {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    let p = ui.painter();
    crate::controls::text_left(p, rect, rect.left(), text, font, col);
    if on && resp.hovered() {
        p.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, col));
    }
    resp
}
