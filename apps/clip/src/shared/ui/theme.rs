//! Look and feel: the series' shared theme (`ttukttak_ui::theme`) in this
//! program's red.

use eframe::egui::{self, Color32};
pub use ttukttak_ui::theme::{BORDER, HOVER, PANEL, PANEL_DARK, TEXT, TEXT_DIM, title_font};
use ttukttak_ui::theme::{self, Accent};

pub const ACCENT: Color32 = Color32::from_rgb(234, 88, 74);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(112, 46, 42);
/// Behind the preview.
pub const DESK: Color32 = Color32::from_rgb(58, 62, 69);
pub const WARN: Color32 = Color32::from_rgb(255, 196, 92);

pub fn apply(ctx: &egui::Context) {
    theme::apply(ctx, Accent { main: ACCENT, dim: ACCENT_DIM }, theme::system_korean_font());
}
