//! Look and feel: the series' shared theme (`ttukttak_ui::theme`) in this
//! program's blue, and the colours only a drawing needs.

use eframe::egui::{self, Color32};
pub use ttukttak_ui::theme::{BORDER, PANEL, PANEL_DARK, TEXT, TEXT_DIM, title_font};
use ttukttak_ui::theme::{self, Accent};

pub const ACCENT: Color32 = Color32::from_rgb(77, 158, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(38, 79, 128);
pub const SNAP: Color32 = Color32::from_rgb(255, 196, 0);
pub const ERROR: Color32 = Color32::from_rgb(255, 120, 110);

pub fn apply(ctx: &egui::Context) {
    theme::apply(ctx, Accent { main: ACCENT, dim: ACCENT_DIM }, theme::system_korean_font());
}
