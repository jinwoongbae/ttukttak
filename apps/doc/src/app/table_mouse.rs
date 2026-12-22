//! The mouse on tables: picking cells as a block by dragging from one cell
//! into another (or Shift+click), lighting the picked cells, and dragging a
//! table's lines to make columns wider or rows taller.

use super::*;
use crate::entities::document::layout::CellBox;

/// A table line being dragged.
pub(super) struct TableDrag {
    table: Vec<usize>,
    /// A column line (else a row line) …
    col: bool,
    /// … the one after column (row) `k - 1`.
    k: usize,
    /// Where the drag started, on screen.
    origin: Pos2,
    cols: Vec<f32>,
    rows: Vec<f32>,
    /// The row's height as shown (it may be taller than set, for its text).
    shown: f32,
    /// The line has moved (and an undo step was begun for it).
    moved: bool,
}

/// How near (on screen) the pointer must be to a table line to take it.
const GRAB: f32 = 4.0;

impl App {
    /// The table line under a point of page `pi` (page units): the table,
    /// a column line or not, its number, and for a row line the row's height
    /// as shown. Lines of tables inside cells come first.
    fn table_line_at(&self, pi: usize, x: f32, y: f32, s: f32) -> Option<(Vec<usize>, bool, usize, f32)> {
        let tol = GRAB / s;
        let mut best: Option<(&CellBox, bool)> = None;
        for c in self.layout.cells.iter().filter(|c| c.page == pi) {
            let on_right = (x - (c.x + c.w)).abs() <= tol && y >= c.y - tol && y <= c.y + c.h + tol;
            let on_bottom = (y - (c.y + c.h)).abs() <= tol && x >= c.x - tol && x <= c.x + c.w + tol;
            for (hit, col) in [(on_right, true), (on_bottom, false)] {
                if hit && best.is_none_or(|(b, _)| c.table.len() > b.table.len()) {
                    best = Some((c, col));
                }
            }
        }
        let (c, col) = best?;
        Some((c.table.clone(), col, if col { c.col + c.cols } else { c.row + c.rows }, c.h))
    }

    /// The page under a screen point and the point in that page's units.
    fn page_point(&self, pos: Pos2, s: f32) -> Option<(usize, f32, f32)> {
        let (pi, pr) = self.page_rects.iter().enumerate().min_by(|a, b| dist(a.1, pos).total_cmp(&dist(b.1, pos)))?;
        Some((pi, (pos.x - pr.left()) / s, (pos.y - pr.top()) / s))
    }

    /// Dragging table lines; true while the mouse is busy with one (the
    /// text under it is then left alone).
    pub(super) fn table_lines(&mut self, ui: &mut egui::Ui, resp: &egui::Response, s: f32) -> bool {
        if let Some(d) = &mut self.table_drag {
            ui.ctx().set_cursor_icon(if d.col { egui::CursorIcon::ResizeColumn } else { egui::CursorIcon::ResizeRow });
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                let delta = if d.col { pos.x - d.origin.x } else { pos.y - d.origin.y } / s;
                if delta != 0.0 && !d.moved {
                    d.moved = true;
                    self.ed.begin_resize();
                }
                let (mut cols, mut rows) = (d.cols.clone(), d.rows.clone());
                const NARROWEST: f32 = 8.0;
                if d.col {
                    let a = d.k - 1;
                    if d.k < cols.len() {
                        // The line between two columns: one gives what the other takes.
                        let both = d.cols[a] + d.cols[d.k];
                        cols[a] = (d.cols[a] + delta).clamp(NARROWEST, both - NARROWEST);
                        cols[d.k] = both - cols[a];
                    } else {
                        cols[a] = (d.cols[a] + delta).max(NARROWEST);
                    }
                } else {
                    rows[d.k - 1] = (d.shown + delta).max(6.0);
                }
                let table = d.table.clone();
                if d.moved {
                    self.ed.resize_table(&table, cols, rows);
                }
            }
            if !ui.input(|i| i.pointer.primary_down()) && self.table_drag.take().is_some_and(|d| d.moved) {
                self.after_edit();
            }
            return true;
        }
        // Over a line: the cursor says it can be dragged; a press there takes it.
        let Some(pos) = resp.hover_pos() else { return false };
        let Some((pi, x, y)) = self.page_point(pos, s) else { return false };
        let Some((table, col, k, shown)) = self.table_line_at(pi, x, y, s) else { return false };
        ui.ctx().set_cursor_icon(if col { egui::CursorIcon::ResizeColumn } else { egui::CursorIcon::ResizeRow });
        if ui.input(|i| i.pointer.primary_pressed())
            && let Some((cols, rows)) = self.ed.table_sizes(&table)
            && k >= 1
            && k <= if col { cols.len() } else { rows.len() }
        {
            self.table_drag = Some(TableDrag { table, col, k, origin: pos, cols, rows, shown, moved: false });
            return true;
        }
        false
    }

    /// Picking cells: a drag from one cell into another of the same table
    /// (or Shift+click from the caret's cell) picks the block between them.
    /// True when cells are picked.
    pub(super) fn pick_cells(&mut self, ui: &egui::Ui, resp: &egui::Response, s: f32) -> bool {
        let shift = ui.input(|i| i.modifiers.shift);
        let Some(pos) = resp.interact_pointer_pos() else { return false };
        let Some((pi, x, y)) = self.page_point(pos, s) else { return false };
        // Where the drag began (or, with Shift, where the caret is).
        let from: Option<(Vec<usize>, usize)> = if resp.dragged() && !shift {
            let o = ui.input(|i| i.pointer.press_origin());
            o.and_then(|o| self.page_point(o, s)).and_then(|(opi, ox, oy)| self.layout.cell_at(opi, ox, oy).map(|c| (c.table.clone(), c.cell)))
        } else if shift && (resp.clicked() || resp.dragged()) {
            let p = &self.ed.caret.path.0;
            (p.len() >= 4).then(|| (p[..p.len() - 2].to_vec(), p[p.len() - 2]))
        } else {
            None
        };
        let Some((table, a)) = from else { return false };
        // The cell of that same table under the pointer now.
        let Some(b) = self.layout.cells.iter().find(|c| c.page == pi && c.table == table && c.contains(x, y)).map(|c| c.cell) else {
            return self.ed.cells.is_some();
        };
        if a == b && !shift {
            // Back in the cell it started from: text is selected again.
            self.ed.cells = None;
            return false;
        }
        self.ed.pick_cells(table, a, b);
        true
    }

    /// Lights the picked cells; true when there are any (then no text
    /// selection is shown).
    pub(super) fn paint_picked(&self, painter: &egui::Painter, s: f32) -> bool {
        let Some((table, [r0, c0, r1, c1])) = self.ed.picked() else { return false };
        for c in self.layout.cells.iter().filter(|c| c.table == table && c.row >= r0 && c.row + c.rows <= r1 && c.col >= c0 && c.col + c.cols <= c1) {
            let Some(pr) = self.page_rects.get(c.page) else { continue };
            let r = Rect::from_min_size(pr.min + Vec2::new(c.x * s, c.y * s), Vec2::new(c.w * s, c.h * s));
            painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(60, 120, 230, 70));
        }
        true
    }
}
