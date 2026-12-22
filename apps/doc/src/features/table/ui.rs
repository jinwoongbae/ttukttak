//! 표: the menu under the 표 button — make a table by picking its size on a
//! grid (or typing it). Changing a table is the 표 group of the toolbar,
//! shown while the caret is in one.

use eframe::egui::{self, Color32, Rect, Sense, Stroke};

use crate::entities::editor::Editor;
use crate::shared::ui::theme;
use ttukttak_ui::widgets::{button, number};

/// The menu's state: the size typed for a table bigger than the grid.
pub struct TableMenu {
    size: (usize, usize),
}

impl Default for TableMenu {
    fn default() -> Self {
        TableMenu { size: (3, 3) }
    }
}

impl TableMenu {
    /// The menu's contents (inside its popup); true when a table was made.
    pub fn menu(&mut self, ui: &mut egui::Ui, ed: &mut Editor) -> bool {
        let width = COLS as f32 * CELL;
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 6.0;
        ttukttak_ui::text::caption(ui, "표 만들기");
        // Hover a size on the grid, click to make it.
        let mut made = false;
        if let Some((r, c)) = size_grid(ui, width) {
            ed.insert_table(r, c);
            made = true;
            ui.close();
        }
        // Bigger than the grid: type the size.
        made |= self.typed_size(ui, ed);
        made
    }

    /// Rows × columns typed in, and 만들기; true when made.
    fn typed_size(&mut self, ui: &mut egui::Ui, ed: &mut Editor) -> bool {
        let mut made = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add(number(&mut self.size.0).range(1..=200).unit(" 줄").width(58.0));
            ui.label(egui::RichText::new("×").color(theme::TEXT_DIM));
            ui.add(number(&mut self.size.1).range(1..=60).unit(" 칸").width(58.0));
            let w = ui.available_width();
            if ui.add_sized([w, 26.0], button(egui::RichText::new("만들기").color(Color32::WHITE)).fill(theme::ACCENT_DIM).stroke(Stroke::new(1.0, theme::ACCENT))).clicked() {
                ed.insert_table(self.size.0, self.size.1);
                made = true;
                ui.close();
            }
        });
        made
    }
}

/// The grid's cell size and how many rows and columns it offers.
const CELL: f32 = 22.0;
const ROWS: usize = 8;
const COLS: usize = 10;

/// The size grid: the cells under the mouse light up; the size clicked.
fn size_grid(ui: &mut egui::Ui, width: f32) -> Option<(usize, usize)> {
    let (rows, cols) = (ROWS, COLS);
    let (rect, gr) = ui.allocate_exact_size(egui::vec2(width, rows as f32 * CELL), Sense::click());
    let hover = gr.hover_pos().map(|p| ((((p.y - rect.top()) / CELL) as usize + 1).min(rows), (((p.x - rect.left()) / CELL) as usize + 1).min(cols)));
    let p = ui.painter();
    for r in 0..rows {
        for c in 0..cols {
            let cr = Rect::from_min_size(rect.min + egui::vec2(c as f32 * CELL, r as f32 * CELL), egui::vec2(CELL, CELL)).shrink(2.0);
            let on = hover.is_some_and(|(hr, hc)| r < hr && c < hc);
            p.rect_filled(cr, 3.0, if on { theme::ACCENT_DIM } else { theme::WIDGET });
            p.rect_stroke(cr, 3.0, Stroke::new(1.0, if on { theme::ACCENT } else { theme::HOVER_STRONG }), egui::StrokeKind::Inside);
        }
    }
    let label = match hover {
        Some((hr, hc)) => format!("{hr} 줄 × {hc} 칸"),
        None => "칸 위에 마우스를 올려 크기 고르기".into(),
    };
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(label).size(13.0).color(if hover.is_some() { Color32::WHITE } else { theme::TEXT_DIM }));
    });
    if gr.clicked() { hover } else { None }
}
