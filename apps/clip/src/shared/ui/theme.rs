//! Look and feel: the series' shared theme (`ttukttak_ui::theme`) in this
//! program's red.

use eframe::egui::{self, Color32};
pub use ttukttak_ui::theme::*;
use ttukttak_ui::theme::{self, Accent};

pub const ACCENT: Color32 = Color32::from_rgb(234, 88, 74);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(112, 46, 42);
/// Behind the preview.

pub fn apply(ctx: &egui::Context) {
    theme::apply(ctx, Accent { main: ACCENT, dim: ACCENT_DIM }, theme::system_korean_font());
}
