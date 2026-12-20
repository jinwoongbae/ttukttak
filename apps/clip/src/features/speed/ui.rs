//! 속도: how fast the clip plays.

use eframe::egui;

use crate::shared::ui::controls::section;
use ttukttak_ui::widgets::number;

/// Returns the speed asked for (the project applies it: the clip's length follows).
pub fn section_ui(ui: &mut egui::Ui, speed: f64) -> Option<f64> {
    let mut new = None;
    section(ui, "속도", false, |ui| {
        ui.horizontal(|ui| {
            let mut s = speed;
            if ui.add(number(&mut s).range(0.1..=16.0).speed(0.01).prefix("×").decimals(2)).changed() {
                new = Some(s);
            }
            const PRESETS: [(f64, &str, &str); 5] = [(0.5, "×0.5", ""), (1.0, "×1", ""), (1.5, "×1.5", ""), (2.0, "×2", ""), (4.0, "×4", "")];
            let cur = PRESETS.iter().map(|p| p.0).find(|v| (speed - v).abs() < 1e-6);
            if let Some(v) = ttukttak_ui::controls::segmented(ui, cur, &PRESETS, None) {
                new = Some(v);
            }
        });
        ttukttak_ui::text::hint(ui, "속도를 바꾸면 소리 높이도 함께 바뀝니다");
    });
    new
}
