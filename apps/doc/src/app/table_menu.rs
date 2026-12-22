//! The menus a table's work is reached from: the entries shared by the
//! toolbar's 표 group and the right-click menu, and the right-click menu
//! itself (table work inside a table, the clipboard everywhere).

use eframe::egui;
use ttukttak_ui::controls::menu_entry;

use super::App;
use crate::entities::editor::Editor;

impl App {
    /// 줄/칸 넣기: rows and columns by the caret's cell, and rows taken from
    /// a file. Returns whether the document changed (a file's rows come
    /// later, once it is read).
    pub(super) fn add_entries(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        for (label, f) in [
            ("위에 줄 넣기", (|e| e.add_row(false)) as fn(&mut Editor)),
            ("아래에 줄 넣기", |e| e.add_row(true)),
            ("왼쪽에 칸 넣기", |e| e.add_col(false)),
            ("오른쪽에 칸 넣기", |e| e.add_col(true)),
        ] {
            if menu_entry(ui, true, label, "").clicked() {
                f(&mut self.ed);
                changed = true;
            }
        }
        ui.separator();
        let free = self.merging.is_none();
        if menu_entry(ui, free, "파일에서 줄 이어 붙이기…", "").on_hover_text("엑셀·CSV 파일(또는 다른 문서의 첫 표)의 줄을 이 표 아래에 붙입니다.\n이 표와 같은 머리글 줄은 빼고, 새 줄은 표의 마지막 줄 모양을 따릅니다").clicked() {
            let ctx = ui.ctx().clone();
            self.append_rows(&ctx);
        }
        changed
    }

    /// 지우기: the caret's (or the picked cells') rows or columns, or the table.
    pub(super) fn delete_entries(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        for (label, f) in [("줄 지우기", (|e| e.delete_row()) as fn(&mut Editor)), ("칸 지우기", |e| e.delete_col()), ("표 지우기", |e| e.delete_table())] {
            if menu_entry(ui, true, label, "").clicked() {
                f(&mut self.ed);
                changed = true;
            }
        }
        changed
    }

    /// The right-click menu over the document: the clipboard, and in a
    /// table its rows, columns and cells.
    pub(super) fn context_menu(&mut self, resp: &egui::Response) {
        let mut changed = false;
        resp.context_menu(|ui| {
            ui.set_min_width(190.0);
            let some = self.ed.cells.is_some() || self.ed.selection().is_some();
            if menu_entry(ui, some, "잘라내기", "Ctrl+X").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestCut);
            }
            if menu_entry(ui, some, "복사", "Ctrl+C").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestCopy);
            }
            if menu_entry(ui, true, "붙여넣기", "Ctrl+V").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            ui.separator();
            if !self.ed.in_table() {
                if menu_entry(ui, true, "모두 선택", "Ctrl+A").clicked() {
                    self.ed.select_all();
                }
                return;
            }
            changed |= self.add_entries(ui);
            ui.separator();
            changed |= self.delete_entries(ui);
            ui.separator();
            if menu_entry(ui, true, "칸 합치기", "").clicked() {
                if self.ed.merge_cells() {
                    changed = true;
                } else {
                    self.status = "합칠 칸들을 먼저 고르세요: 한 칸에서 다른 칸으로 끌기, 또는 Shift+클릭".into();
                }
            }
            if menu_entry(ui, true, "칸 나누기", "").clicked() {
                if self.ed.split_cell() {
                    changed = true;
                } else {
                    self.status = "합쳐진 칸 안에서 누르세요".into();
                }
            }
            if menu_entry(ui, true, "표 전체 고르기", "").clicked() {
                self.ed.pick_table();
            }
        });
        if changed {
            self.after_edit();
        }
    }
}
