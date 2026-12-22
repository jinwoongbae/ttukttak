//! The 문서 합치기 window and choosing files.

use std::path::PathBuf;

use eframe::egui::{self, Key, RichText};

use crate::shared::ui::theme;

use super::model::MergeDlg;

/// The kinds of file that can go in.
pub const KINDS: [&str; 6] = ["hwp", "hwpx", "docx", "xlsx", "csv", "tsv"];

pub fn pick_files() -> Option<Vec<PathBuf>> {
    rfd::FileDialog::new().add_filter("문서·엑셀", &KINDS).add_filter("모든 파일", &["*"]).pick_files()
}

pub fn pick_file() -> Option<PathBuf> {
    rfd::FileDialog::new().add_filter("문서·엑셀", &KINDS).add_filter("모든 파일", &["*"]).pick_file()
}

/// The 문서 합치기 window; Some(true) for 합치기, Some(false) for 취소.
pub fn show(ctx: &egui::Context, dlg: &mut MergeDlg) -> Option<bool> {
    let mut done = None;
    ttukttak_ui::dialog::show(ctx, "merge", 520.0, |ui| {
        ttukttak_ui::dialog::title(ui, "문서 합치기");
        ttukttak_ui::dialog::message(ui, "고른 차례대로 이어 붙여 새 문서로 만듭니다. 파일마다 새 쪽에서 시작합니다.\nhwp · hwpx · docx · xlsx · csv (엑셀은 시트마다, csv는 표 하나로). 창에 끌어다 놓아도 됩니다.");
        ui.add_space(theme::space::L);
        let width = ui.available_width();
        egui::Frame::new().fill(theme::PANEL_DARK).corner_radius(theme::radius::CARD).inner_margin(4.0).show(ui, |ui| {
            ui.set_width(width - 8.0);
            egui::ScrollArea::vertical().max_height(260.0).min_scrolled_height(180.0).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if dlg.files.is_empty() {
                    ttukttak_ui::text::empty(ui, "아직 고른 파일이 없습니다. '파일 더하기'를 누르세요");
                }
                for (i, f) in dlg.files.iter().enumerate() {
                    let (rect, resp) = ttukttak_ui::controls::list_row(ui, ui.available_width(), theme::height::ROW, dlg.picked == Some(i));
                    let p = ui.painter();
                    let name = f.file_name().map_or_else(|| f.display().to_string(), |n| n.to_string_lossy().into_owned());
                    ttukttak_ui::controls::row_text(p, rect, ttukttak_ui::controls::ROW_INSET, &format!("{}", i + 1), theme::TEXT_DIM);
                    ttukttak_ui::controls::row_text(p, rect, 36.0, &name, theme::TEXT);
                    if resp.clicked() {
                        dlg.picked = Some(i);
                    }
                    resp.on_hover_text(f.display().to_string());
                }
            });
        });
        ui.add_space(theme::space::S);
        ui.horizontal(|ui| {
            if ui.add(ttukttak_ui::dialog::button("파일 더하기…")).clicked()
                && let Some(files) = pick_files()
            {
                dlg.add(files);
            }
            let some = dlg.picked.is_some_and(|i| i < dlg.files.len());
            let i = dlg.picked.unwrap_or(0);
            if ui.add_enabled(some && i > 0, ttukttak_ui::dialog::button("위로")).clicked() {
                dlg.shift(-1);
            }
            if ui.add_enabled(some && i + 1 < dlg.files.len(), ttukttak_ui::dialog::button("아래로")).clicked() {
                dlg.shift(1);
            }
            if ui.add_enabled(some, ttukttak_ui::dialog::button("빼기")).clicked() {
                dlg.remove();
            }
        });
        ttukttak_ui::dialog::buttons(ui, |ui| {
            if ui.add(ttukttak_ui::dialog::button("취소")).clicked() {
                done = Some(false);
            }
            if ui.add_enabled(dlg.files.len() >= 2, ttukttak_ui::dialog::primary("합치기")).clicked() {
                done = Some(true);
            }
            if dlg.files.len() < 2 {
                ui.label(RichText::new("두 개 이상 고르세요").size(theme::size::SMALL).color(theme::TEXT_DIM));
            }
        });
    });
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        done = Some(false);
    }
    done
}
