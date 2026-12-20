//! The block editor's bar.

use eframe::egui::{self, Rect, vec2};

use crate::entities::session::Session;
use crate::shared::ui::theme;
use ttukttak_ui::widgets::button;

/// The bar over the drawing while a block is open in the block editor:
/// its name, 기준점, 저장하고 닫기, 취소. True when 기준점 was pressed.
pub fn edit_bar(ui: &mut egui::Ui, s: &mut Session, rect: Rect) -> bool {
    let Some(be) = &s.block_edit else { return false };
    let name = be.block.name.clone();
    let changed = s.block_edit_changed();
    let mut close: Option<bool> = None;
    let mut base = false;
    ttukttak_ui::controls::overlay_bar(ui.ctx(), "block_edit_bar", rect.center_top() + vec2(0.0, 8.0), theme::WARN, |ui| {
        ui.label(egui::RichText::new("블록 편집기").font(theme::title_font(14.0)).color(theme::WARN));
        ui.label(egui::RichText::new(&name).strong());
        if changed {
            ui.label(egui::RichText::new("· 변경됨").color(theme::TEXT_DIM));
        }
        ui.add_space(8.0);
        if ui.add(button("기준점")).on_hover_text("블록의 기준점 바꾸기 (BASE). 기존 삽입은 제자리에 남습니다").clicked() {
            base = true;
        }
        if ui.add(button("저장하고 닫기")).on_hover_text("블록 정의를 바꾸고 모든 삽입에 반영 (BC)").clicked() {
            close = Some(true);
        }
        if ui.add(button("취소")).on_hover_text("바꾼 내용을 버리고 닫기").clicked() {
            close = Some(false);
        }
    });
    if let Some(save) = close {
        s.end_block_edit(save);
    }
    base
}
