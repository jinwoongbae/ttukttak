//! Look and feel: the series' shared theme (`ttukttak_ui::theme`) in this
//! program's green, with the UI font found through the program's own font list.

use eframe::egui::{self, Color32};
pub use ttukttak_ui::theme::{BORDER, HOVER, PANEL, PANEL_DARK, TEXT, TEXT_DIM};
use ttukttak_ui::theme::{self, Accent};

use crate::shared::lib::fonts::FontDb;

pub const ACCENT: Color32 = Color32::from_rgb(38, 176, 124);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(26, 92, 68);
/// Behind the pages.
pub const DESK: Color32 = Color32::from_rgb(58, 62, 69);
pub const WARN: Color32 = Color32::from_rgb(255, 196, 92);

pub fn apply(ctx: &egui::Context, fonts: &FontDb) {
    let korean = ["맑은 고딕", "나눔고딕", "noto sans kr", "굴림"].into_iter().find_map(|name| {
        let (path, index) = fonts.file_of(name)?;
        let mut fd = egui::FontData::from_owned(std::fs::read(&path).ok()?);
        fd.index = index;
        Some(fd)
    });
    theme::apply(ctx, Accent { main: ACCENT, dim: ACCENT_DIM }, korean);
}
