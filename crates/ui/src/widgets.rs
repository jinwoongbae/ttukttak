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
}

impl Combo<'_> {
    pub fn from_id_salt(salt: impl egui::AsIdSalt) -> Self {
        Self { combo: egui::ComboBox::from_id_salt(salt), text: WidgetText::default(), width: None, height: None }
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
        let width = self.width.unwrap_or(ui.spacing().combo_width);
        // The words get the field's room less the arrow's.
        let room = width - ui.spacing().icon_width - ui.spacing().icon_spacing - 2.0 * ui.spacing().button_padding.x;
        let w = words(ui, self.text, TextStyle::Button, Some(room.max(10.0)));
        let mut c = self.combo.width(width).selected_text(w);
        if let Some(h) = self.height {
            c = c.height(h);
        }
        c.show_ui(ui, add)
    }
}
