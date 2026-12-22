//! Merging and splitting table cells, and rows taken from another file.

use super::*;

/// What 파일에서 줄 이어 붙이기 did.
#[derive(Debug, PartialEq)]
pub struct Appended {
    /// Rows added under the table.
    pub rows: usize,
    /// The file's rows started with a header like the table's own, left out.
    pub header_skipped: bool,
    /// Columns with text that the table has no room for, left out.
    pub cols_dropped: usize,
}

/// A table's text row by row: a merged cell's at its first place, blanks
/// in the rest of it; a cell's paragraphs one per line.
fn table_text(t: &Table) -> Vec<Vec<String>> {
    let cols = t.col_widths.len();
    let mut g = vec![vec![String::new(); cols]; t.rows()];
    for c in &t.cells {
        if let Some(at) = g.get_mut(c.row).and_then(|r| r.get_mut(c.col)) {
            *at = c.blocks.iter().filter_map(|b| if let Block::Para(p) = b { Some(p.plain_text()) } else { None }).collect::<Vec<_>>().join("\n");
        }
    }
    g
}

/// A document's first table (an Excel sheet or a CSV file opens as one).
fn first_table(d: &Document) -> Option<&Table> {
    d.sections.iter().flat_map(|s| &s.blocks).find_map(|b| if let Block::Table(t) = b { Some(t) } else { None })
}

impl Editor {
    /// 파일에서 줄 이어 붙이기: the rows of `src`'s first table go under the
    /// caret's table, column by column, each cell looking like the one
    /// above it in the table's last row (its lines, fill, letters and
    /// alignment), so a month's sheet goes on under the last. Rows before a
    /// header like the table's (its first full row), that header and empty
    /// rows are left out. `None`: the caret is in no table, or `src` has none.
    pub fn append_rows_from(&mut self, src: &Document) -> Option<Appended> {
        let (tp, _) = self.table_here()?;
        let from = first_table(src)?;
        let mut rows = table_text(from);
        // The table's header: its first row with something in every column
        // (a sheet's title and notes above it are not), else its first row.
        let head: Vec<String> = {
            let t = self.table_mut(&tp)?;
            let text = table_text(t);
            text.iter().find(|r| r.iter().all(|x| !x.trim().is_empty())).or(text.first()).cloned().unwrap_or_default()
        };
        let cols = head.len();
        // The file's own header (and what is above it, as a title): out.
        let norm = |r: &[String]| r.iter().take(cols).map(|x| x.split_whitespace().collect::<String>()).collect::<Vec<_>>();
        let header_at = (head.iter().any(|h| !h.trim().is_empty()))
            .then(|| rows.iter().position(|r| norm(r) == norm(&head)))
            .flatten();
        if let Some(i) = header_at {
            rows.drain(..=i);
        }
        rows.retain(|r| r.iter().any(|x| !x.trim().is_empty()));
        let cols_dropped = (cols..rows.iter().map(Vec::len).max().unwrap_or(0)).filter(|&c| rows.iter().any(|r| r.get(c).is_some_and(|x| !x.trim().is_empty()))).count();
        if rows.is_empty() {
            return Some(Appended { rows: 0, header_skipped: header_at.is_some(), cols_dropped });
        }
        self.begin(false);
        let ps = self.para_style_here();
        let t = self.table_mut(&tp)?;
        // The look of the last plain row (no merged cell: not a title or a
        // total across), or else of the last row.
        let plain = |r: usize| (0..cols).all(|c| t.cell_at(r, c).is_some_and(|i| t.cells[i].rows == 1 && t.cells[i].cols == 1));
        let like_row = (0..t.rows()).rev().find(|&r| plain(r)).unwrap_or(t.rows().saturating_sub(1));
        let h = t.row_heights.get(like_row).copied().unwrap_or(20.0);
        let looks: Vec<Cell> = (0..cols).map(|c| t.cell_at(like_row, c).map(|i| t.cells[i].clone())).collect::<Option<_>>()?;
        for texts in &rows {
            let r = t.rows();
            for (c, like) in looks.iter().enumerate() {
                let mut cell = blank_like(like, (r, c), ps);
                let text = texts.get(c).map(String::as_str).unwrap_or("");
                if let Some(Block::Para(p)) = cell.blocks.first().cloned() {
                    let cs = p.runs.first().map(|r| r.cs);
                    cell.blocks = text
                        .split('\n')
                        .map(|line| {
                            let mut q = p.clone();
                            q.insert_text(0, line, cs.unwrap_or(0));
                            Block::Para(q)
                        })
                        .collect();
                }
                t.cells.push(cell);
            }
            t.row_heights.push(h);
        }
        self.sort_cells(&tp);
        self.changed();
        self.refresh_order();
        self.clamp();
        Some(Appended { rows: rows.len(), header_skipped: header_at.is_some(), cols_dropped })
    }

    /// The table both ends of the selection are in, with their cell indices.
    fn selected_cells(&self) -> Option<(Vec<usize>, usize, usize)> {
        if let Some(p) = &self.cells
            && self.picked().is_some()
        {
            return Some((p.table.clone(), p.from, p.to));
        }
        let (tp, cb) = self.table_here()?;
        let a = self.anchor.as_ref()?;
        let ap = &a.path.0;
        if ap.len() < tp.len() + 2 || ap[..tp.len()] != tp[..] {
            return None;
        }
        let ca = ap[tp.len()];
        Some((tp, ca, cb))
    }

    /// 칸 합치기: the cells the selection spans become one; their text is kept,
    /// one after another. Returns false when there is nothing to merge.
    pub fn merge_cells(&mut self) -> bool {
        let Some((tp, ca, cb)) = self.selected_cells() else { return false };
        if ca == cb {
            return false;
        }
        let Some(t) = self.table_mut(&tp) else { return false };
        let (a, b) = (&t.cells[ca], &t.cells[cb]);
        let (mut r0, mut c0) = (a.row.min(b.row), a.col.min(b.col));
        let (mut r1, mut c1) = ((a.row + a.rows).max(b.row + b.rows), (a.col + a.cols).max(b.col + b.cols));
        // Grow over merged cells that stick out of the box.
        loop {
            let mut grew = false;
            for c in &t.cells {
                let inside = c.row < r1 && c.row + c.rows > r0 && c.col < c1 && c.col + c.cols > c0;
                if inside && (c.row < r0 || c.col < c0 || c.row + c.rows > r1 || c.col + c.cols > c1) {
                    r0 = r0.min(c.row);
                    c0 = c0.min(c.col);
                    r1 = r1.max(c.row + c.rows);
                    c1 = c1.max(c.col + c.cols);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        self.begin(false);
        let t = self.table_mut(&tp).unwrap();
        let inside: Vec<usize> = (0..t.cells.len()).filter(|&i| {
            let c = &t.cells[i];
            c.row >= r0 && c.row < r1 && c.col >= c0 && c.col < c1
        }).collect();
        let Some(&keep) = inside.iter().find(|&&i| t.cells[i].row == r0 && t.cells[i].col == c0) else { return false };
        let mut blocks = Vec::new();
        for &i in &inside {
            for b in std::mem::take(&mut t.cells[i].blocks) {
                // Empty paragraphs of the other cells do not pile up.
                if blocks.is_empty() || !matches!(&b, Block::Para(p) if p.is_empty()) {
                    blocks.push(b);
                }
            }
        }
        if blocks.is_empty() {
            blocks.push(Block::Para(Para::new(0)));
        }
        let k = &mut t.cells[keep];
        k.rows = r1 - r0;
        k.cols = c1 - c0;
        k.blocks = blocks;
        let mut n = 0;
        t.cells.retain(|_| {
            let i = n;
            n += 1;
            i == keep || !inside.contains(&i)
        });
        let new_keep = keep - inside.iter().filter(|&&i| i < keep).count();
        let mut cp = tp.clone();
        cp.extend([new_keep, 0]);
        self.anchor = None;
        self.caret = Pos { path: ParaPath(cp), off: 0 };
        self.changed();
        self.refresh_order();
        self.clamp();
        true
    }

    /// 칸 나누기: a merged cell back into single cells (its text stays in the
    /// first). Returns false when the caret's cell is not merged.
    pub fn split_cell(&mut self) -> bool {
        let Some((tp, ci)) = self.table_here() else { return false };
        let ps = self.para_style_here();
        let Some(t) = self.table_mut(&tp) else { return false };
        let c = t.cells[ci].clone();
        if c.rows == 1 && c.cols == 1 {
            return false;
        }
        self.begin(false);
        let t = self.table_mut(&tp).unwrap();
        t.cells[ci].rows = 1;
        t.cells[ci].cols = 1;
        for r in c.row..c.row + c.rows {
            for col in c.col..c.col + c.cols {
                if (r, col) != (c.row, c.col) {
                    t.cells.push(Cell { row: r, col, rows: 1, cols: 1, blocks: vec![Block::Para(Para::new(ps))], ..c.clone() });
                }
            }
        }
        self.sort_cells(&tp);
        self.changed();
        self.refresh_order();
        self.clamp();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::document::api::csv;

    /// A 2-column table: 항목 | 금액, a row of 식비 | 600,000 (the amount
    /// right-aligned and filled), and a total row merged across.
    fn budget() -> Editor {
        let mut e = Editor::new(Document::blank());
        e.insert_table(3, 2);
        for (k, t) in ["항목", "금액", "식비", "600,000", "합계", ""].iter().enumerate() {
            e.insert(t);
            if k < 5 {
                e.next_cell(false);
            }
        }
        // The amount cell: right-aligned, filled.
        e.set_caret(Pos { path: ParaPath(vec![0, 1, 3, 0]), off: 0 }, false);
        e.restyle_paras(&|p| p.align = Align::Right);
        e.fill_cells(Some(Color(255, 242, 204)));
        // The total row: one cell across.
        e.set_caret(Pos { path: ParaPath(vec![0, 1, 4, 0]), off: 0 }, false);
        e.set_caret(Pos { path: ParaPath(vec![0, 1, 5, 0]), off: 0 }, true);
        assert!(e.merge_cells());
        e.set_caret(Pos { path: ParaPath(vec![0, 1, 0, 0]), off: 0 }, false);
        e
    }

    fn table(e: &Editor) -> &Table {
        first_table(&e.doc).unwrap()
    }

    /// A CSV's rows go under the table: the title above its header and the
    /// header out, empty rows out, a column too many left out and told; new
    /// cells look like the last plain row's (not the merged total's).
    #[test]
    fn a_files_rows_go_on_under_the_table() {
        let mut e = budget();
        let src = csv::read("6월 가계부\n\n항목,금액\n통신비,\"150,000\",메모\n,\n관리비,\"150,000\"\n".as_bytes(), false).unwrap();
        let before = table(&e).rows();
        let a = e.append_rows_from(&src).unwrap();
        assert_eq!(a, Appended { rows: 2, header_skipped: true, cols_dropped: 1 });
        let t = table(&e);
        assert_eq!(t.rows(), before + 2);
        let text = table_text(t);
        assert_eq!(text[before], vec!["통신비", "150,000"]);
        assert_eq!(text[before + 1], vec!["관리비", "150,000"]);
        // Looks: the 식비 row's (row 1), right-aligned and filled amount.
        let at = |r: usize, c: usize| &t.cells[t.cell_at(r, c).unwrap()];
        let new = at(before, 1);
        assert_eq!((new.rows, new.cols, new.bf), (1, 1, at(1, 1).bf));
        let Block::Para(p) = &new.blocks[0] else { panic!() };
        assert_eq!(e.doc.para_styles[p.ps].align, Align::Right);
        // Undone in one step.
        e.undo();
        assert_eq!(table(&e).rows(), before);
    }

    /// A table from a sheet with a title row above its header: the header
    /// is still found (its first full row), in the file too.
    #[test]
    fn the_header_is_the_first_full_row() {
        let mut e = Editor::new(Document::blank());
        e.insert_table(3, 2);
        for (k, t) in ["6월", "", "항목", "금액", "식비", "600,000"].iter().enumerate() {
            e.insert(t);
            if k < 5 {
                e.next_cell(false);
            }
        }
        let src = csv::read("7월,\n항목,금액\n통신비,\"150,000\"\n".as_bytes(), false).unwrap();
        let a = e.append_rows_from(&src).unwrap();
        assert_eq!((a.rows, a.header_skipped), (1, true));
        assert_eq!(table_text(table(&e)).last().unwrap(), &vec!["통신비".to_string(), "150,000".to_string()]);
    }

    /// No table in the file, or the caret in none: nothing done.
    #[test]
    fn rows_need_a_table_on_both_sides() {
        let mut e = budget();
        let mut plain = Document::blank();
        if let Some(Block::Para(p)) = plain.sections[0].blocks.first_mut() {
            p.insert_text(0, "표 없음", 0);
        }
        assert_eq!(e.append_rows_from(&plain), None);
        let src = csv::read(b"a,b\n", false).unwrap();
        e.set_caret(Pos { path: ParaPath(vec![0, 0]), off: 0 }, false);
        assert_eq!(e.append_rows_from(&src), None);
    }
}
