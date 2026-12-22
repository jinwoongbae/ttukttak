//! Cells picked as a block (dragging from one cell into another, as in
//! 한글's F5 block and Word's cell selection), and what goes on them all at
//! once: letters and paragraphs, fills, lines, up-and-down alignment,
//! clearing, copying as rows and columns, sizes.

use super::*;

/// The cells picked: the table's block path and the corners the drag went
/// from and to (cell indices). The block is the box both corners span,
/// grown over merged cells that stick out of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellPick {
    pub table: Vec<usize>,
    pub from: usize,
    pub to: usize,
}

/// Which lines of the picked cells a 테두리 choice draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lines {
    /// Every line, inside and around.
    All,
    /// Only around the block.
    Outer,
    /// Only between the cells inside.
    Inner,
    /// None at all (around and inside).
    None,
}

impl Editor {
    /// Runs `f` (a change of the picked cells' look), keeping them picked.
    pub(super) fn keeping_pick(&mut self, f: fn(&mut Editor)) {
        let pick = self.cells.clone();
        f(self);
        self.cells = pick;
    }

    /// Picks the cells from `from` to `to` of the table at `table`; the
    /// caret goes into `to`.
    pub fn pick_cells(&mut self, table: Vec<usize>, from: usize, to: usize) {
        let Some(t) = self.table_mut(&table) else { return };
        if from >= t.cells.len() || to >= t.cells.len() {
            return;
        }
        let mut cp = table.clone();
        cp.extend([to, 0]);
        self.anchor = None;
        self.caret = Pos { path: ParaPath(cp), off: 0 };
        self.typing = false;
        self.clamp();
        self.cells = Some(CellPick { table, from, to });
    }

    /// 표 전체 선택: every cell of the caret's table.
    pub fn pick_table(&mut self) {
        let Some((tp, _)) = self.table_here() else { return };
        let n = self.table_mut(&tp).map_or(0, |t| t.cells.len());
        if n > 0 {
            self.pick_cells(tp, 0, n - 1);
        }
    }

    /// The table and box (rows r0..r1, columns c0..c1) of the picked cells,
    /// if the pick still fits the document.
    pub fn picked(&self) -> Option<(Vec<usize>, [usize; 4])> {
        let pick = self.cells.as_ref()?;
        let (last, parent) = pick.table.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        let (a, b) = (t.cells.get(pick.from)?, t.cells.get(pick.to)?);
        Some((pick.table.clone(), grown(t, [a.row.min(b.row), a.col.min(b.col), (a.row + a.rows).max(b.row + b.rows), (a.col + a.cols).max(b.col + b.cols)])))
    }

    /// The picked cells, or the caret's cell when none are picked.
    fn cells_here(&self) -> Option<(Vec<usize>, Vec<usize>, [usize; 4])> {
        if let Some((tp, [r0, c0, r1, c1])) = self.picked() {
            let (last, parent) = tp.split_last()?;
            let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
            let inside = (0..t.cells.len()).filter(|&i| inside(&t.cells[i], [r0, c0, r1, c1])).collect();
            return Some((tp, inside, [r0, c0, r1, c1]));
        }
        let (tp, ci) = self.table_here()?;
        let (last, parent) = tp.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        let c = t.cells.get(ci)?;
        Some((tp, vec![ci], [c.row, c.col, c.row + c.rows, c.col + c.cols]))
    }

    /// Every paragraph in the picked cells (in tables inside them too).
    pub(super) fn picked_paras(&mut self) -> Option<Vec<ParaPath>> {
        let (tp, cells, _) = self.cells_here().filter(|_| self.cells.is_some())?;
        self.refresh_order();
        let d = tp.len();
        Some(self.order.iter().filter(|p| p.0.len() > d + 1 && p.0[..d] == tp[..] && cells.contains(&p.0[d])).cloned().collect())
    }

    /// The picked cells' text as rows of tab-separated cells (what Excel and
    /// Word paste as a table).
    pub(super) fn picked_text(&self) -> Option<String> {
        let (tp, cells, [r0, c0, r1, c1]) = self.cells_here().filter(|_| self.cells.is_some())?;
        let (last, parent) = tp.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        let mut out = String::new();
        for r in r0..r1 {
            let row: Vec<String> = (c0..c1)
                .map(|c| {
                    cells
                        .iter()
                        .map(|&i| &t.cells[i])
                        .find(|x| x.row == r && x.col == c)
                        .map(|x| {
                            let text: Vec<String> = x.blocks.iter().filter_map(|b| if let Block::Para(p) = b { Some(p.plain_text().replace('\u{FFFC}', "")) } else { None }).collect();
                            let text = text.join(" ").replace(['\t', '\n'], " ");
                            text.trim().to_string()
                        })
                        .unwrap_or_default()
                })
                .collect();
            out.push_str(&row.join("\t"));
            if r + 1 < r1 {
                out.push('\n');
            }
        }
        Some(out)
    }

    /// Empties the picked cells (Delete, Backspace, 잘라내기); each keeps its
    /// first paragraph's look.
    pub(super) fn clear_picked(&mut self) -> bool {
        let Some((tp, cells, _)) = self.cells_here().filter(|_| self.cells.is_some()) else { return false };
        self.begin(false);
        let Some(t) = self.table_mut(&tp) else { return false };
        for &i in &cells {
            let c = &mut t.cells[i];
            let ps = c.blocks.iter().find_map(|b| if let Block::Para(p) = b { Some(p.ps) } else { None }).unwrap_or(0);
            c.blocks = vec![Block::Para(Para::new(ps))];
        }
        self.changed();
        self.refresh_order();
        self.clamp();
        true
    }

    /// Changes the look of the picked cells (or the caret's cell): `f`
    /// gets each one's lines and fill, up-and-down alignment, and which
    /// sides of it are on the block's edge (top, bottom, left, right). One
    /// undo step; the pick stays.
    fn change_cells(&mut self, f: &dyn Fn(&mut BorderFill, &mut VAlign, [bool; 4])) {
        let Some((tp, cells, [r0, c0, r1, c1])) = self.cells_here() else { return };
        self.begin(false);
        let Some(t) = table_in(&mut self.doc, &tp) else { return };
        let looks: Vec<(usize, usize, VAlign, [bool; 4])> = cells.iter().map(|&i| {
            let c = &t.cells[i];
            (i, c.bf, c.valign, [c.row == r0, c.row + c.rows == r1, c.col == c0, c.col + c.cols == c1])
        }).collect();
        let mut out = Vec::new();
        for (i, bf, mut v, edges) in looks {
            let mut b = self.doc.border_fills.get(bf).cloned().unwrap_or_default();
            f(&mut b, &mut v, edges);
            out.push((i, intern(&mut self.doc.border_fills, b), v));
        }
        if let Some(t) = table_in(&mut self.doc, &tp) {
            for (i, bf, v) in out {
                t.cells[i].bf = bf;
                t.cells[i].valign = v;
            }
        }
        self.keeping_pick(Self::changed);
    }

    /// 칸 배경: the picked cells' fill (`None`: no fill).
    pub fn fill_cells(&mut self, fill: Option<Color>) {
        self.change_cells(&|b, _, _| b.fill = fill);
    }

    /// Up-and-down alignment of the picked cells' content.
    pub fn valign_cells(&mut self, v: VAlign) {
        self.change_cells(&|_, va, _| *va = v);
    }

    /// The vertical alignment shown for the caret's cell.
    pub fn valign_here(&self) -> Option<VAlign> {
        let (tp, cells, _) = self.cells_here()?;
        let (last, parent) = tp.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        Some(t.cells.get(*cells.first()?)?.valign)
    }

    /// 테두리: draws (or takes away) the chosen lines of the picked cells
    /// as `line`. Cells just outside the block share its edge, so their side
    /// of it goes the same way (or the old line would still show).
    pub fn line_cells(&mut self, which: Lines, line: Border) {
        let none = Border::default();
        self.change_cells(&|b, _, [top, bottom, left, right]| {
            let pick = |edge: bool| match which {
                Lines::All => Some(line),
                Lines::None => Some(none),
                Lines::Outer => edge.then_some(line),
                Lines::Inner => (!edge).then_some(line),
            };
            for (side, edge) in [(&mut b.top, top), (&mut b.bottom, bottom), (&mut b.left, left), (&mut b.right, right)] {
                if let Some(l) = pick(edge) {
                    *side = l;
                }
            }
        });
        if matches!(which, Lines::Inner) {
            return;
        }
        // The neighbours across the block's edge.
        let Some((tp, _, [r0, c0, r1, c1])) = self.cells_here() else { return };
        let Some(t) = table_in(&mut self.doc, &tp) else { return };
        let mut fix: Vec<(usize, usize, usize)> = Vec::new(); // (cell, bf, side 0..4)
        for (i, c) in t.cells.iter().enumerate() {
            let across_cols = c.col < c1 && c.col + c.cols > c0;
            let across_rows = c.row < r1 && c.row + c.rows > r0;
            if across_cols && c.row + c.rows == r0 {
                fix.push((i, c.bf, 1));
            }
            if across_cols && c.row == r1 {
                fix.push((i, c.bf, 0));
            }
            if across_rows && c.col + c.cols == c0 {
                fix.push((i, c.bf, 3));
            }
            if across_rows && c.col == c1 {
                fix.push((i, c.bf, 2));
            }
        }
        let l = if which == Lines::None { none } else { line };
        let mut out = Vec::new();
        for (i, bf, side) in fix {
            let mut b = self.doc.border_fills.get(bf).cloned().unwrap_or_default();
            *[&mut b.top, &mut b.bottom, &mut b.left, &mut b.right][side] = l;
            out.push((i, intern(&mut self.doc.border_fills, b)));
        }
        if let Some(t) = table_in(&mut self.doc, &tp) {
            for (i, bf) in out {
                t.cells[i].bf = bf;
            }
        }
        self.keeping_pick(Self::changed);
    }

    /// Starts changing a table's sizes by dragging its lines: one undo step
    /// for the whole drag.
    pub fn begin_resize(&mut self) {
        self.begin(false);
    }

    /// Sets a table's column widths and row heights while its lines are
    /// dragged (after [`Editor::begin_resize`]).
    pub fn resize_table(&mut self, table: &[usize], cols: Vec<f32>, rows: Vec<f32>) {
        if let Some(t) = table_in(&mut self.doc, table)
            && t.col_widths.len() == cols.len()
            && t.row_heights.len() == rows.len()
        {
            t.col_widths = cols;
            t.row_heights = rows;
            self.changed();
        }
    }

    /// A table's column widths and row heights.
    pub fn table_sizes(&self, table: &[usize]) -> Option<(Vec<f32>, Vec<f32>)> {
        let (last, parent) = table.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        Some((t.col_widths.clone(), t.row_heights.clone()))
    }

    /// 글 배치: text beside the caret's table on the other side of `side`
    /// (Left or Right), or `None` for the table across with text above and
    /// below. A table too wide to leave room is made half as wide as the
    /// text; a paragraph is put after it if none is there to write in.
    pub fn wrap_table(&mut self, side: Option<Align>) {
        let Some((tp, _)) = self.table_here() else { return };
        // Room: the page's text width for a table in the body.
        let room = (tp.len() == 2).then(|| self.doc.sections.get(tp[0]).map(|s| s.page.text_width())).flatten();
        self.begin(false);
        let Some(t) = table_in(&mut self.doc, &tp) else { return };
        match side {
            None => t.wrap = false,
            Some(side) => {
                t.wrap = true;
                t.align = side;
                if let Some(w) = room
                    && t.width() + WRAP_GAP + 60.0 > w
                {
                    let k = w * 0.5 / t.width().max(1.0);
                    for c in &mut t.col_widths {
                        *c *= k;
                    }
                }
                let gap = if side == Align::Right { 0 } else { 1 };
                t.out_margin[gap] = t.out_margin[gap].max(WRAP_GAP);
            }
        }
        // Something to write beside it.
        let (last, parent) = tp.split_last().unwrap();
        if let Some(blocks) = self.doc.blocks_at_mut(parent)
            && !matches!(blocks.get(last + 1), Some(Block::Para(_)))
        {
            blocks.insert(last + 1, Block::Para(Para::new(0)));
        }
        self.changed();
        self.refresh_order();
        self.clamp();
    }

    /// The caret's table's 글 배치: `Some(side)` with text beside it.
    pub fn table_wrap_here(&self) -> Option<Option<Align>> {
        let (tp, _) = self.table_here()?;
        let (last, parent) = tp.split_last()?;
        let Some(Block::Table(t)) = self.doc.blocks_at(parent)?.get(*last) else { return None };
        Some(t.wrap.then_some(if t.align == Align::Right { Align::Right } else { Align::Left }))
    }

    /// Whether `p` is in what is picked (cells) or selected (text): a
    /// right-click there keeps it, as in Word.
    pub fn holds(&mut self, p: &Pos) -> bool {
        if self.cells.is_some() {
            let Some((tp, b)) = self.picked() else { return false };
            let path = &p.path.0;
            if path.len() < tp.len() + 2 || path[..tp.len()] != tp[..] {
                return false;
            }
            let Some(t) = table_in(&mut self.doc, &tp) else { return false };
            return t.cells.get(path[tp.len()]).is_some_and(|c| inside(c, b));
        }
        let Some((a, z)) = self.selection() else { return false };
        let k = self.key(p);
        self.key(&a) <= k && k <= self.key(&z)
    }

    /// The rows and columns the picked cells span (or the caret's cell's).
    pub(super) fn picked_box(&self) -> Option<(Vec<usize>, [usize; 4])> {
        self.cells_here().map(|(tp, _, b)| (tp, b))
    }
}

/// The table at a block path.
fn table_in<'a>(doc: &'a mut Document, tp: &[usize]) -> Option<&'a mut Table> {
    let (last, parent) = tp.split_last()?;
    match doc.blocks_at_mut(parent)?.get_mut(*last)? {
        Block::Table(t) => Some(t),
        _ => None,
    }
}

/// Whether a cell lies within a box (rows r0..r1, columns c0..c1).
fn inside(c: &Cell, [r0, c0, r1, c1]: [usize; 4]) -> bool {
    c.row >= r0 && c.row + c.rows <= r1 && c.col >= c0 && c.col + c.cols <= c1
}

/// A box grown until no merged cell sticks out of it.
pub(super) fn grown(t: &Table, [mut r0, mut c0, mut r1, mut c1]: [usize; 4]) -> [usize; 4] {
    loop {
        let mut grew = false;
        for c in &t.cells {
            let touches = c.row < r1 && c.row + c.rows > r0 && c.col < c1 && c.col + c.cols > c0;
            if touches && (c.row < r0 || c.col < c0 || c.row + c.rows > r1 || c.col + c.cols > c1) {
                r0 = r0.min(c.row);
                c0 = c0.min(c.col);
                r1 = r1.max(c.row + c.rows);
                c1 = c1.max(c.col + c.cols);
                grew = true;
            }
        }
        if !grew {
            return [r0, c0, r1, c1];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3×3 table with "r,c" in each cell; the table is block 1.
    fn table() -> Editor {
        let mut e = Editor::new(Document::blank());
        e.insert_table(3, 3);
        for r in 0..3 {
            for c in 0..3 {
                e.insert(&format!("{r}{c}"));
                if (r, c) != (2, 2) {
                    e.next_cell(false);
                }
            }
        }
        e
    }

    fn t(e: &Editor) -> &Table {
        match &e.doc.sections[0].blocks[1] {
            Block::Table(t) => t,
            _ => panic!(),
        }
    }

    #[test]
    fn picked_cells_take_looks_copy_and_clear_together() {
        let mut e = table();
        // Cells 0,0 .. 1,1: a 2×2 block.
        e.pick_cells(vec![0, 1], 0, 4);
        assert_eq!(e.picked().unwrap().1, [0, 0, 2, 2]);
        assert_eq!(e.selected_text(), "00\t01\n10\t11");
        e.restyle(&|s| s.bold = true);
        assert!(e.cells.is_some(), "the pick stays after a change of look");
        let bold = |e: &Editor, i: usize| match &t(e).cells[i].blocks[0] {
            Block::Para(p) => e.doc.char_styles[p.runs[0].cs].bold,
            _ => false,
        };
        assert!(bold(&e, 0) && bold(&e, 4) && !bold(&e, 2) && !bold(&e, 8));
        e.fill_cells(Some(Color(255, 255, 0)));
        let fill = |e: &Editor, i: usize| e.doc.border_fills[t(e).cells[i].bf].fill;
        assert_eq!((fill(&e, 1), fill(&e, 2)), (Some(Color(255, 255, 0)), None));
        // Lines only around: inside none … and the cell to the right loses its left too.
        e.line_cells(Lines::None, Border::default());
        let bf = |e: &Editor, i: usize| e.doc.border_fills[t(e).cells[i].bf].clone();
        assert!(!bf(&e, 0).right.visible() && !bf(&e, 2).left.visible() && bf(&e, 2).right.visible());
        e.line_cells(Lines::Outer, Border::solid(1.0));
        assert!(bf(&e, 0).top.width == 1.0 && !bf(&e, 0).right.visible() && bf(&e, 1).right.width == 1.0 && bf(&e, 2).left.width == 1.0);
        e.valign_cells(VAlign::Bottom);
        assert_eq!((t(&e).cells[3].valign, t(&e).cells[5].valign), (VAlign::Bottom, VAlign::Center));
        // Delete empties the cells; one undo brings the text back.
        e.delete();
        assert_eq!(e.doc.plain_text().matches("00").count(), 0);
        assert!(e.doc.plain_text().contains("22"));
        e.undo();
        assert!(e.doc.plain_text().contains("00"));
    }

    /// 글 배치: a full-width table made half as wide and put on the right;
    /// text after it goes beside it on the page; hwpx and docx keep it.
    #[test]
    fn text_beside_a_table_is_laid_out_and_kept() {
        let mut e = table();
        let full = t(&e).width();
        e.wrap_table(Some(Align::Right));
        assert!(t(&e).wrap && t(&e).align == Align::Right && t(&e).width() < full * 0.6);
        // The paragraph after it: beside it, left of it.
        e.set_caret(Pos { path: ParaPath(vec![0, 2]), off: 0 }, false);
        e.insert("옆 글");
        let mut fonts = crate::shared::lib::fonts::FontDb::system();
        let l = crate::entities::document::layout::Layouter::run(&e.doc, &mut fonts);
        let beside = l.lines.iter().find(|l| l.path == ParaPath(vec![0, 2])).unwrap();
        let cell = l.cells.iter().find(|c| c.cell == 0).unwrap();
        assert!(beside.right <= cell.x && (beside.y - cell.y).abs() < 1.0, "{:?} {:?}", (beside.left, beside.right, beside.y), (cell.x, cell.y));
        let bytes = crate::entities::document::api::hwpx_write::write(&e.doc).unwrap();
        let back = crate::entities::document::api::hwpx::read(&bytes).unwrap();
        let tb = back.sections[0].blocks.iter().find_map(|b| if let Block::Table(t) = b { Some(t) } else { None }).unwrap();
        assert!(tb.wrap && tb.align == Align::Right, "hwpx");
        let bytes = crate::entities::document::api::docx::write(&e.doc).unwrap();
        let back = crate::entities::document::api::docx::read(&bytes).unwrap();
        let tb = back.sections[0].blocks.iter().find_map(|b| if let Block::Table(t) = b { Some(t) } else { None }).unwrap();
        assert!(tb.wrap && tb.align == Align::Right, "docx");
        // Back to across.
        e.set_caret(Pos { path: ParaPath(vec![0, 1, 0, 0]), off: 0 }, false);
        e.wrap_table(None);
        assert!(!t(&e).wrap);
    }

    #[test]
    fn picked_rows_and_columns_go_together_and_merge() {
        let mut e = table();
        e.pick_cells(vec![0, 1], 1, 4);
        e.delete_col();
        assert_eq!(t(&e).col_widths.len(), 2);
        assert!(!e.doc.plain_text().contains("01") && !e.doc.plain_text().contains("11"));
        let mut e = table();
        e.pick_cells(vec![0, 1], 3, 8);
        e.delete_row();
        assert_eq!(t(&e).rows(), 1);
        let mut e = table();
        e.pick_cells(vec![0, 1], 8, 4);
        assert!(e.merge_cells());
        let c = t(&e).cells.iter().find(|c| c.row == 1 && c.col == 1).unwrap();
        assert_eq!((c.rows, c.cols), (2, 2));
        // The whole table.
        let mut e = table();
        e.pick_table();
        assert_eq!(e.picked().unwrap().1, [0, 0, 3, 3]);
        // Moving the caret lets the pick go.
        e.left(false);
        assert!(e.cells.is_none());
    }
}
