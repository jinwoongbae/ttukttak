//! Dialogs: small windows over the program that ask or set something and
//! keep the rest out of reach until answered. One frame, one title, and the
//! buttons in a row at the right with the main choice in the accent.

use egui::{self, Color32, Key, RichText, Stroke};

use crate::controls::accent;
use crate::theme::{self, radius, size, space};

/// The smallest a dialog button is; longer words make it wider.
pub const BUTTON_SIZE: egui::Vec2 = egui::vec2(80.0, 30.0);

/// The frame every dialog has.
pub fn frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(radius::WINDOW as u8)
        .inner_margin(space::XL as i8)
}

/// A dialog `width` wide over everything, named `id`; what `add` gave.
pub fn show<R>(ctx: &egui::Context, id: &str, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    open(ctx, id, |ui| {
        ui.set_width(width);
        add(ui)
    })
    .inner
}

/// [`show`] for a dialog that sizes itself and wants to know when it was
/// asked to close (Esc, a click outside): `should_close()` on the answer.
pub fn open<R>(ctx: &egui::Context, id: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::ModalResponse<R> {
    egui::Modal::new(egui::Id::unique(("ttukttak-dialog", id))).frame(frame()).show(ctx, add)
}

/// Says the program is at work (opening a file) so nobody wonders whether
/// it is: a turning mark, what it is doing (`what`), on what (`on`, the
/// file's name), the step it is at when the work says (`step`), and how
/// long so far once that is a second or more. It keeps the rest out of
/// reach and has no buttons: the program stops calling it when the work is
/// done.
pub fn busy(ctx: &egui::Context, id: &str, what: &str, on: &str, step: Option<&str>, seconds: f64) {
    open(ctx, id, |ui| {
        ui.set_min_width(320.0);
        ui.set_max_width(520.0);
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(22.0).color(accent(ui).main));
            ui.add_space(space::L);
            ui.vertical(|ui| {
                title(ui, what);
                message(ui, on);
                let time = (seconds >= 1.0).then(|| format!("{}초", seconds as u64));
                let line = match (step, time) {
                    (Some(s), Some(t)) => Some(format!("{s}… {t}")),
                    (Some(s), None) => Some(format!("{s}…")),
                    (None, t) => t,
                };
                if let Some(line) = line {
                    ui.add_space(space::S);
                    ui.label(RichText::new(line).size(size::BODY).color(theme::TEXT));
                }
            });
        });
    });
}

/// The dialog's title, in 뚝딱체.
pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::title_font(size::TITLE)).color(theme::TEXT));
    ui.add_space(space::S);
}

/// A line of explanation under the title.
pub fn message(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).size(size::BODY).color(theme::TEXT_DIM));
}

/// The row of buttons at the bottom, from the right: add the rightmost
/// (취소) first and the main choice last.
pub fn buttons<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.add_space(space::L + space::S);
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add).inner
}

/// The main choice (저장, 적용, 확인): white on the program's accent.
pub fn primary(label: &str) -> DialogButton {
    DialogButton { label: label.to_owned(), primary: true }
}

/// Any other choice (저장 안 함, 취소).
pub fn button(label: &str) -> DialogButton {
    DialogButton { label: label.to_owned(), primary: false }
}

/// A dialog's button, drawn here so its words sit in the middle like every
/// other label (`ui.add`, or `ui.add_enabled` to grey it out).
pub struct DialogButton {
    label: String,
    primary: bool,
}

impl egui::Widget for DialogButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let font = egui::FontId::proportional(size::BODY);
        let w = ui.painter().layout_no_wrap(self.label.clone(), font.clone(), Color32::WHITE).size().x;
        let size = egui::vec2((w + 28.0).max(BUTTON_SIZE.x).round(), BUTTON_SIZE.y);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let a = accent(ui);
        let on = ui.is_enabled();
        let hot = on && resp.hovered();
        let down = on && resp.is_pointer_button_down_on();
        let (fill, line, text) = match (self.primary, on) {
            (_, false) => (theme::WIDGET, theme::BORDER, theme::TEXT_OFF),
            (true, _) => (if down { theme::pressed(a.dim.lerp_to_gamma(a.main, 0.18)) } else if hot { a.dim.lerp_to_gamma(a.main, 0.18) } else { a.dim }, a.main, Color32::WHITE),
            (false, _) => (if down { theme::pressed(theme::HOVER_STRONG) } else if hot { theme::HOVER_STRONG } else { theme::WIDGET }, if hot { theme::BORDER_STRONG } else { theme::BORDER }, if hot { Color32::WHITE } else { theme::TEXT }),
        };
        let p = ui.painter();
        p.rect(rect, radius::BUTTON, fill, Stroke::new(1.0, line), egui::StrokeKind::Inside);
        crate::controls::text_centered(p, rect, &self.label, font, text);
        if on { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// What to do with unsaved changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveChoice {
    Save,
    Discard,
    Cancel,
}

/// "저장하지 않은 내용이 있습니다": save the file called `name`, don't, or
/// cancel (also Esc). Shown every frame while asked; the answer once given.
pub fn confirm_save(ctx: &egui::Context, name: &str) -> Option<SaveChoice> {
    show(ctx, "confirm-save", 340.0, |ui| {
        title(ui, "저장하지 않은 내용이 있습니다");
        message(ui, format!("'{name}'{} 닫기 전에 저장할까요?", object_particle(name)));
        buttons(ui, |ui| {
            let cancel = ui.add(button("취소")).clicked() || ui.input(|i| i.key_pressed(Key::Escape));
            let discard = ui.add(button("저장 안 함")).clicked();
            let save = ui.add(primary("저장")).clicked();
            if save {
                Some(SaveChoice::Save)
            } else if discard {
                Some(SaveChoice::Discard)
            } else if cancel {
                Some(SaveChoice::Cancel)
            } else {
                None
            }
        })
    })
}

/// 을 or 를 after `word`, by its last syllable; 을(를) after anything else.
pub fn object_particle(word: &str) -> &'static str {
    match word.chars().last() {
        Some(c @ '가'..='힣') => {
            if (c as u32 - '가' as u32).is_multiple_of(28) {
                "를"
            } else {
                "을"
            }
        }
        _ => "을(를)",
    }
}

#[cfg(test)]
mod tests {
    use super::object_particle;

    #[test]
    fn the_object_particle_follows_the_last_syllable() {
        assert_eq!(object_particle("새 문서"), "를");
        assert_eq!(object_particle("도면"), "을");
        assert_eq!(object_particle("plan.dxf"), "을(를)");
    }
}
