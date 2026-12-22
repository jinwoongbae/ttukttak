//! Turns the document into pages: shapes text, breaks lines, stacks
//! paragraphs and tables, and breaks pages. The result is a list of things
//! to draw per page plus line boxes for putting the caret and hit testing.

use crate::shared::lib::fonts::{FontDb, FontRef};
use crate::entities::document::model::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Glyphs {
        font: usize,
        size: f32,
        color: Color,
        /// Baseline start.
        x: f32,
        y: f32,
        /// Glyph id and x offset from `x`, y offset up from the baseline.
        glyphs: Vec<(u16, f32, f32)>,
        fake_bold: bool,
        fake_italic: bool,
        /// Horizontal scale (장평).
        scale_x: f32,
    },
    Rect { x: f32, y: f32, w: f32, h: f32, color: Color },
    Line { x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color, kind: LineKind },
    Image { image: usize, x: f32, y: f32, w: f32, h: f32 },
    /// Something kept but not drawn: a frame with a label.
    Placeholder { x: f32, y: f32, w: f32, h: f32, label: String },
}

impl Item {
    fn shift(&mut self, dx: f32, dy: f32) {
        match self {
            Item::Glyphs { x, y, .. } | Item::Rect { x, y, .. } | Item::Image { x, y, .. } | Item::Placeholder { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Item::Line { x1, y1, x2, y2, .. } => {
                *x1 += dx;
                *x2 += dx;
                *y1 += dy;
                *y2 += dy;
            }
        }
    }
}

/// One line of a paragraph as laid out.
#[derive(Clone, Debug)]
pub struct LineBox {
    pub page: usize,
    pub path: ParaPath,
    /// Caret positions `start..=end` in the paragraph.
    pub start: usize,
    pub end: usize,
    pub y: f32,
    pub h: f32,
    pub baseline: f32,
    /// x of each caret position from `start` to `end`.
    pub xs: Vec<f32>,
    /// The cell box it sits in (or the page text area), to clamp clicks.
    pub left: f32,
    pub right: f32,
}

/// A run of glyphs being gathered: where it starts, its style and font,
/// its x, and each glyph (id, x, advance).
type PendingRun = (usize, CharStyle, FontRef, f32, Vec<(u16, f32, f32)>);

impl LineBox {
    fn shift(&mut self, dx: f32, dy: f32) {
        self.y += dy;
        self.baseline += dy;
        self.left += dx;
        self.right += dx;
        for x in &mut self.xs {
            *x += dx;
        }
    }

    /// The caret position nearest to `x`.
    pub fn offset_at(&self, x: f32) -> usize {
        let mut best = 0;
        let mut bd = f32::MAX;
        for (i, &cx) in self.xs.iter().enumerate() {
            let d = (cx - x).abs();
            if d < bd {
                bd = d;
                best = i;
            }
        }
        self.start + best
    }
}

/// Where a table cell is on its page (for picking cells, lighting the
/// ones picked and dragging the table's lines).
#[derive(Clone, Debug, PartialEq)]
pub struct CellBox {
    pub page: usize,
    /// The table's block path (as in a `ParaPath`, without the cell).
    pub table: Vec<usize>,
    /// The cell's index in the table.
    pub cell: usize,
    pub row: usize,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl CellBox {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageBox {
    pub section: usize,
    pub width: f32,
    pub height: f32,
    pub items: Vec<Item>,
    /// Number shown on the page (from 1).
    pub number: usize,
}

impl PageBox {
    /// Draws the same as `other`, so its picture can stay: equal, and no
    /// pictures on it (a picture can change behind the same item).
    pub fn looks_like(&self, other: &PageBox) -> bool {
        self == other && !self.items.iter().any(|i| matches!(i, Item::Image { .. }))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub pages: Vec<PageBox>,
    pub lines: Vec<LineBox>,
    /// Every table cell of the body, outermost tables first within a row.
    pub cells: Vec<CellBox>,
}

impl Layout {
    /// The innermost cell under a point on a page.
    pub fn cell_at(&self, page: usize, x: f32, y: f32) -> Option<&CellBox> {
        self.cells.iter().filter(|c| c.page == page && c.contains(x, y)).max_by_key(|c| c.table.len())
    }

    /// Where to draw the caret for `offset` in paragraph `path`:
    /// (page, x, top, height).
    pub fn caret(&self, path: &ParaPath, offset: usize) -> Option<(usize, f32, f32, f32)> {
        let mut found = None;
        for l in self.lines.iter().filter(|l| &l.path == path) {
            if offset >= l.start && offset <= l.end {
                let x = l.xs[(offset - l.start).min(l.xs.len() - 1)];
                found = Some((l.page, x, l.y, l.h));
                if offset < l.end {
                    break;
                }
            }
        }
        found
    }

    /// Like `caret`, plus the line's baseline.
    pub fn caret_baseline(&self, path: &ParaPath, offset: usize) -> Option<f32> {
        self.line_index(path, offset).map(|i| self.lines[i].baseline)
    }

    pub fn line_index(&self, path: &ParaPath, offset: usize) -> Option<usize> {
        let mut found = None;
        for (i, l) in self.lines.iter().enumerate() {
            if &l.path == path && offset >= l.start && offset <= l.end {
                found = Some(i);
                if offset < l.end {
                    break;
                }
            }
        }
        found
    }

    /// The paragraph position under a point on a page.
    pub fn hit(&self, page: usize, x: f32, y: f32) -> Option<(ParaPath, usize)> {
        self.hit_line(page, x, y).map(|i| (self.lines[i].path.clone(), self.lines[i].offset_at(x)))
    }

    /// The line under a point on a page: lines whose cell contains x first,
    /// then the nearest by y.
    pub fn hit_line(&self, page: usize, x: f32, y: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, l) in self.lines.iter().enumerate().filter(|(_, l)| l.page == page) {
            let inside_x = x >= l.left - 2.0 && x <= l.right + 2.0;
            let dy = if y < l.y { l.y - y } else if y > l.y + l.h { y - l.y - l.h } else { 0.0 };
            let d = dy + if inside_x { 0.0 } else { 10_000.0 };
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }
}

/// A slice of flow that is kept on one page: a line, or a table row.
#[derive(Clone, Debug, Default)]
struct Chunk {
    h: f32,
    /// Space above it, dropped at the top of a page.
    before: f32,
    items: Vec<Item>,
    lines: Vec<LineBox>,
    cells: Vec<CellBox>,
    page_break_before: bool,
}

impl Chunk {
    fn shift(&mut self, dx: f32, dy: f32) {
        for i in &mut self.items {
            i.shift(dx, dy);
        }
        for l in &mut self.lines {
            l.shift(dx, dy);
        }
        for c in &mut self.cells {
            c.x += dx;
            c.y += dy;
        }
    }
}

/// One caret position's worth of laid-out content.
#[derive(Clone, Debug)]
struct Atom {
    kind: AtomKind,
    cs: usize,
    /// Width before alignment.
    w: f32,
    /// Size of the text (or object height) for line metrics.
    ascent: f32,
    descent: f32,
    size: f32,
}

#[derive(Clone, Debug)]
enum AtomKind {
    /// A character; glyphs whose cluster starts here, with offsets
    /// relative to the atom's left edge.
    Char { c: char, font: FontRef, glyphs: Vec<(u16, f32, f32)> },
    Tab,
    Break,
    Picture(Picture),
    Object(String, f32, f32),
}

pub struct Layouter<'a> {
    pub doc: &'a Document,
    pub fonts: &'a mut FontDb,
    cache: Option<&'a mut LayoutCache>,
}

/// Paragraphs laid out before, kept by what they hold: laying the document
/// out again after a letter was typed redoes only the paragraph it went in.
/// A paragraph is reused when its text, its styles and its width are all
/// the same as before.
#[derive(Default)]
pub struct LayoutCache {
    paras: std::collections::HashMap<u64, Vec<Kept>>,
    pass: u64,
}

struct Kept {
    para: Para,
    ps: ParaStyle,
    styles: Vec<CharStyle>,
    width: f32,
    join: (bool, bool),
    chunks: Vec<Chunk>,
    pass: u64,
}

impl LayoutCache {
    /// Lets go of paragraphs the last layout did not use.
    fn sweep(&mut self) {
        let pass = self.pass;
        self.paras.retain(|_, v| {
            v.retain(|k| k.pass == pass);
            !v.is_empty()
        });
    }
}

/// A quick fingerprint of a paragraph; a match is then checked in full.
fn para_key(p: &Para, width: f32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.ps.hash(&mut h);
    width.to_bits().hash(&mut h);
    for r in &p.runs {
        r.cs.hash(&mut h);
        match &r.kind {
            RunKind::Text(t) => t.hash(&mut h),
            k => std::mem::discriminant(k).hash(&mut h),
        }
    }
    h.finish()
}

const HWP_BASELINE: f32 = 0.85;

/// The narrowest room worth putting text beside a table in (pt); a table
/// leaving less is laid out across, as if no text went beside it.
const MIN_BESIDE: f32 = 60.0;

impl<'a> Layouter<'a> {
    pub fn run(doc: &'a Document, fonts: &'a mut FontDb) -> Layout {
        let mut l = Layouter { doc, fonts, cache: None };
        l.layout()
    }

    /// Like [`Layouter::run`], reusing the paragraphs `cache` has from
    /// before (for laying the same document out again and again as it is
    /// edited).
    pub fn run_cached(doc: &'a Document, fonts: &'a mut FontDb, cache: &'a mut LayoutCache) -> Layout {
        cache.pass += 1;
        let mut l = Layouter { doc, fonts, cache: Some(cache) };
        let out = l.layout();
        if let Some(c) = l.cache {
            c.sweep();
        }
        out
    }

    fn layout(&mut self) -> Layout {
        let mut out = Layout::default();
        let mut number = 0;
        for (si, sec) in self.doc.sections.iter().enumerate() {
            let pg = &sec.page;
            let width = pg.text_width();
            let mut prefix = vec![si];
            let chunks = self.blocks(&sec.blocks, &mut prefix, width);
            let first_page = out.pages.len();
            let new_page = |out: &mut Layout, number: &mut usize| {
                *number += 1;
                out.pages.push(PageBox { section: si, width: pg.width, height: pg.height, items: Vec::new(), number: *number });
            };
            new_page(&mut out, &mut number);
            let bottom = pg.height - pg.bottom;
            let mut y = pg.top;
            let mut at_top = true;
            for mut c in chunks {
                if c.page_break_before && !at_top {
                    new_page(&mut out, &mut number);
                    y = pg.top;
                    at_top = true;
                }
                let before = if at_top { 0.0 } else { c.before };
                if !at_top && y + before + c.h > bottom + 0.01 {
                    new_page(&mut out, &mut number);
                    y = pg.top;
                    at_top = true;
                }
                let before = if at_top { 0.0 } else { c.before };
                y += before;
                c.shift(pg.left, y);
                let page = out.pages.len() - 1;
                for mut l in c.lines {
                    l.page = page;
                    out.lines.push(l);
                }
                for mut cb in c.cells {
                    cb.page = page;
                    out.cells.push(cb);
                }
                out.pages[page].items.extend(c.items);
                y += c.h;
                at_top = false;
            }
            // Header, footer and page number on each page of the section.
            for p in first_page..out.pages.len() {
                if !sec.header.is_empty() {
                    let mut hp = vec![si, usize::MAX - 1];
                    let chunks = self.blocks(&sec.header, &mut hp, width);
                    let mut yy = pg.header.min(pg.top);
                    for mut c in chunks {
                        c.shift(pg.left, yy + c.before);
                        yy += c.before + c.h;
                        out.pages[p].items.extend(c.items);
                    }
                }
                if !sec.footer.is_empty() {
                    let mut fp = vec![si, usize::MAX - 2];
                    let chunks = self.blocks(&sec.footer, &mut fp, width);
                    let total: f32 = chunks.iter().map(|c| c.h + c.before).sum();
                    let mut yy = pg.height - pg.footer.min(pg.bottom) - total;
                    for mut c in chunks {
                        c.shift(pg.left, yy + c.before);
                        yy += c.before + c.h;
                        out.pages[p].items.extend(c.items);
                    }
                }
                if sec.page_num != PageNumPos::None {
                    let n = out.pages[p].number;
                    self.page_number(&mut out.pages[p], pg, sec.page_num, n);
                }
            }
        }
        out
    }

    fn page_number(&mut self, page: &mut PageBox, pg: &Page, pos: PageNumPos, n: usize) {
        let text = format!("- {n} -");
        let style = CharStyle::default();
        let atoms = self.shape_text(&text, &style, 0);
        let w: f32 = atoms.iter().map(|a| a.w).sum();
        let top = matches!(pos, PageNumPos::TopCenter | PageNumPos::TopLeft | PageNumPos::TopRight);
        let y = if top { pg.header.min(pg.top) + style.size } else { pg.height - pg.footer.min(pg.bottom) * 0.6 };
        let x = match pos {
            PageNumPos::BottomLeft | PageNumPos::TopLeft => pg.left,
            PageNumPos::BottomRight | PageNumPos::TopRight => pg.width - pg.right - w,
            _ => (pg.width - w) / 2.0,
        };
        let mut xx = x;
        for a in atoms {
            if let AtomKind::Char { font, glyphs, .. } = a.kind {
                page.items.push(Item::Glyphs { font: font.id, size: style.size, color: style.color, x: xx, y, glyphs, fake_bold: font.fake_bold, fake_italic: font.fake_italic, scale_x: 1.0 });
            }
            xx += a.w;
        }
    }

    fn blocks(&mut self, blocks: &[Block], prefix: &mut Vec<usize>, width: f32) -> Vec<Chunk> {
        let mut out = Vec::new();
        // Paragraphs next to each other with the same box share it.
        let doc = self.doc;
        let boxed = |i: usize| match blocks.get(i) {
            Some(Block::Para(p)) => doc.para_styles.get(p.ps).and_then(|s| s.border.filter(|_| s.border_link).map(|b| (b, s.border_gap))),
            _ => None,
        };
        let join_at = |i: usize| {
            let me = boxed(i);
            (me.is_some() && i > 0 && boxed(i - 1) == me, me.is_some() && boxed(i + 1) == me)
        };
        let mut i = 0;
        while i < blocks.len() {
            prefix.push(i);
            match &blocks[i] {
                Block::Para(p) => out.extend(self.para(p, prefix, width, join_at(i))),
                Block::Table(t) if t.wrap && t.width() + WRAP_GAP + MIN_BESIDE <= width => {
                    prefix.pop();
                    let (chunks, next) = self.wrapped(blocks, i, prefix, width, &join_at);
                    out.extend(chunks);
                    i = next;
                    continue;
                }
                Block::Table(t) => out.extend(self.table(t, prefix, width)),
            }
            prefix.pop();
            i += 1;
        }
        out
    }

    /// A table with text beside it (어울림) and the paragraphs after it
    /// that go next to it, as one piece kept on a page; then whatever of
    /// the last of those reaches below the table, at the full width again.
    /// Returns the pieces and the next block to lay out.
    fn wrapped(&mut self, blocks: &[Block], at: usize, prefix: &mut Vec<usize>, width: f32, join_at: &dyn Fn(usize) -> (bool, bool)) -> (Vec<Chunk>, usize) {
        let Block::Table(t) = &blocks[at] else { return (Vec::new(), at + 1) };
        let tw = t.width();
        let right = t.align == Align::Right;
        let gap = WRAP_GAP.max(if right { t.out_margin[0] } else { t.out_margin[1] });
        // The table at its side, its rows one under another.
        prefix.push(at);
        let rows = self.table(t, prefix, tw);
        prefix.pop();
        let mut piece = Chunk { before: rows.first().map_or(0.0, |c| c.before), ..Default::default() };
        let tx = if right { width - tw } else { 0.0 };
        let mut y = 0.0;
        for (k, mut c) in rows.into_iter().enumerate() {
            if k > 0 {
                y += c.before;
            }
            c.shift(tx, y);
            y += c.h;
            piece.items.extend(c.items);
            piece.lines.extend(c.lines);
            piece.cells.extend(c.cells);
        }
        let table_h = y;
        // The paragraphs after it, in the room beside it, until past its bottom.
        let room = width - tw - gap;
        let dx = if right { 0.0 } else { tw + gap };
        let mut ty = 0.0;
        let mut j = at + 1;
        let mut rest: Vec<Chunk> = Vec::new();
        while j < blocks.len() && ty < table_h {
            let Block::Para(p) = &blocks[j] else { break };
            if j > at + 1 && self.doc.para_styles.get(p.ps).is_some_and(|s| s.page_break_before) {
                break;
            }
            prefix.push(j);
            let lines = self.para(p, prefix, room, join_at(j));
            let mut cut = None;
            for (k, mut c) in lines.into_iter().enumerate() {
                let before = if ty == 0.0 && k == 0 { 0.0 } else { c.before };
                if ty + before >= table_h {
                    // Below the table: the rest of this paragraph at the full width.
                    cut = c.lines.first().map(|l| l.start);
                    break;
                }
                ty += before;
                c.shift(dx, ty);
                ty += c.h;
                piece.items.extend(c.items);
                piece.lines.extend(c.lines);
                piece.cells.extend(c.cells);
            }
            if let Some(off) = cut {
                let tail = p.clone().split_off(off);
                let mut more = self.lay_para(&tail, prefix, width, (false, join_at(j).1));
                if let Some(first) = more.first_mut() {
                    first.before = 0.0;
                    first.page_break_before = false;
                }
                for c in &mut more {
                    for l in &mut c.lines {
                        l.start += off;
                        l.end += off;
                    }
                }
                rest = more;
            }
            prefix.pop();
            j += 1;
        }
        piece.h = table_h.max(ty);
        let mut out = vec![piece];
        out.extend(rest);
        (out, j)
    }

    /// Shapes `text` in one style; one atom per char.
    fn shape_text(&mut self, text: &str, style: &CharStyle, cs: usize) -> Vec<Atom> {
        let chars: Vec<char> = text.chars().collect();
        let mut atoms: Vec<Atom> = Vec::with_capacity(chars.len());
        // Split into pieces by the font each char resolves to.
        let mut i = 0;
        while i < chars.len() {
            let script = Script::of(chars[i]);
            let fr = self.font_for(style, script);
            let fid = self.fonts.for_char(fr.id, chars[i]);
            let mut j = i + 1;
            while j < chars.len() {
                let s2 = Script::of(chars[j]);
                let f2 = self.font_for(style, s2);
                let id2 = self.fonts.for_char(f2.id, chars[j]);
                // Spaces and punctuation stay with the run they are in.
                let neutral = chars[j].is_whitespace() || chars[j].is_ascii_punctuation();
                if id2 != fid && !(neutral && self.fonts.fonts[fid].has(chars[j])) {
                    break;
                }
                j += 1;
            }
            let fref = if fid == fr.id { fr } else { FontRef { id: fid, fake_bold: style.bold, fake_italic: style.italic } };
            atoms.extend(self.shape_piece(&chars[i..j], fref, style, cs));
            i = j;
        }
        // Every line is as tall as the style's Korean and its Latin letters
        // both, whichever it holds: as Excel sizes a cell by its font and
        // Word a run by its fonts, so cells and lines of numbers sit level
        // with those of Korean text.
        let (asc, desc) = self.style_metrics(style);
        for a in &mut atoms {
            a.ascent = a.ascent.max(asc);
            a.descent = a.descent.max(desc);
        }
        atoms
    }

    /// The tallest ascent and descent of the fonts the style's letters are
    /// drawn in: its Korean font (or what stands in when that has none,
    /// Arial in an Excel sheet, say) and its Latin one.
    fn style_metrics(&mut self, style: &CharStyle) -> (f32, f32) {
        let (mut asc, mut desc) = (0f32, 0f32);
        for (script, c) in [(Script::Hangul, '가'), (Script::Latin, 'A')] {
            let fr = self.font_for(style, script);
            let id = self.fonts.for_char(fr.id, c);
            let f = &self.fonts.fonts[id];
            asc = asc.max(f.ascent * style.size);
            desc = desc.max(f.descent * style.size);
        }
        (asc, desc)
    }

    fn font_for(&mut self, style: &CharStyle, s: Script) -> FontRef {
        self.fonts
            .get(style.font_for(s), style.bold, style.italic)
            .or_else(|| self.fonts.get("맑은 고딕", style.bold, style.italic))
            .expect("no fonts at all")
    }

    fn shape_piece(&mut self, chars: &[char], fref: FontRef, style: &CharStyle, cs: usize) -> Vec<Atom> {
        let s: String = chars.iter().collect();
        let shaped = self.fonts.shape(fref.id, &s);
        let font = &self.fonts.fonts[fref.id];
        let size = style.size * if style.vert != 0 { 0.6 } else { 1.0 };
        let scale = size / font.upem;
        let sx = style.ratio / 100.0;
        // byte offset -> char index
        let mut char_of = vec![0usize; s.len() + 1];
        for (ci, (b, _)) in s.char_indices().enumerate() {
            char_of[b] = ci;
        }
        let mut atoms: Vec<Atom> = chars
            .iter()
            .map(|&c| Atom {
                kind: AtomKind::Char { c, font: fref, glyphs: Vec::new() },
                cs,
                w: 0.0,
                ascent: font.ascent * style.size,
                descent: font.descent * style.size,
                size: style.size,
            })
            .collect();
        let mut pen = vec![0f32; chars.len()];
        let rise = match style.vert {
            1 => style.size * 0.35,
            -1 => -style.size * 0.12,
            _ => 0.0,
        };
        for &(cluster, glyph, x_advance, x_offset, y_offset) in shaped.iter() {
            let ci = char_of[cluster as usize];
            if let AtomKind::Char { glyphs, .. } = &mut atoms[ci].kind {
                glyphs.push((glyph, pen[ci] + x_offset as f32 * scale * sx, y_offset as f32 * scale + rise));
            }
            pen[ci] += x_advance as f32 * scale * sx;
        }
        let extra = style.size * style.spacing / 100.0;
        for (a, p) in atoms.iter_mut().zip(pen) {
            a.w = (p + extra).max(0.0);
        }
        atoms
    }

    fn atoms(&mut self, p: &Para) -> Vec<Atom> {
        let mut atoms = Vec::new();
        for r in &p.runs {
            let style = self.doc.char_styles.get(r.cs).cloned().unwrap_or_default();
            let (asc, desc) = self.style_metrics(&style);
            let plain = |kind, w| Atom { kind, cs: r.cs, w, ascent: asc, descent: desc, size: style.size };
            match &r.kind {
                RunKind::Text(t) => atoms.extend(self.shape_text(t, &style, r.cs)),
                RunKind::Tab => atoms.push(plain(AtomKind::Tab, 0.0)),
                RunKind::LineBreak => atoms.push(plain(AtomKind::Break, 0.0)),
                // Pictures and objects keep the letter metrics: the line's
                // spacing is about the letters, and the line only grows by
                // how much the object stands above the baseline (see
                // line_metrics). Taking the picture's height as the letter
                // size made a 160% line leave 60% of the picture blank below.
                RunKind::Picture(pic) => atoms.push(plain(AtomKind::Picture(pic.clone()), pic.width)),
                RunKind::Object { label, width, height } => atoms.push(plain(AtomKind::Object(label.clone(), *width, *height), *width)),
            }
        }
        atoms
    }

    /// `join`: the paragraph shares its box with the one above, below.
    fn para(&mut self, p: &Para, path: &[usize], width: f32, join: (bool, bool)) -> Vec<Chunk> {
        let Some(cache) = self.cache.as_deref_mut() else { return self.lay_para(p, path, width, join) };
        let doc = self.doc;
        let ps = doc.para_styles.get(p.ps).cloned().unwrap_or_default();
        let style = |cs: usize| doc.char_styles.get(cs).cloned().unwrap_or_default();
        let key = para_key(p, width);
        let pass = cache.pass;
        if let Some(k) = cache.paras.get_mut(&key).and_then(|v| {
            v.iter_mut().find(|k| k.width == width && k.join == join && k.para == *p && k.ps == ps && k.styles.len() == p.runs.len() + 1 && k.styles.iter().zip(std::iter::once(0).chain(p.runs.iter().map(|r| r.cs))).all(|(s, cs)| *s == style(cs)))
        }) {
            k.pass = pass;
            let mut chunks = k.chunks.clone();
            for c in &mut chunks {
                for l in &mut c.lines {
                    l.path = ParaPath(path.to_vec());
                }
            }
            return chunks;
        }
        let chunks = self.lay_para(p, path, width, join);
        // Style 0 too: an empty paragraph takes its height from it.
        let styles = std::iter::once(0).chain(p.runs.iter().map(|r| r.cs)).map(style).collect();
        if let Some(cache) = self.cache.as_deref_mut() {
            cache.paras.entry(key).or_default().push(Kept { para: p.clone(), ps, styles, width, join, chunks: chunks.clone(), pass });
        }
        chunks
    }

    fn lay_para(&mut self, p: &Para, path: &[usize], width: f32, join: (bool, bool)) -> Vec<Chunk> {
        let ps = self.doc.para_styles.get(p.ps).cloned().unwrap_or_default();
        let boxed = ps.border.and_then(|i| self.doc.border_fills.get(i)).filter(|b| !b.is_blank()).cloned();
        // Room for the box's top and bottom lines and their gaps.
        let (pad_top, pad_bottom) = match &boxed {
            Some(b) => (if join.0 { 0.0 } else { ps.border_gap[2] + line_w(&b.top) }, if join.1 { 0.0 } else { ps.border_gap[3] + line_w(&b.bottom) }),
            None => (0.0, 0.0),
        };
        let mut atoms = self.atoms(p);
        let empty_style = p.runs.first().map(|r| r.cs).unwrap_or(0);
        let text: String = atoms
            .iter()
            .map(|a| match &a.kind {
                AtomKind::Char { c, .. } => *c,
                AtomKind::Tab => '\t',
                AtomKind::Break => '\n',
                _ => '\u{FFFC}',
            })
            .collect();
        // Break opportunities before atom i.
        let can_break = break_points(&text, atoms.len(), ps.keep_korean_words);
        let lines = break_lines(&mut atoms, &can_break, &ps, width);

        let mut chunks = Vec::new();
        let n_lines = lines.len();
        for (li, &(a, b)) in lines.iter().enumerate() {
            let first = li == 0;
            let last = li + 1 == n_lines;
            let (asc, desc, size, obj) = self.line_metrics(&atoms, a, b, empty_style);
            let (mut h, mut base) = line_height(&ps.line, size, asc, desc);
            if obj > base {
                // A picture taller than the letters: it sits on the baseline,
                // and the space below the baseline stays a text line's.
                h += obj - base;
                base = obj;
            }
            if first {
                h += pad_top;
                base += pad_top;
            }
            if last {
                h += pad_bottom;
            }
            let lead = ps.left + if first { ps.indent.max(0.0) } else { (-ps.indent).max(0.0) };
            let avail = width - ps.left - ps.right - if first { ps.indent.max(0.0) } else { (-ps.indent).max(0.0) };
            let (vis_end, x0, gap_space, gap_char) = alignment(&atoms, a, b, &ps.align, avail, last);
            let mut chunk = Chunk { h, before: if first { ps.before } else { 0.0 }, page_break_before: first && ps.page_break_before, ..Default::default() };
            if last {
                chunk.h += ps.after;
            }
            let xs = self.line_items(&atoms, a, b, vis_end, lead, avail, x0, (gap_space, gap_char), base, &mut chunk.items);
            // Caret offsets: atoms map 1:1 to caret positions.
            chunk.lines.push(LineBox {
                page: 0,
                path: ParaPath(path.to_vec()),
                start: a,
                end: if last { atoms.len() } else { b },
                y: 0.0,
                h,
                baseline: base,
                xs,
                left: 0.0,
                right: width,
            });
            if let Some(b) = &boxed {
                // Its piece of the box, under the text: a line's height
                // (with the space between paragraphs when the box goes on).
                let top = if first && join.0 { -ps.before } else { 0.0 };
                let bottom = if last && join.1 { h + ps.after } else { h };
                let (x1, x2) = (ps.left - ps.border_gap[0] - line_w(&b.left) / 2.0, width - ps.right + ps.border_gap[1] + line_w(&b.right) / 2.0);
                let mut under = Vec::new();
                if let Some(color) = b.fill {
                    under.push(Item::Rect { x: x1, y: top, w: x2 - x1, h: bottom - top, color });
                }
                let mut edge = |side: &Border, (ax, ay): (f32, f32), (bx, by): (f32, f32)| {
                    if side.kind != LineKind::None {
                        under.push(Item::Line { x1: ax, y1: ay, x2: bx, y2: by, width: side.width, color: side.color, kind: side.kind });
                    }
                };
                edge(&b.left, (x1, top), (x1, bottom));
                edge(&b.right, (x2, top), (x2, bottom));
                if first && !join.0 {
                    edge(&b.top, (x1, top + line_w(&b.top) / 2.0), (x2, top + line_w(&b.top) / 2.0));
                }
                if last && !join.1 {
                    edge(&b.bottom, (x1, bottom - line_w(&b.bottom) / 2.0), (x2, bottom - line_w(&b.bottom) / 2.0));
                }
                chunk.items.splice(0..0, under);
            }
            chunks.push(chunk);
        }
        chunks
    }

    /// A line's tallest ascent, descent and letter size, and its tallest
    /// picture or object; an empty line takes the style at that point.
    fn line_metrics(&mut self, atoms: &[Atom], a: usize, b: usize, empty_style: usize) -> (f32, f32, f32, f32) {
        let slice = &atoms[a..b];
        let (mut asc, mut desc, mut size, mut obj) = (0f32, 0f32, 0f32, 0f32);
        for at in slice {
            asc = asc.max(at.ascent);
            desc = desc.max(at.descent);
            size = size.max(at.size);
            match &at.kind {
                AtomKind::Picture(p) => obj = obj.max(p.height),
                AtomKind::Object(_, _, h) => obj = obj.max(*h),
                _ => {}
            }
        }
        if slice.is_empty() || slice.iter().all(|a| matches!(a.kind, AtomKind::Break)) {
            // Empty line: the metrics of the style at that point.
            let cs = if a > 0 { atoms[a - 1].cs } else { empty_style };
            let style = self.doc.char_styles.get(cs).cloned().unwrap_or_default();
            let (a, d) = self.style_metrics(&style);
            asc = asc.max(a);
            desc = desc.max(d);
            size = size.max(style.size);
        }
        (asc, desc, size, obj)
    }

    /// The things drawn on one line (glyph runs, highlights, pictures,
    /// underlines); returns the caret positions.
    #[allow(clippy::too_many_arguments)]
    fn line_items(&self, atoms: &[Atom], a: usize, b: usize, vis_end: usize, lead: f32, avail: f32, x0: f32, (gap_space, gap_char): (f32, f32), base: f32, out: &mut Vec<Item>) -> Vec<f32> {
        let mut xs = Vec::with_capacity(b - a + 1);
        let mut x = lead + x0;
        let mut pending: Option<PendingRun> = None;
        let flush = |pending: &mut Option<PendingRun>, items: &mut Vec<Item>| {
            if let Some((_, st, fr, gx, gl)) = pending.take()
                && !gl.is_empty() {
                    items.push(Item::Glyphs {
                        font: fr.id,
                        size: st.size * if st.vert != 0 { 0.6 } else { 1.0 },
                        color: st.color,
                        x: gx,
                        y: base,
                        glyphs: gl,
                        fake_bold: fr.fake_bold,
                        fake_italic: fr.fake_italic,
                        scale_x: st.ratio / 100.0,
                    });
                }
        };
        for (k, at) in atoms[a..b].iter().enumerate() {
            xs.push(x);
            let style = self.doc.char_styles.get(at.cs).cloned().unwrap_or_default();
            // Spaces at the end of a line do not count for alignment
            // (HWP and Word both), but the caret still moves over them,
            // up to the right edge, so a space just typed shows.
            let trailing_space = a + k >= vis_end && matches!(at.kind, AtomKind::Char { c, .. } if c == ' ' || c == '\u{3000}');
            let mut w = if a + k < vis_end {
                at.w
            } else if trailing_space {
                at.w.min((lead + avail - x).max(0.0))
            } else {
                0.0
            };
            if a + k < vis_end {
                if matches!(at.kind, AtomKind::Char { c, .. } if c == ' ') {
                    w += gap_space;
                }
                if a + k + 1 < vis_end {
                    w += gap_char;
                }
            }
            if let Some(hl) = style.highlight.filter(|_| a + k < vis_end) {
                out.push(Item::Rect { x, y: base - style.size * 0.9, w, h: style.size * 1.15, color: hl });
            }
            match &at.kind {
                AtomKind::Char { font, glyphs, .. } => {
                    let same = matches!(&pending, Some((cs, _, fr, _, _)) if *cs == at.cs && fr == font);
                    if !same {
                        flush(&mut pending, out);
                        pending = Some((at.cs, style.clone(), *font, x, Vec::new()));
                    }
                    if let Some((_, _, _, gx, gl)) = &mut pending {
                        for &(g, dx, dy) in glyphs {
                            gl.push((g, x - *gx + dx, dy));
                        }
                    }
                }
                AtomKind::Picture(pic) => {
                    flush(&mut pending, out);
                    out.push(Item::Image { image: pic.image, x, y: base - pic.height, w: pic.width, h: pic.height });
                }
                AtomKind::Object(label, ow, oh) => {
                    flush(&mut pending, out);
                    out.push(Item::Placeholder { x, y: base - oh, w: *ow, h: *oh, label: label.clone() });
                }
                _ => flush(&mut pending, out),
            }
            let deco_w = if a + k < vis_end { w } else { 0.0 };
            if style.underline && deco_w > 0.0 {
                let t = (style.size / 18.0).max(0.5);
                out.push(Item::Line { x1: x, y1: base + style.size * 0.12, x2: x + deco_w, y2: base + style.size * 0.12, width: t, color: style.color, kind: LineKind::Solid });
            }
            if style.strike && deco_w > 0.0 {
                let t = (style.size / 18.0).max(0.5);
                out.push(Item::Line { x1: x, y1: base - style.size * 0.3, x2: x + deco_w, y2: base - style.size * 0.3, width: t, color: style.color, kind: LineKind::Solid });
            }
            x += w;
        }
        flush(&mut pending, out);
        xs.push(x);
        xs
    }

    fn table(&mut self, t: &Table, path: &mut Vec<usize>, width: f32) -> Vec<Chunk> {
        let cols = t.col_widths.len();
        let rows = t.rows();
        if cols == 0 || rows == 0 {
            return Vec::new();
        }
        let mut colx = vec![0f32; cols + 1];
        for c in 0..cols {
            colx[c + 1] = colx[c] + t.col_widths[c];
        }
        let tw = colx[cols];
        let x0 = match t.align {
            AlignPos::Center => ((width - tw) / 2.0).max(0.0),
            AlignPos::Right => (width - tw - t.out_margin[1]).max(0.0),
            _ => t.out_margin[0].min((width - tw).max(0.0)),
        };
        // Lay out every cell's content.
        // Lay out every cell's content; then the rows' heights.
        let laid = self.lay_cells(t, path, &colx);
        let rh = row_heights(t, rows, &laid);
        let mut rowy = vec![0f32; rows + 1];
        for r in 0..rows {
            rowy[r + 1] = rowy[r] + rh[r];
        }
        // One chunk per row; a cell spanning rows goes with its first row.
        let mut out: Vec<Chunk> = (0..rows).map(|r| Chunk { h: rh[r], ..Default::default() }).collect();
        for (ci, (c, (chunks, content_h))) in t.cells.iter().zip(laid).enumerate() {
            if c.row >= rows {
                continue;
            }
            let x = x0 + colx[c.col.min(cols)];
            let w = colx[(c.col + c.cols).min(cols)] - colx[c.col.min(cols)];
            let end = (c.row + c.rows).min(rows);
            let h = rowy[end] - rowy[c.row];
            let bf = self.doc.border_fills.get(c.bf).cloned().unwrap_or_default();
            out[c.row].cells.push(CellBox { page: 0, table: path.clone(), cell: ci, row: c.row, col: c.col, rows: c.rows, cols: c.cols, x, y: 0.0, w, h });
            place_cell(&mut out[c.row], c, chunks, content_h, (x, w, h), &bf);
        }
        if let Some(first) = out.first_mut() {
            first.before = t.out_margin[2];
        }
        if let Some(last) = out.last_mut() {
            last.h += t.out_margin[3];
        }
        out
    }

    /// Each cell's content laid out at its width, and the height it needs
    /// (with its margins).
    fn lay_cells(&mut self, t: &Table, path: &mut Vec<usize>, colx: &[f32]) -> Vec<(Vec<Chunk>, f32)> {
        let cols = t.col_widths.len();
    let mut laid: Vec<(Vec<Chunk>, f32)> = Vec::with_capacity(t.cells.len());
    for (ci, c) in t.cells.iter().enumerate() {
        let cw = colx[(c.col + c.cols).min(cols)] - colx[c.col.min(cols)];
        let inner = (cw - c.margin[0] - c.margin[1]).max(4.0);
        path.push(ci);
        let chunks = self.blocks(&c.blocks, path, inner);
        path.pop();
        let mut h = 0.0;
        for (k, ch) in chunks.iter().enumerate() {
            h += ch.h + if k > 0 { ch.before } else { 0.0 };
        }
        laid.push((chunks, h + c.margin[2] + c.margin[3]));
    }
        laid
    }
}

/// The rows' heights: at least as set, tall enough for one-row cells, and
/// the last row of a span taking what a taller spanning cell still needs.
fn row_heights(t: &Table, rows: usize, laid: &[(Vec<Chunk>, f32)]) -> Vec<f32> {
    let mut rh: Vec<f32> = t.row_heights.clone();
    for (c, (_, h)) in t.cells.iter().zip(laid) {
        if c.rows == 1 && c.row < rows {
            rh[c.row] = rh[c.row].max(*h);
        }
    }
    for (c, (_, h)) in t.cells.iter().zip(laid) {
        if c.rows > 1 && c.row < rows {
            let end = (c.row + c.rows).min(rows);
            let have: f32 = rh[c.row..end].iter().sum();
            if *h > have {
                rh[end - 1] += h - have;
            }
        }
    }
    rh
}

/// One cell in its row: background, content (aligned up, middle or down),
/// and borders. `(x, w, h)` is its box.
fn place_cell(row: &mut Chunk, c: &crate::entities::document::model::Cell, chunks: Vec<Chunk>, content_h: f32, (x, w, h): (f32, f32, f32), bf: &crate::entities::document::model::BorderFill) {
    if let Some(fill) = bf.fill {
        row.items.push(Item::Rect { x, y: 0.0, w, h, color: fill });
    }
    let spare = h - content_h;
    let dy = c.margin[2]
        + match c.valign {
            VAlign::Top => 0.0,
            VAlign::Center => spare / 2.0,
            VAlign::Bottom => spare,
        };
    let mut yy = dy;
    for (k, mut ch) in chunks.into_iter().enumerate() {
        if k > 0 {
            yy += ch.before;
        }
        ch.shift(x + c.margin[0], yy);
        for l in &mut ch.lines {
            l.left = x;
            l.right = x + w;
        }
        yy += ch.h;
        row.items.extend(ch.items);
        row.lines.extend(ch.lines);
        row.cells.extend(ch.cells);
    }
    for (b, x1, y1, x2, y2) in [
        (bf.top, x, 0.0, x + w, 0.0),
        (bf.bottom, x, h, x + w, h),
        (bf.left, x, 0.0, x, h),
        (bf.right, x + w, 0.0, x + w, h),
    ] {
        if b.visible() {
            row.items.push(Item::Line { x1, y1, x2, y2, width: b.width, color: b.color, kind: b.kind });
        }
    }
}

/// Where a line may break: before atom i. Korean words kept whole when asked.
fn break_points(text: &str, n_atoms: usize, keep_korean_words: bool) -> Vec<bool> {
    let mut can_break = vec![false; n_atoms + 1];
    let mut byte_to_atom = vec![0usize; text.len() + 1];
    for (ai, (b, _)) in text.char_indices().enumerate() {
        byte_to_atom[b] = ai;
    }
    byte_to_atom[text.len()] = n_atoms;
    for (b, _) in unicode_linebreak::linebreaks(text) {
        can_break[byte_to_atom[b]] = true;
    }
    let chars: Vec<char> = text.chars().collect();
    if keep_korean_words {
        for i in 1..chars.len() {
            if Script::of(chars[i - 1]) == Script::Hangul && Script::of(chars[i]) == Script::Hangul {
                can_break[i] = false;
            }
        }
    }
    can_break
}

/// The paragraph's lines, as atom ranges; tabs get their width here, from
/// the line start.
fn break_lines(atoms: &mut [Atom], can_break: &[bool], ps: &ParaStyle, width: f32) -> Vec<(usize, usize)> {
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let mut start = 0;
    while start < atoms.len() || lines.is_empty() {
        let avail = width - ps.left - ps.right - if lines.is_empty() { ps.indent.max(0.0) } else { (-ps.indent).max(0.0) };
        let mut x = 0.0;
        let mut last_break: Option<usize> = None;
        let mut i = start;
        let mut end = atoms.len();
        while i < atoms.len() {
            if let AtomKind::Tab = atoms[i].kind {
                let stop = ps.tab.max(4.0);
                let nx = ((x / stop).floor() + 1.0) * stop;
                atoms[i].w = nx - x;
            }
            if let AtomKind::Break = atoms[i].kind {
                end = i + 1;
                break;
            }
            let is_space = matches!(atoms[i].kind, AtomKind::Char { c, .. } if c == ' ');
            if i > start && can_break[i] {
                last_break = Some(i);
            }
            if x + atoms[i].w > avail && !is_space && i > start {
                end = last_break.filter(|&b| b > start).unwrap_or(i);
                break;
            }
            x += atoms[i].w;
            i += 1;
        }
        lines.push((start, end));
        if end >= atoms.len() {
            break;
        }
        start = end;
    }
    // A paragraph that ends in a line break has an empty last line.
    if matches!(atoms.last().map(|a| &a.kind), Some(AtomKind::Break)) {
        lines.push((atoms.len(), atoms.len()));
    }
    lines
}

/// How much room a box line takes; none when it is not drawn.
fn line_w(b: &Border) -> f32 {
    if b.kind == LineKind::None { 0.0 } else { b.width }
}

/// A line's height and baseline, by the paragraph's line spacing.
fn line_height(line: &LineSpacing, size: f32, asc: f32, desc: f32) -> (f32, f32) {
    match *line {
        LineSpacing::Percent(pc) => {
            let base = (size * HWP_BASELINE).max(asc.min(size * 1.2));
            let h = (size * pc / 100.0).max(base + desc * 0.3);
            (h, base)
        }
        LineSpacing::Multiple(m) => {
            let natural = asc + desc;
            (natural * m, asc)
        }
        LineSpacing::Exactly(v) => (v, v * 0.8),
        LineSpacing::AtLeast(v) => {
            let natural = asc + desc;
            (natural.max(v), asc + (natural.max(v) - natural))
        }
    }
}

/// Where alignment ends (trailing spaces and breaks do not count), the
/// start offset, and the extra space per space or per letter.
fn alignment(atoms: &[Atom], a: usize, b: usize, align: &AlignPos, avail: f32, last: bool) -> (usize, f32, f32, f32) {
    let mut vis_end = b;
    while vis_end > a && matches!(atoms[vis_end - 1].kind, AtomKind::Char { c, .. } if c == ' ' || c == '\u{3000}') || (vis_end > a && matches!(atoms[vis_end - 1].kind, AtomKind::Break)) {
        vis_end -= 1;
    }
    let used: f32 = atoms[a..vis_end].iter().map(|x| x.w).sum();
    let slack = (avail - used).max(0.0);
    let ends_with_break = b > a && matches!(atoms[b - 1].kind, AtomKind::Break);
    let (mut x0, mut gap_space, mut gap_char) = (0.0, 0.0, 0.0);
    match align {
        AlignPos::Left => {}
        AlignPos::Right => x0 = slack,
        AlignPos::Center => x0 = slack / 2.0,
        AlignPos::Justify if !last && !ends_with_break => {
            let spaces = atoms[a..vis_end].iter().filter(|x| matches!(x.kind, AtomKind::Char { c, .. } if c == ' ')).count();
            if spaces > 0 {
                gap_space = slack / spaces as f32;
            } else if vis_end - a > 1 {
                gap_char = slack / (vis_end - a - 1) as f32;
            }
        }
        AlignPos::Distribute if vis_end - a > 1 => gap_char = slack / (vis_end - a - 1) as f32,
        _ => {}
    }
    (vis_end, x0, gap_space, gap_char)
}

use Align as AlignPos;

#[cfg(test)]
mod tests {
    use super::*;

    /// In one style, a line of digits, of Latin letters, of Korean and of
    /// both is equally tall with its letters on the same baseline, whatever
    /// the Korean and Latin fonts (also a Latin font with no Korean, as
    /// Excel sheets use, and a Latin font taller than the Korean one), and
    /// in every kind of line spacing.
    #[test]
    fn lines_sit_level_whatever_they_hold() {
        let mut fonts = FontDb::system();
        let wanted = ["맑은 고딕", "굴림", "돋움", "바탕", "궁서", "Arial", "Times New Roman", "Calibri", "Segoe UI", "함초롬바탕", "나눔고딕"];
        let have: Vec<&str> = wanted.iter().copied().filter(|f| fonts.get(f, false, false).is_some()).collect();
        if have.len() < 3 {
            return;
        }
        let texts = ["3,975,093", "Total", "월 실수령액", "월세 700,000원"];
        let spacings = [LineSpacing::Multiple(1.0), LineSpacing::Percent(160.0), LineSpacing::AtLeast(8.0)];
        for &ko in &have {
            for &la in &have {
                for line in spacings {
                    let mut d = Document::blank();
                    let cs = intern(&mut d.char_styles, CharStyle { font: ko.into(), latin: la.into(), size: 10.0, ..Default::default() });
                    let ps = intern(&mut d.para_styles, ParaStyle { line, ..Default::default() });
                    d.sections[0].blocks = texts
                        .iter()
                        .map(|t| {
                            let mut p = Para::new(ps);
                            p.insert_text(0, t, cs);
                            Block::Para(p)
                        })
                        .collect();
                    let l = Layouter::run(&d, &mut fonts);
                    let first = &l.lines[0];
                    for (t, x) in texts.iter().zip(&l.lines) {
                        assert!(
                            (x.h - first.h).abs() < 0.01 && ((x.baseline - x.y) - (first.baseline - first.y)).abs() < 0.01,
                            "{ko} / {la} / {line:?}: {t:?} {} {} vs {} {}",
                            x.h,
                            x.baseline - x.y,
                            first.h,
                            first.baseline - first.y
                        );
                    }
                }
            }
        }
    }

    fn doc_with(text: &str) -> Document {
        let mut d = Document::blank();
        if let Block::Para(p) = &mut d.sections[0].blocks[0] {
            p.insert_text(0, text, 0);
        }
        d
    }

    /// A space typed at the end of the text moves the caret on, though it
    /// takes no room for alignment.
    #[test]
    fn caret_moves_over_a_space_at_the_end() {
        let mut fonts = FontDb::system();
        if fonts.get("맑은 고딕", false, false).is_none() {
            return;
        }
        let path = ParaPath(vec![0, 0]);
        for text in ["가나", "가나 ", "가나  "] {
            let l = Layouter::run(&doc_with(text), &mut fonts);
            let n = text.chars().count();
            let x = |o| l.caret(&path, o).unwrap().1;
            assert!(x(n) > x(n - 1), "{text:?}: {} {}", x(n - 1), x(n));
        }
    }

    /// Laying out again with kept paragraphs gives just what laying out from
    /// nothing does, after typing, a new paragraph, a style change and a
    /// table cell edit.
    #[test]
    fn kept_paragraphs_lay_out_the_same() {
        use crate::entities::document::api::markdown::{from_markdown, Style};
        let mut fonts = FontDb::system();
        if fonts.get("맑은 고딕", false, false).is_none() {
            return;
        }
        let md = "# 제목\n\n첫 문단 English 섞어서 길게 ".to_string() + &"가나다라 ".repeat(40) + "\n\n| 가 | 나 |\n|---|---|\n| 하나 | 둘 |\n\n- 목록\n- 둘\n\n" + &"끝 문단\n\n".repeat(30);
        let mut d = from_markdown(&md, None, &Style::default());
        let mut cache = LayoutCache::default();
        let same = |d: &Document, fonts: &mut FontDb, cache: &mut LayoutCache, what: &str| {
            let kept = Layouter::run_cached(d, fonts, cache);
            let fresh = Layouter::run(d, fonts);
            assert_eq!(kept.pages, fresh.pages, "{what}: pages");
            assert_eq!(format!("{:?}", kept.lines), format!("{:?}", fresh.lines), "{what}: lines");
        };
        same(&d, &mut fonts, &mut cache, "first");
        same(&d, &mut fonts, &mut cache, "again");
        // A letter typed in the second paragraph.
        if let Block::Para(p) = &mut d.sections[0].blocks[1] {
            p.insert_text(3, "추가", p.runs[0].cs);
        }
        same(&d, &mut fonts, &mut cache, "typed");
        // A new paragraph near the top moves every path after it.
        d.sections[0].blocks.insert(1, Block::Para({
            let mut p = Para::new(0);
            p.insert_text(0, "새 문단", 0);
            p
        }));
        same(&d, &mut fonts, &mut cache, "new paragraph");
        // A style the paragraphs use gets bigger letters.
        for cs in &mut d.char_styles {
            cs.size += 2.0;
        }
        same(&d, &mut fonts, &mut cache, "style");
        // Text in a table cell.
        let table = d.sections[0].blocks.iter_mut().find_map(|b| if let Block::Table(t) = b { Some(t) } else { None }).expect("table");
        if let Some(Block::Para(p)) = table.cells[0].blocks.first_mut() {
            p.insert_text(0, "셀", 0);
        }
        same(&d, &mut fonts, &mut cache, "cell");
    }

    #[test]
    fn breaks_lines_and_pages() {
        let mut fonts = FontDb::system();
        if fonts.get("맑은 고딕", false, false).is_none() {
            return;
        }
        let long = "가나다라마바사아자차카타파하 ".repeat(60);
        let mut d = doc_with(&long);
        let l = Layouter::run(&d, &mut fonts);
        assert!(l.lines.len() > 5, "{} lines", l.lines.len());
        // Every caret position is reachable.
        let n = long.chars().count();
        for off in [0, 1, n / 2, n] {
            assert!(l.caret(&ParaPath(vec![0, 0]), off).is_some(), "{off}");
        }
        // Lots of paragraphs make more than one page.
        for _ in 0..80 {
            d.sections[0].blocks.push(Block::Para({
                let mut p = Para::new(0);
                p.insert_text(0, "문단", 0);
                p
            }));
        }
        let l = Layouter::run(&d, &mut fonts);
        assert!(l.pages.len() >= 2);
        // Lines never run past the right margin.
        let w = d.sections[0].page.text_width() + d.sections[0].page.left + 0.5;
        for line in &l.lines {
            assert!(line.xs.iter().all(|&x| x <= w), "{:?}", line.xs.last());
        }
        // Clicking on a line finds a position in it.
        let first = &l.lines[0];
        let (p, off) = l.hit(0, first.xs[3] + 0.1, first.y + 2.0).unwrap();
        assert_eq!(p, first.path);
        assert_eq!(off, 3);
    }

    /// A picture on its own line in a 160% paragraph: the line is the
    /// picture and a text line's space below it, not 160% of the picture.
    #[test]
    fn a_picture_line_is_not_spaced_by_its_height() {
        let mut fonts = FontDb::system();
        if fonts.get("맑은 고딕", false, false).is_none() {
            return;
        }
        let mut d = Document::blank();
        d.images.push(Image { bytes: Vec::new(), ext: "png".into() });
        if let Block::Para(p) = &mut d.sections[0].blocks[0] {
            p.runs.push(Run { kind: RunKind::Picture(Picture { image: 0, width: 300.0, height: 200.0 }), cs: 0 });
        }
        let l = Layouter::run(&d, &mut fonts);
        let h = l.lines[0].h;
        assert!((200.0..215.0).contains(&h), "{h}");
        assert!((l.lines[0].baseline - l.lines[0].y - 200.0).abs() < 0.01, "{:?}", (l.lines[0].y, l.lines[0].baseline));
    }

    /// Paragraphs with the same box share one: a background under both
    /// and the space between them, a top line only above the first.
    #[test]
    fn neighbours_with_the_same_box_share_it() {
        let mut fonts = FontDb::system();
        if fonts.get("맑은 고딕", false, false).is_none() {
            return;
        }
        let mut d = doc_with("하나");
        let bf = intern(&mut d.border_fills, BorderFill { top: Border::solid(1.0), fill: Some(Color(250, 240, 200)), ..Default::default() });
        let ps = intern(&mut d.para_styles, ParaStyle { border: Some(bf), border_gap: [4.0; 4], border_link: true, after: 6.0, ..Default::default() });
        for p in &mut d.sections[0].blocks {
            if let Block::Para(p) = p {
                p.ps = ps;
            }
        }
        let mut second = Para::new(ps);
        second.insert_text(0, "둘", 0);
        d.sections[0].blocks.push(Block::Para(second));
        let l = Layouter::run(&d, &mut fonts);
        let items = &l.pages[0].items;
        let rects: Vec<(f32, f32)> = items.iter().filter_map(|i| if let Item::Rect { y, h, .. } = i { Some((*y, *y + *h)) } else { None }).collect();
        let tops = items.iter().filter(|i| matches!(i, Item::Line { y1, y2, .. } if y1 == y2)).count();
        assert_eq!(rects.len(), 2, "{rects:?}");
        assert!((rects[0].1 - rects[1].0).abs() < 0.01, "a gap between the two: {rects:?}");
        assert_eq!(tops, 1);
        // The first line is pushed down by the top line and its gap.
        assert!(l.lines[0].baseline - l.lines[0].y > l.lines[1].baseline - l.lines[1].y + 4.0);
    }
}
