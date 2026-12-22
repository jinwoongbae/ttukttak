//! Putting one document's content into another, for joining files: its
//! character and paragraph styles, borders and pictures come along,
//! renumbered for the document they join (styles already there are reused).

use super::model::*;

/// Where each of the source's styles, borders and pictures went.
struct Renumber {
    cs: Vec<usize>,
    ps: Vec<usize>,
    bf: Vec<usize>,
    image: Vec<usize>,
}

impl Renumber {
    /// Brings `src`'s styles, borders and pictures into `dst`.
    fn bring(dst: &mut Document, src: &Document) -> Renumber {
        let bf: Vec<usize> = src.border_fills.iter().map(|b| intern(&mut dst.border_fills, b.clone())).collect();
        let ps = src
            .para_styles
            .iter()
            .map(|s| {
                let mut s = s.clone();
                s.border = s.border.and_then(|b| bf.get(b).copied());
                intern(&mut dst.para_styles, s)
            })
            .collect();
        let cs = src.char_styles.iter().map(|s| intern(&mut dst.char_styles, s.clone())).collect();
        let image = src.images.iter().map(|i| intern(&mut dst.images, i.clone())).collect();
        Renumber { cs, ps, bf, image }
    }

    fn blocks(&self, blocks: &mut [Block]) {
        for b in blocks {
            match b {
                Block::Para(p) => self.para(p),
                Block::Table(t) => {
                    for c in &mut t.cells {
                        c.bf = self.bf.get(c.bf).copied().unwrap_or(0);
                        self.blocks(&mut c.blocks);
                    }
                }
            }
        }
    }

    fn para(&self, p: &mut Para) {
        p.ps = self.ps.get(p.ps).copied().unwrap_or(0);
        for r in &mut p.runs {
            r.cs = self.cs.get(r.cs).copied().unwrap_or(0);
            if let RunKind::Picture(pic) = &mut r.kind {
                pic.image = self.image.get(pic.image).copied().unwrap_or(0);
            }
        }
    }

    fn section(&self, s: &mut Section) {
        self.blocks(&mut s.blocks);
        self.blocks(&mut s.header);
        self.blocks(&mut s.footer);
    }
}

/// Puts `src` after `dst`: each of its sections follows as a section of
/// its own, so it starts on a new page with its own paper, margins,
/// header and footer.
pub fn append(dst: &mut Document, src: Document) {
    let map = Renumber::bring(dst, &src);
    for mut s in src.sections {
        map.section(&mut s);
        dst.sections.push(s);
    }
    add_skipped(dst, src.skipped);
}

/// `src`'s body, ready to go into `dst` at the caret: every section's
/// blocks in turn, each later section starting on a new page. Paper,
/// headers and footers stay `dst`'s.
pub fn body(dst: &mut Document, src: Document) -> Vec<Block> {
    let map = Renumber::bring(dst, &src);
    let mut out = Vec::new();
    for (i, mut s) in src.sections.into_iter().enumerate() {
        map.blocks(&mut s.blocks);
        if i > 0 && !s.blocks.is_empty() {
            if !matches!(s.blocks.first(), Some(Block::Para(_))) {
                s.blocks.insert(0, Block::Para(Para::new(0)));
            }
            if let Some(Block::Para(p)) = s.blocks.first_mut() {
                let mut style = dst.para_styles.get(p.ps).cloned().unwrap_or_default();
                style.page_break_before = true;
                p.ps = intern(&mut dst.para_styles, style);
            }
        }
        out.extend(s.blocks);
    }
    add_skipped(dst, src.skipped);
    out
}

/// Joins the notes of what could not be read.
fn add_skipped(dst: &mut Document, from: Vec<(String, usize)>) {
    for (name, n) in from {
        match dst.skipped.iter_mut().find(|(m, _)| *m == name) {
            Some((_, k)) => *k += n,
            None => dst.skipped.push((name, n)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-page document with a paragraph in its own style, a picture
    /// and a bordered table.
    fn doc(text: &str, bold: bool, wide: bool) -> Document {
        let mut d = Document::blank();
        let cs = intern(&mut d.char_styles, CharStyle { bold, size: if bold { 20.0 } else { 10.0 }, ..Default::default() });
        let bf = intern(&mut d.border_fills, BorderFill { left: Border::solid(1.0), right: Border::solid(1.0), top: Border::solid(1.0), bottom: Border::solid(1.0), fill: None });
        d.images.push(Image { bytes: text.as_bytes().to_vec(), ext: "png".into() });
        let image = d.images.len() - 1;
        let mut p = Para::new(0);
        p.runs.push(Run::text(text, cs));
        p.runs.push(Run { kind: RunKind::Picture(Picture { image, width: 10.0, height: 10.0 }), cs });
        let cell = Cell { row: 0, col: 0, rows: 1, cols: 1, blocks: vec![Block::Para(p.clone())], bf, valign: VAlign::Top, margin: [0.0; 4] };
        let t = Table { col_widths: vec![100.0], row_heights: vec![20.0], cells: vec![cell], align: Align::Left, out_margin: [0.0; 4], repeat_header: false, inline: false, wrap: false };
        d.sections[0].blocks = vec![Block::Para(p), Block::Table(t)];
        if wide {
            d.sections[0].page.width = 842.0;
        }
        d
    }

    fn texts(d: &Document, s: usize) -> (String, CharStyle, Vec<u8>, BorderFill) {
        let Block::Para(p) = &d.sections[s].blocks[0] else { panic!() };
        let RunKind::Text(t) = &p.runs[0].kind else { panic!() };
        let RunKind::Picture(pic) = &p.runs[1].kind else { panic!() };
        let Block::Table(tb) = &d.sections[s].blocks[1] else { panic!() };
        (t.clone(), d.char_styles[p.runs[0].cs].clone(), d.images[pic.image].bytes.clone(), d.border_fills[tb.cells[0].bf].clone())
    }

    #[test]
    fn appended_files_keep_their_look_and_paper() {
        let mut a = doc("첫 문서", false, false);
        a.skipped.push(("수식".into(), 1));
        let mut b = doc("둘째 문서", true, true);
        b.skipped.push(("수식".into(), 2));
        let before = texts(&b, 0);
        append(&mut a, b);
        assert_eq!(a.sections.len(), 2);
        assert_eq!(a.sections[1].page.width, 842.0);
        let after = texts(&a, 1);
        assert_eq!(after, before);
        assert_eq!(texts(&a, 0).0, "첫 문서");
        assert_eq!(a.skipped, vec![("수식".to_string(), 3)]);
    }

    #[test]
    fn a_body_goes_in_with_later_sections_on_new_pages() {
        let mut a = doc("받는 문서", false, false);
        let mut b = doc("끼울 문서", true, false);
        let second = b.sections[0].clone();
        b.sections.push(second);
        let blocks = body(&mut a, b);
        assert_eq!(blocks.len(), 4);
        let Block::Para(first) = &blocks[0] else { panic!() };
        let Block::Para(third) = &blocks[2] else { panic!() };
        assert!(!a.para_styles[first.ps].page_break_before);
        assert!(a.para_styles[third.ps].page_break_before);
        assert!(a.char_styles[first.runs[0].cs].bold);
    }
}
