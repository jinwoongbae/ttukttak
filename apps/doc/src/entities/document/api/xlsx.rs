//! Excel workbooks (.xlsx) opened as documents: each visible sheet becomes
//! a table on pages of its own (with its name over it when there are
//! several), keeping what is printed: the values as Excel shows them
//! (number and date formats; formulas as last worked out), merged cells,
//! column widths and row heights, fonts, fills, borders and alignment.
//! Hidden rows, columns and sheets stay out, as on paper. A sheet wider
//! than the paper turns it sideways, and if still too wide is shrunk to
//! fit, as Excel's "fit to page width" does. Saving goes to hwpx or docx;
//! the workbook itself is not written back.

use std::collections::HashMap;
use std::io::Read;

use crate::entities::document::model::*;
use crate::shared::lib::xml::{self, Elem};

/// Rows and columns past these are left out (the count is told).
const MAX_ROWS: usize = 3000;
const MAX_COLS: usize = 60;

pub fn read(bytes: &[u8]) -> Result<Document, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("xlsx 압축을 풀 수 없습니다: {e}"))?;
    let mut part = |name: &str| -> Option<Elem> {
        let mut f = zip.by_name(name).ok()?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).ok()?;
        xml::parse(&buf).ok()
    };
    let workbook = part("xl/workbook.xml").ok_or("엑셀 통합 문서(xl/workbook.xml)가 없습니다")?;
    let rels = part("xl/_rels/workbook.xml.rels");
    let theme = part("xl/theme/theme1.xml").map(|t| theme_colors(&t)).unwrap_or_else(default_theme);
    let strings = part("xl/sharedStrings.xml").map(|s| shared_strings(&s)).unwrap_or_default();
    let styles = part("xl/styles.xml").map(|s| Styles::read(&s, &theme)).unwrap_or_default();
    let targets: HashMap<String, String> = rels
        .iter()
        .flat_map(|r| r.children_named("Relationship"))
        .filter_map(|r| Some((r.attr("Id")?.to_string(), r.attr("Target")?.to_string())))
        .collect();
    let mut sheets = Vec::new();
    for s in workbook.find("sheets").into_iter().flat_map(|s| s.children_named("sheet")) {
        if matches!(s.attr("state"), Some("hidden" | "veryHidden")) {
            continue;
        }
        let Some(target) = s.attr("id").and_then(|id| targets.get(id)) else { continue };
        let path = match target.strip_prefix('/') {
            Some(abs) => abs.to_string(),
            None => format!("xl/{target}"),
        };
        if let Some(sheet) = part(&path) {
            sheets.push((s.attr("name").unwrap_or("시트").to_string(), sheet));
        }
    }
    let mut doc = Document::blank();
    doc.sections.clear();
    let titled = sheets.len() > 1;
    for (name, sheet) in &sheets {
        let section = Sheet::read(sheet, &strings).into_section(&mut doc, &styles, titled.then_some(name.as_str()));
        doc.sections.push(section);
    }
    if doc.sections.is_empty() {
        doc.sections.push(Document::blank().sections.remove(0));
    }
    let cut = sheets.iter().map(|(_, s)| Sheet::cut(s)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    if cut.0 > 0 {
        doc.skipped.push((format!("엑셀 행 (한 시트 {MAX_ROWS}행까지)"), cut.0));
    }
    if cut.1 > 0 {
        doc.skipped.push((format!("엑셀 열 (한 시트 {MAX_COLS}열까지)"), cut.1));
    }
    Ok(doc)
}

/// Rows of plain text (a CSV) as Excel would show them: one table, each
/// column as wide as its words (as Excel's 열 너비 자동 맞춤), numbers to
/// the right, thin lines around the cells.
pub fn from_rows(rows: Vec<Vec<String>>) -> Document {
    let (mut cut_rows, mut cut_cols) = (0, 0);
    let mut cells = HashMap::new();
    let mut units: Vec<f32> = Vec::new();
    for (r, row) in rows.into_iter().enumerate() {
        if r >= MAX_ROWS {
            cut_rows += 1;
            continue;
        }
        cut_cols = cut_cols.max(row.len().saturating_sub(MAX_COLS));
        for (c, text) in row.into_iter().take(MAX_COLS).enumerate() {
            if units.len() <= c {
                units.resize(c + 1, 0.0);
            }
            let longest = text.lines().map(|l| l.chars().map(|ch| if (ch as u32) < 0x1100 { 1.0 } else { 2.0 }).sum::<f32>()).fold(0.0, f32::max);
            units[c] = units[c].max(longest);
            if text.is_empty() {
                continue;
            }
            let style = if looks_numeric(&text) { 1 } else { 0 };
            cells.insert((r, c), CellIn { value: Some(Value::Text(text)), style });
        }
    }
    let styles = Styles { xfs: vec![Xf::default(), Xf { halign: HAlign::Right, ..Default::default() }], ..Default::default() };
    // In 11pt 맑은 고딕 a digit or Latin letter is about 6pt and a Hangul
    // syllable twice that; plus the cell's margins and a little room.
    let col_widths = units.iter().enumerate().map(|(c, u)| (c, u.clamp(4.0, 40.0) * 6.1 + 8.0)).collect();
    let sheet = Sheet { cells, merges: Vec::new(), col_widths, hidden_cols: Vec::new(), row_heights: HashMap::new(), hidden_rows: Vec::new(), default_col: col_points(8.43), default_row: 16.5, grid: true, screen_grid: true, soft_grid: false, landscape: false, margins: None };
    let mut doc = Document::blank();
    doc.sections.clear();
    let section = sheet.into_section(&mut doc, &styles, None);
    doc.sections.push(section);
    if cut_rows > 0 {
        doc.skipped.push((format!("CSV 행 ({MAX_ROWS}행까지)"), cut_rows));
    }
    if cut_cols > 0 {
        doc.skipped.push((format!("CSV 열 ({MAX_COLS}열까지)"), cut_cols));
    }
    doc
}

/// Whether text reads as a number Excel would put to the right: digits
/// with thousands commas, a point, a sign, a percent or a currency.
fn looks_numeric(t: &str) -> bool {
    let t = t.trim();
    let t = t.strip_prefix(['-', '+']).unwrap_or(t);
    let t = t.strip_prefix(['₩', '$', '¥', '€']).unwrap_or(t);
    let t = t.strip_suffix('%').or_else(|| t.strip_suffix('원')).unwrap_or(t).trim_end();
    t.chars().any(|c| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.') && t.matches('.').count() <= 1
}

/// Whether a zip's parts make an Excel workbook.
pub fn is_workbook(names: &[&str]) -> bool {
    names.contains(&"xl/workbook.xml")
}

// ---------------------------------------------------------------------------
// Shared strings and colours

fn shared_strings(sst: &Elem) -> Vec<String> {
    sst.children_named("si").map(rich_text).collect()
}

/// The text of a string item: its runs' `t`, leaving out phonetic guides.
fn rich_text(si: &Elem) -> String {
    let mut s = String::new();
    for e in si.elems() {
        match e.name.as_str() {
            "t" => s.push_str(&e.text()),
            "r" => {
                if let Some(t) = e.child("t") {
                    s.push_str(&t.text());
                }
            }
            _ => {}
        }
    }
    s
}

/// The workbook's theme colours in Excel's numbering (light 1, dark 1,
/// light 2, dark 2, accents …).
fn theme_colors(theme: &Elem) -> Vec<Color> {
    let Some(scheme) = theme.find("clrScheme") else { return default_theme() };
    let mut v: Vec<Color> = scheme
        .elems()
        .map(|c| {
            let hex = c.child("srgbClr").and_then(|s| s.attr("val")).or_else(|| c.child("sysClr").and_then(|s| s.attr("lastClr")));
            hex.and_then(hex_color).unwrap_or(Color::BLACK)
        })
        .collect();
    if v.len() >= 4 {
        // The scheme lists dark 1, light 1, dark 2, light 2.
        v.swap(0, 1);
        v.swap(2, 3);
    }
    v
}

/// Office's own theme, for a workbook without one.
fn default_theme() -> Vec<Color> {
    ["FFFFFF", "000000", "E7E6E6", "44546A", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "0563C1", "954F72"].iter().filter_map(|h| hex_color(h)).collect()
}

fn hex_color(h: &str) -> Option<Color> {
    let h = h.trim();
    let h = if h.len() == 8 { &h[2..] } else { h };
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(Color((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// The 64 colours older workbooks name by number.
const INDEXED: [u32; 64] = [
    0x000000, 0xFFFFFF, 0xFF0000, 0x00FF00, 0x0000FF, 0xFFFF00, 0xFF00FF, 0x00FFFF, 0x000000, 0xFFFFFF, 0xFF0000, 0x00FF00, 0x0000FF, 0xFFFF00, 0xFF00FF, 0x00FFFF, 0x800000, 0x008000, 0x000080, 0x808000, 0x800080, 0x008080, 0xC0C0C0, 0x808080, 0x9999FF, 0x993366, 0xFFFFCC, 0xCCFFFF, 0x660066, 0xFF8080, 0x0066CC, 0xCCCCFF, 0x000080, 0xFF00FF, 0xFFFF00, 0x00FFFF, 0x800080, 0x800000, 0x008080, 0x0000FF, 0x00CCFF, 0xCCFFFF, 0xCCFFCC, 0xFFFF99, 0x99CCFF, 0xFF99CC, 0xCC99FF, 0xFFCC99, 0x3366FF, 0x33CCCC, 0x99CC00, 0xFFCC00, 0xFF9900, 0xFF6600, 0x666699, 0x969696, 0x003366, 0x339966, 0x003300, 0x333300, 0x993300, 0x993366, 0x333399, 0x333333,
];

/// A `color` element: by RGB, theme (with tint) or old number; `None` for
/// "automatic".
fn color_of(c: &Elem, theme: &[Color]) -> Option<Color> {
    let base = if let Some(rgb) = c.attr("rgb") {
        hex_color(rgb)?
    } else if let Some(t) = c.attr_i("theme") {
        *theme.get(t as usize)?
    } else {
        let v = *INDEXED.get(c.attr_i("indexed")? as usize)?;
        Color((v >> 16) as u8, (v >> 8) as u8, v as u8)
    };
    let tint = c.attr_f("tint").unwrap_or(0.0);
    Some(if tint == 0.0 { base } else { tinted(base, tint) })
}

/// Excel's tint: towards white when positive, towards black when negative.
fn tinted(c: Color, tint: f32) -> Color {
    let f = |v: u8| {
        let v = v as f32;
        let out = if tint < 0.0 { v * (1.0 + tint) } else { v + (255.0 - v) * tint };
        out.round().clamp(0.0, 255.0) as u8
    };
    Color(f(c.0), f(c.1), f(c.2))
}

// ---------------------------------------------------------------------------
// Styles

#[derive(Clone, Default)]
struct Font {
    name: Option<String>,
    size: Option<f32>,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<Color>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum HAlign {
    #[default]
    General,
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Clone, Default)]
struct Xf {
    num_fmt: u32,
    font: usize,
    fill: Option<Color>,
    border: BorderFill,
    halign: HAlign,
    valign: VAlign,
    /// 자동 줄 바꿈: long words wrap in the cell instead of running on.
    wrap: bool,
}

#[derive(Default)]
struct Styles {
    formats: HashMap<u32, String>,
    fonts: Vec<Font>,
    xfs: Vec<Xf>,
}

impl Styles {
    fn read(st: &Elem, theme: &[Color]) -> Styles {
        let formats = st
            .find("numFmts")
            .into_iter()
            .flat_map(|n| n.children_named("numFmt"))
            .filter_map(|n| Some((n.attr_i("numFmtId")? as u32, n.attr("formatCode")?.to_string())))
            .collect();
        let fonts = st
            .find("fonts")
            .into_iter()
            .flat_map(|f| f.children_named("font"))
            .map(|f| {
                let on = |n: &str| f.child(n).is_some_and(|e| !matches!(e.attr("val"), Some("0" | "false")));
                Font {
                    name: f.child("name").and_then(|n| n.attr("val")).map(str::to_string),
                    size: f.child("sz").and_then(|n| n.attr_f("val")),
                    bold: on("b"),
                    italic: on("i"),
                    underline: f.child("u").is_some_and(|u| u.attr("val") != Some("none")),
                    strike: on("strike"),
                    color: f.child("color").and_then(|c| color_of(c, theme)),
                }
            })
            .collect();
        let fills: Vec<Option<Color>> = st
            .find("fills")
            .into_iter()
            .flat_map(|f| f.children_named("fill"))
            .map(|f| {
                let p = f.child("patternFill")?;
                if matches!(p.attr("patternType"), None | Some("none")) {
                    return None;
                }
                p.child("fgColor").and_then(|c| color_of(c, theme)).or_else(|| p.child("bgColor").and_then(|c| color_of(c, theme)))
            })
            .collect();
        let borders: Vec<BorderFill> = st
            .find("borders")
            .into_iter()
            .flat_map(|b| b.children_named("border"))
            .map(|b| {
                let side = |n: &str| b.child(n).map(|e| border(e, theme)).unwrap_or_default();
                BorderFill { left: side("left"), right: side("right"), top: side("top"), bottom: side("bottom"), fill: None }
            })
            .collect();
        let xfs = st
            .find("cellXfs")
            .into_iter()
            .flat_map(|x| x.children_named("xf"))
            .map(|x| {
                let a = x.child("alignment");
                let halign = match a.and_then(|a| a.attr("horizontal")) {
                    Some("left") => HAlign::Left,
                    Some("center" | "centerContinuous") => HAlign::Center,
                    Some("right") => HAlign::Right,
                    Some("justify" | "distributed") => HAlign::Justify,
                    _ => HAlign::General,
                };
                let valign = match a.and_then(|a| a.attr("vertical")) {
                    Some("top") => VAlign::Top,
                    Some("center" | "justify" | "distributed") => VAlign::Center,
                    _ => VAlign::Bottom,
                };
                let at = |n: &str| x.attr_i(n).unwrap_or(0).max(0) as usize;
                Xf {
                    num_fmt: at("numFmtId") as u32,
                    font: at("fontId"),
                    fill: fills.get(at("fillId")).copied().flatten(),
                    border: borders.get(at("borderId")).cloned().unwrap_or_default(),
                    halign,
                    valign,
                    wrap: a.is_some_and(|a| matches!(a.attr("wrapText"), Some("1" | "true"))),
                }
            })
            .collect();
        Styles { formats, fonts, xfs }
    }

    fn xf(&self, s: usize) -> Xf {
        self.xfs.get(s).cloned().unwrap_or_default()
    }

    /// The format code of a cell style: the workbook's own, or one of
    /// Excel's built-in ones (as Korean Excel shows them).
    fn format(&self, id: u32) -> &str {
        if let Some(f) = self.formats.get(&id) {
            return f;
        }
        match id {
            1 => "0",
            2 => "0.00",
            3 => "#,##0",
            4 => "#,##0.00",
            9 => "0%",
            10 => "0.00%",
            11 => "0.00E+00",
            14 | 27..=31 | 50..=58 => "yyyy-mm-dd",
            15 => "d-mmm-yy",
            16 => "d-mmm",
            17 => "mmm-yy",
            18 => "h:mm AM/PM",
            19 => "h:mm:ss AM/PM",
            20 => "h:mm",
            21 => "h:mm:ss",
            22 => "yyyy-mm-dd h:mm",
            37 => "#,##0 ;(#,##0)",
            38 => "#,##0 ;[Red](#,##0)",
            39 => "#,##0.00;(#,##0.00)",
            40 => "#,##0.00;[Red](#,##0.00)",
            45 => "mm:ss",
            46 => "[h]:mm:ss",
            47 => "mm:ss.0",
            48 => "##0.0E+0",
            49 => "@",
            _ => "General",
        }
    }
}

fn border(e: &Elem, theme: &[Color]) -> Border {
    let (kind, width) = match e.attr("style") {
        None | Some("none") => return Border::default(),
        Some("hair") => (LineKind::Solid, 0.25),
        Some("thin") => (LineKind::Solid, 0.5),
        Some("medium") => (LineKind::Solid, 1.0),
        Some("thick") => (LineKind::Solid, 1.5),
        Some("double") => (LineKind::Double, 1.0),
        Some("dotted") => (LineKind::Dot, 0.5),
        Some("mediumDashed" | "mediumDashDot" | "mediumDashDotDot" | "slantDashDot") => (LineKind::Dash, 1.0),
        Some(_) => (LineKind::Dash, 0.5),
    };
    let color = e.child("color").and_then(|c| color_of(c, theme)).unwrap_or(Color::BLACK);
    Border { kind, width, color }
}

// ---------------------------------------------------------------------------
// Values as Excel shows them

/// A number in a format code: dates and times, thousands, decimals,
/// percent, and the words around them.
fn format_number(v: f64, code: &str) -> String {
    let sections: Vec<&str> = split_sections(code);
    let (code, v) = match sections.len() {
        n if n >= 2 && v < 0.0 => (sections[1], -v),
        n if n >= 3 && v == 0.0 => (sections[2], v),
        _ => (sections[0], v),
    };
    let plain = strip_brackets(code);
    if plain.trim().is_empty() || plain.eq_ignore_ascii_case("general") {
        return general(v);
    }
    if plain.trim() == "@" {
        return general(v);
    }
    if is_date(&plain) {
        return format_date(v, &plain, code);
    }
    // Words around the number ("원", "개", "₩") stay as they are.
    let (lit_before, num, lit_after) = split_number(&plain);
    if num.is_empty() {
        return literal(&plain);
    }
    let percent = plain.contains('%');
    let v = if percent { v * 100.0 } else { v };
    let sci = num.to_ascii_uppercase().contains('E');
    let body = if sci {
        let decimals = num.split('.').nth(1).map_or(0, |d| d.chars().take_while(|c| *c == '0' || *c == '#').count());
        format!("{:.*E}", decimals, v).replace('E', "E+").replace("E+-", "E-")
    } else {
        let decimals = num.split('.').nth(1).map_or(0, |d| d.chars().filter(|c| matches!(c, '0' | '#' | '?')).count());
        let grouped = num.split('.').next().unwrap_or("").contains(',');
        // Halves round away from zero, as Excel does.
        let scale = 10f64.powi(decimals as i32);
        let mut s = format!("{:.*}", decimals, (v.abs() * scale).round() / scale);
        // Optional decimal places (#) drop trailing zeros.
        if let Some(d) = num.split('.').nth(1) {
            let needed = d.chars().filter(|c| *c == '0').count();
            while s.contains('.') && s.len() > s.find('.').unwrap() + 1 + needed && s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        if grouped {
            s = group(&s);
        }
        if v < 0.0 && sections.len() < 2 {
            s.insert(0, '-');
        }
        s
    };
    format!("{}{}{}", literal(&lit_before), body, literal(&lit_after))
}

fn split_sections(code: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (i, c) in code.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                out.push(&code[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&code[start..]);
    out
}

/// A format code without `[Red]`, `[$-412]` and such (an elapsed `[h]` is
/// kept as `h`).
fn strip_brackets(code: &str) -> String {
    let mut out = String::new();
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            let inner: String = chars.by_ref().take_while(|c| *c != ']').collect();
            let l = inner.to_ascii_lowercase();
            if l.chars().all(|c| matches!(c, 'h' | 'm' | 's')) {
                out.push_str(&inner);
            } else if let Some(sym) = inner.strip_prefix('$') {
                // [$₩-412]: the currency sign before the dash.
                out.push_str(sym.split('-').next().unwrap_or(""));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The text of the literal parts: quoted words and `\x` kept, `_x` (room
/// for a character) and `*x` (fill) dropped.
fn literal(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => out.push(c),
            '\\' => out.extend(chars.next()),
            '_' | '*' => {
                chars.next();
            }
            '%' => out.push('%'),
            _ => out.push(c),
        }
    }
    out
}

/// The literal text before the number, the number pattern, and after.
fn split_number(code: &str) -> (String, String, String) {
    let is_num = |c: char| matches!(c, '0' | '#' | '?' | ',' | '.' | 'E' | 'e' | '+' | '-');
    let chars: Vec<char> = code.chars().collect();
    let mut quoted = false;
    let (mut start, mut end) = (None, 0);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            quoted = !quoted;
        } else if c == '\\' || c == '_' || c == '*' {
            i += 1;
        } else if !quoted && matches!(c, '0' | '#' | '?') {
            if start.is_none() {
                start = Some(i);
            }
            end = i + 1;
            while end < chars.len() && is_num(chars[end]) {
                end += 1;
            }
            break;
        }
        i += 1;
    }
    let Some(s) = start else { return (code.to_string(), String::new(), String::new()) };
    (chars[..s].iter().collect(), chars[s..end].iter().collect(), chars[end..].iter().collect())
}

fn group(s: &str) -> String {
    let (int, frac) = match s.find('.') {
        Some(i) => (&s[..i], &s[i..]),
        None => (s, ""),
    };
    let digits: Vec<char> = int.chars().collect();
    let mut out = String::new();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*c);
    }
    out + frac
}

/// Excel's "General": whole numbers as they are, others to 10 significant
/// digits without trailing zeros.
fn general(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    if v.abs() >= 1e11 || (v != 0.0 && v.abs() < 1e-9) {
        return format!("{v:.5E}").replace('E', "E+").replace("E+-", "E-");
    }
    let digits = 10 - (v.abs().log10().floor() as i32 + 1).max(0);
    let mut s = format!("{:.*}", digits.max(0) as usize, v);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

fn is_date(code: &str) -> bool {
    let mut quoted = false;
    for c in literal_free(code).chars() {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(c.to_ascii_lowercase(), 'y' | 'd' | 'h' | 's') {
            return true;
        }
    }
    // "mm" alone (no y, d, h, s) is a month only when nothing numeric is near.
    !code.contains(['0', '#']) && code.to_ascii_lowercase().contains('m') && !code.contains('"')
}

/// The code with quoted words and escaped characters removed.
fn literal_free(code: &str) -> String {
    let mut out = String::new();
    let mut quoted = false;
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            '\\' => {
                chars.next();
            }
            _ if !quoted => out.push(c),
            _ => {}
        }
    }
    out
}

/// A date serial (days since 1899-12-30, Excel's 1900 system) in a date or
/// time code.
fn format_date(v: f64, code: &str, raw: &str) -> String {
    let days = v.floor() as i64;
    let secs = ((v - v.floor()) * 86400.0).round() as i64;
    let (y, mo, d) = civil(days);
    let (mut h, mi, s) = (secs / 3600, (secs / 60) % 60, secs % 60);
    let elapsed_h = raw.contains("[h]") || raw.contains("[hh]");
    if elapsed_h {
        h += days * 24;
    }
    let ampm = code.to_ascii_uppercase().contains("AM/PM") || code.contains("오전/오후");
    let weekdays = ["일", "월", "화", "수", "목", "금", "토"];
    let weekday = weekdays[((days + 6).rem_euclid(7)) as usize];
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut last_was_hour = false;
    let mut quoted = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            quoted = !quoted;
            i += 1;
            continue;
        }
        if quoted {
            out.push(c);
            i += 1;
            continue;
        }
        if c == '\\' {
            if let Some(n) = chars.get(i + 1) {
                out.push(*n);
            }
            i += 2;
            continue;
        }
        if c == '_' || c == '*' {
            i += 2;
            continue;
        }
        let run = chars[i..].iter().take_while(|x| x.eq_ignore_ascii_case(&c)).count();
        let lc = c.to_ascii_lowercase();
        let rest: String = chars[i..].iter().collect::<String>().to_ascii_uppercase();
        if rest.starts_with("AM/PM") {
            out.push_str(if h % 24 < 12 { "AM" } else { "PM" });
            i += 5;
            continue;
        }
        if chars[i..].iter().collect::<String>().starts_with("오전/오후") {
            out.push_str(if h % 24 < 12 { "오전" } else { "오후" });
            i += 5;
            continue;
        }
        match lc {
            'y' => out.push_str(&if run <= 2 { format!("{:02}", y % 100) } else { format!("{y}") }),
            'm' => {
                // Minutes after an hour or before seconds; else the month.
                let next_s = chars[i + run..].iter().find(|x| x.is_ascii_alphabetic()).is_some_and(|x| x.eq_ignore_ascii_case(&'s'));
                if (last_was_hour || next_s) && run <= 2 {
                    out.push_str(&if run == 2 { format!("{mi:02}") } else { format!("{mi}") });
                } else {
                    match run {
                        1 => out.push_str(&mo.to_string()),
                        2 => out.push_str(&format!("{mo:02}")),
                        _ => out.push_str(months[(mo - 1) as usize]),
                    }
                }
            }
            'd' => match run {
                1 => out.push_str(&d.to_string()),
                2 => out.push_str(&format!("{d:02}")),
                _ => out.push_str(weekday),
            },
            'a' if run >= 3 => out.push_str(weekday),
            'h' => {
                let hh = if ampm && !elapsed_h { (h % 12 + 11) % 12 + 1 } else if elapsed_h { h } else { h % 24 };
                out.push_str(&if run >= 2 { format!("{hh:02}") } else { format!("{hh}") });
            }
            's' => out.push_str(&if run >= 2 { format!("{s:02}") } else { format!("{s}") }),
            _ => {
                out.push(c);
                i += 1;
                if !c.is_whitespace() && c != ':' {
                    last_was_hour = false;
                }
                continue;
            }
        }
        last_was_hour = lc == 'h';
        i += run;
    }
    out
}

/// Year, month, day of a date serial (1900 system; serial 60 is Excel's
/// made-up 1900-02-29).
fn civil(serial: i64) -> (i64, i64, i64) {
    if serial == 60 {
        return (1900, 2, 29);
    }
    let days = if serial < 60 { serial + 1 } else { serial };
    // Days from 1899-12-31 → from 1970-01-01, then Howard Hinnant's civil_from_days.
    let z = days - 25568 - 1 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ---------------------------------------------------------------------------
// A sheet

enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
}

struct CellIn {
    value: Option<Value>,
    style: usize,
}

/// A cell's room from its left and right lines: as on Excel's screen, and
/// as given on paper (pt). Word gives 5.4.
const PAD_EXCEL: f32 = 1.5;
const PAD_ROOMY: f32 = 4.0;
/// A cell's room above and below its text (pt); the row grows for it.
const PAD_TOP: f32 = 2.0;

struct Sheet {
    cells: HashMap<(usize, usize), CellIn>,
    merges: Vec<(usize, usize, usize, usize)>,
    col_widths: HashMap<usize, f32>,
    hidden_cols: Vec<usize>,
    row_heights: HashMap<usize, f32>,
    hidden_rows: Vec<usize>,
    default_col: f32,
    default_row: f32,
    /// Lines around every cell: printed gridlines (Page Setup), or, for a
    /// sheet that draws no borders of its own, the ones Excel shows on screen.
    grid: bool,
    /// Excel shows its gridlines on screen (View > 눈금선; on unless turned off).
    screen_grid: bool,
    /// The grid stands in for Excel's screen gridlines: light grey, not black.
    soft_grid: bool,
    landscape: bool,
    /// Left, right, top, bottom, in points.
    margins: Option<[f32; 4]>,
}

/// "B12" → (row 11, column 1).
fn cell_ref(r: &str) -> Option<(usize, usize)> {
    let r = r.trim().trim_start_matches('$');
    let letters: String = r.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits = r[letters.len()..].trim_start_matches('$');
    if letters.is_empty() {
        return None;
    }
    let col = letters.to_ascii_uppercase().bytes().fold(0usize, |a, b| a * 26 + (b - b'A' + 1) as usize) - 1;
    let row = digits.parse::<usize>().ok()?.checked_sub(1)?;
    Some((row, col))
}

/// Excel's column width (characters of the default font) in points.
fn col_points(chars: f32) -> f32 {
    let px = ((256.0 * chars + (128.0f32 / 7.0).trunc()) / 256.0 * 7.0).trunc();
    px * 0.75
}

impl Sheet {
    fn read(ws: &Elem, strings: &[String]) -> Sheet {
        let fmt = ws.child("sheetFormatPr");
        let default_row = fmt.and_then(|f| f.attr_f("defaultRowHeight")).unwrap_or(15.0);
        let default_col = col_points(fmt.and_then(|f| f.attr_f("defaultColWidth")).unwrap_or_else(|| fmt.and_then(|f| f.attr_f("baseColWidth")).unwrap_or(8.0) + 0.43));
        let mut col_widths = HashMap::new();
        let mut hidden_cols = Vec::new();
        for c in ws.child("cols").into_iter().flat_map(|c| c.children_named("col")) {
            let (min, max) = (c.attr_i("min").unwrap_or(1).max(1) as usize, c.attr_i("max").unwrap_or(1).max(1) as usize);
            for i in min - 1..max.min(MAX_COLS + 1000) {
                if matches!(c.attr("hidden"), Some("1" | "true")) {
                    hidden_cols.push(i);
                } else if let Some(w) = c.attr_f("width") {
                    col_widths.insert(i, col_points(w));
                }
            }
        }
        let mut cells = HashMap::new();
        let mut row_heights = HashMap::new();
        let mut hidden_rows = Vec::new();
        let mut next_row = 0;
        for row in ws.child("sheetData").into_iter().flat_map(|d| d.children_named("row")) {
            let r = row.attr_i("r").map(|r| (r.max(1) - 1) as usize).unwrap_or(next_row);
            next_row = r + 1;
            if matches!(row.attr("hidden"), Some("1" | "true")) {
                hidden_rows.push(r);
            }
            if let Some(h) = row.attr_f("ht") {
                row_heights.insert(r, h);
            }
            let row_style = row.attr_i("s").filter(|_| matches!(row.attr("customFormat"), Some("1" | "true")));
            let mut next_col = 0;
            for c in row.children_named("c") {
                let (_, col) = c.attr("r").and_then(cell_ref).unwrap_or((r, next_col));
                next_col = col + 1;
                let style = c.attr_i("s").or(row_style).unwrap_or(0).max(0) as usize;
                let v = c.child("v").map(|v| v.text());
                let value = match c.attr("t") {
                    Some("s") => v.and_then(|v| v.trim().parse::<usize>().ok()).and_then(|i| strings.get(i).cloned()).map(Value::Text),
                    Some("inlineStr") => c.child("is").map(rich_text).map(Value::Text),
                    Some("str" | "e") => v.map(Value::Text),
                    Some("b") => v.map(|v| Value::Bool(v.trim() == "1")),
                    _ => v.and_then(|v| v.trim().parse::<f64>().ok()).map(Value::Number),
                };
                cells.insert((r, col), CellIn { value, style });
            }
        }
        let merges = ws
            .child("mergeCells")
            .into_iter()
            .flat_map(|m| m.children_named("mergeCell"))
            .filter_map(|m| {
                let (a, b) = m.attr("ref")?.split_once(':')?;
                let (r0, c0) = cell_ref(a)?;
                let (r1, c1) = cell_ref(b)?;
                Some((r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1)))
            })
            .collect();
        let grid = ws.child("printOptions").is_some_and(|p| matches!(p.attr("gridLines"), Some("1" | "true")));
        let screen_grid = !ws.child("sheetViews").and_then(|v| v.child("sheetView")).is_some_and(|v| matches!(v.attr("showGridLines"), Some("0" | "false")));
        let landscape = ws.child("pageSetup").is_some_and(|p| p.attr("orientation") == Some("landscape"));
        let margins = ws.child("pageMargins").map(|m| {
            let at = |n: &str, d: f32| m.attr_f(n).unwrap_or(d) * 72.0;
            [at("left", 0.7), at("right", 0.7), at("top", 0.75), at("bottom", 0.75)]
        });
        Sheet { cells, merges, col_widths, hidden_cols, row_heights, hidden_rows, default_col, default_row, grid, screen_grid, soft_grid: false, landscape, margins }
    }

    /// Rows and columns past the limits in a sheet.
    fn cut(ws: &Elem) -> (usize, usize) {
        let mut rows = 0;
        let mut cols = 0;
        for row in ws.child("sheetData").into_iter().flat_map(|d| d.children_named("row")) {
            let r = row.attr_i("r").unwrap_or(0).max(0) as usize;
            if r > MAX_ROWS && row.children_named("c").any(|c| c.child("v").is_some() || c.child("is").is_some()) {
                rows += 1;
            }
            for c in row.children_named("c") {
                if let Some((_, col)) = c.attr("r").and_then(cell_ref)
                    && col >= MAX_COLS
                    && (c.child("v").is_some() || c.child("is").is_some())
                {
                    cols = cols.max(col + 1 - MAX_COLS);
                }
            }
        }
        (rows, cols)
    }

    fn in_merge(&self, r: usize, c: usize) -> bool {
        self.merges.iter().any(|m| r >= m.0 && r <= m.2 && c >= m.1 && c <= m.3)
    }

    /// How many columns a cell's words take: as in Excel, words that do not
    /// wrap run on over the empty cells to their right (none with a fill,
    /// border or merge), so a note in a narrow column stays on one line.
    fn spill(&self, r: usize, c: usize, cols: &[usize], styles: &Styles, covered: &mut std::collections::HashSet<(usize, usize)>) -> usize {
        let Some(cell) = self.cells.get(&(r, c)) else { return 1 };
        let Some(Value::Text(t)) = &cell.value else { return 1 };
        let xf = styles.xf(cell.style);
        // Not over lined cells (a CSV's lines would go).
        if self.grid || t.is_empty() || t.contains('\n') || xf.wrap || !matches!(xf.halign, HAlign::General | HAlign::Left) || xf.border.right.visible() {
            return 1;
        }
        let Some(at) = cols.iter().position(|x| *x == c) else { return 1 };
        let mut n = 1;
        for &next in &cols[at + 1..] {
            let free = !self.in_merge(r, next)
                && self.cells.get(&(r, next)).is_none_or(|o| {
                    let x = styles.xf(o.style);
                    o.value.as_ref().is_none_or(|v| matches!(v, Value::Text(t) if t.is_empty())) && x.fill.is_none() && x.border.is_blank()
                });
            if !free {
                break;
            }
            covered.insert((r, next));
            n += 1;
        }
        n
    }

    /// Whether a cell shows anything on paper: a value, a fill or a border.
    fn shows(&self, c: &CellIn, styles: &Styles) -> bool {
        if c.value.as_ref().is_some_and(|v| !matches!(v, Value::Text(t) if t.is_empty())) {
            return true;
        }
        let xf = styles.xf(c.style);
        xf.fill.is_some() || !xf.border.is_blank()
    }

    fn into_section(mut self, doc: &mut Document, styles: &Styles, title: Option<&str>) -> Section {
        // The printed area: from the first to the last cell that shows.
        let used: Vec<(usize, usize)> = self.cells.iter().filter(|(_, c)| self.shows(c, styles)).map(|(k, _)| *k).collect();
        // A sheet that draws (almost) no borders of its own is read on
        // Excel's screen by its gridlines: without them its table would be
        // bare. A sheet with its own lines keeps just those (its author drew
        // what is to be printed).
        if !self.grid && self.screen_grid {
            let lined = used
                .iter()
                .filter(|k| {
                    let b = styles.xf(self.cells[*k].style).border;
                    [b.left, b.right, b.top, b.bottom].iter().any(|x| x.visible())
                })
                .count();
            if lined * 10 < used.len() {
                self.grid = true;
                self.soft_grid = true;
            }
        }
        let mut page = Page::default();
        if self.landscape {
            std::mem::swap(&mut page.width, &mut page.height);
        }
        if let Some([l, r, t, b]) = self.margins {
            (page.left, page.right, page.top, page.bottom) = (l, r, t, b);
            page.header = (t * 0.4).max(10.0);
            page.footer = (b * 0.4).max(10.0);
        }
        let mut blocks = Vec::new();
        let plain_ps = intern(&mut doc.para_styles, ParaStyle { line: LineSpacing::Percent(100.0), ..Default::default() });
        if let Some(t) = title {
            let cs = intern(&mut doc.char_styles, CharStyle { size: 13.0, bold: true, ..Default::default() });
            let ps = intern(&mut doc.para_styles, ParaStyle { after: 6.0, line: LineSpacing::Percent(130.0), keep_with_next: true, ..Default::default() });
            let mut p = Para::new(ps);
            p.runs.push(Run::text(t, cs));
            blocks.push(Block::Para(p));
        }
        if used.is_empty() {
            blocks.push(Block::Para(Para::new(plain_ps)));
            return Section { page, blocks, ..Default::default() };
        }
        let mut r0 = used.iter().map(|k| k.0).min().unwrap();
        let mut c0 = used.iter().map(|k| k.1).min().unwrap();
        let mut r1 = used.iter().map(|k| k.0).max().unwrap();
        let mut c1 = used.iter().map(|k| k.1).max().unwrap();
        for &(a, b, c, d) in &self.merges {
            if used.iter().any(|&(r, col)| r >= a && r <= c && col >= b && col <= d) {
                r0 = r0.min(a);
                c0 = c0.min(b);
                r1 = r1.max(c);
                c1 = c1.max(d);
            }
        }
        r1 = r1.min(r0 + MAX_ROWS - 1);
        c1 = c1.min(c0 + MAX_COLS - 1);
        let rows: Vec<usize> = (r0..=r1).filter(|r| !self.hidden_rows.contains(r)).collect();
        let cols: Vec<usize> = (c0..=c1).filter(|c| !self.hidden_cols.contains(c)).collect();
        if rows.is_empty() || cols.is_empty() {
            blocks.push(Block::Para(Para::new(plain_ps)));
            return Section { page, blocks, ..Default::default() };
        }
        let mut widths: Vec<f32> = cols.iter().map(|c| self.col_widths.get(c).copied().unwrap_or(self.default_col)).collect();
        let mut heights: Vec<f32> = rows.iter().map(|r| self.row_heights.get(r).copied().unwrap_or(self.default_row)).collect();
        // Too wide for the paper as Excel has it: sideways.
        if widths.iter().sum::<f32>() > page.text_width() && page.width < page.height {
            std::mem::swap(&mut page.width, &mut page.height);
        }
        // Excel's cells keep about two pixels from their lines, tight on
        // paper: more room each side, the columns that much wider so their
        // text has the room it had (a sheet that then no longer fits is
        // shrunk a little more for it, below).
        let pad = PAD_ROOMY;
        for w in &mut widths {
            *w += 2.0 * (pad - PAD_EXCEL);
        }
        // Still too wide: shrunk (letters too).
        let total: f32 = widths.iter().sum();
        let k = (page.text_width() / total).min(1.0);
        for w in &mut widths {
            *w *= k;
        }
        for h in &mut heights {
            *h *= k;
        }
        let row_at: HashMap<usize, usize> = rows.iter().enumerate().map(|(i, r)| (*r, i)).collect();
        let col_at: HashMap<usize, usize> = cols.iter().enumerate().map(|(i, c)| (*c, i)).collect();
        // Printed gridlines are black hairlines; screen ones a light grey.
        let g = if self.soft_grid { Border { color: Color(191, 191, 191), ..Border::solid(0.5) } } else { Border::solid(0.25) };
        let grid_bf = BorderFill { left: g, right: g, top: g, bottom: g, fill: None };
        let mut covered = std::collections::HashSet::new();
        let mut cells = Vec::new();
        for &r in &rows {
            for &c in &cols {
                if covered.contains(&(r, c)) {
                    continue;
                }
                // A merged area starting here: as many shown rows and columns as it covers.
                let merge = self.merges.iter().find(|m| m.0 == r && m.1 == c).copied();
                let (span_r, span_c) = match merge {
                    Some((a, b, cc, d)) => {
                        for rr in a..=cc {
                            for cc2 in b..=d {
                                covered.insert((rr, cc2));
                            }
                        }
                        (rows.iter().filter(|x| **x >= a && **x <= cc).count().max(1), cols.iter().filter(|x| **x >= b && **x <= d).count().max(1))
                    }
                    None => {
                        // Inside a merge that starts on a hidden row or column: left to it.
                        if self.in_merge(r, c) {
                            continue;
                        }
                        (1, self.spill(r, c, &cols, styles, &mut covered))
                    }
                };
                let cell = self.cells.get(&(r, c));
                let xf = styles.xf(cell.map_or(0, |c| c.style));
                // A merged area's borders: its own corner cell's, plus the far sides' from the far cells.
                let mut bf = xf.border.clone();
                if let Some((a, b, cc, d)) = merge {
                    let far = |rr: usize, col: usize| styles.xf(self.cells.get(&(rr, col)).map_or(0, |c| c.style)).border;
                    let right = far(a, d).right;
                    let bottom = far(cc, b).bottom;
                    if right.visible() {
                        bf.right = right;
                    }
                    if bottom.visible() {
                        bf.bottom = bottom;
                    }
                }
                if self.grid {
                    for (side, g) in [(&mut bf.left, grid_bf.left), (&mut bf.right, grid_bf.right), (&mut bf.top, grid_bf.top), (&mut bf.bottom, grid_bf.bottom)] {
                        if !side.visible() {
                            *side = g;
                        }
                    }
                }
                bf.fill = xf.fill;
                let bf = intern(&mut doc.border_fills, bf);
                let para = cell_para(doc, cell, &xf, styles, k);
                cells.push(Cell { row: row_at[&r], col: col_at[&c], rows: span_r, cols: span_c, blocks: vec![Block::Para(para)], bf, valign: xf.valign, margin: [pad * k, pad * k, PAD_TOP * k, PAD_TOP * k] });
            }
        }
        blocks.push(Block::Table(Table { col_widths: widths, row_heights: heights, cells, align: Align::Left, out_margin: [0.0; 4], repeat_header: false, inline: false, wrap: false }));
        blocks.push(Block::Para(Para::new(plain_ps)));
        Section { page, blocks, ..Default::default() }
    }
}

/// A cell's paragraph: its value as shown, in its font and alignment
/// (letters scaled by `k` with the sheet).
fn cell_para(doc: &mut Document, cell: Option<&CellIn>, xf: &Xf, styles: &Styles, k: f32) -> Para {
    let font = styles.fonts.get(xf.font).cloned().unwrap_or_default();
    let name = font.name.clone().unwrap_or_else(|| "맑은 고딕".into());
    let cs = CharStyle {
        font: name.clone(),
        latin: name,
        size: font.size.unwrap_or(11.0) * k,
        bold: font.bold,
        italic: font.italic,
        underline: font.underline,
        strike: font.strike,
        color: font.color.unwrap_or(Color::BLACK),
        ..Default::default()
    };
    let (text, number) = match cell.and_then(|c| c.value.as_ref()) {
        Some(Value::Text(t)) => (t.clone(), false),
        Some(Value::Number(v)) => (format_number(*v, styles.format(xf.num_fmt)), true),
        Some(Value::Bool(b)) => ((if *b { "TRUE" } else { "FALSE" }).to_string(), false),
        None => (String::new(), false),
    };
    let align = match xf.halign {
        HAlign::Left => Align::Left,
        HAlign::Center => Align::Center,
        HAlign::Right => Align::Right,
        HAlign::Justify => Align::Justify,
        HAlign::General if number => Align::Right,
        HAlign::General if matches!(cell.and_then(|c| c.value.as_ref()), Some(Value::Bool(_))) => Align::Center,
        HAlign::General => Align::Left,
    };
    // Lines as tall as the font makes them, as in Excel (한글's 100% is the
    // letter size only, and 맑은 고딕's tails would touch the cell's bottom).
    let ps = intern(&mut doc.para_styles, ParaStyle { align, line: LineSpacing::Multiple(1.0), ..Default::default() });
    let cs = intern(&mut doc.char_styles, cs);
    let mut p = Para::new(ps);
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            p.runs.push(Run { kind: RunKind::LineBreak, cs });
        }
        let line = line.trim_end_matches('\r');
        if !line.is_empty() {
            p.runs.push(Run::text(line, cs));
        }
    }
    p
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn numbers_and_dates_as_excel_shows_them() {
        assert_eq!(format_number(1234567.891, "#,##0"), "1,234,568");
        assert_eq!(format_number(1234.5, "#,##0.00"), "1,234.50");
        assert_eq!(format_number(0.256, "0.0%"), "25.6%");
        assert_eq!(format_number(15000.0, "#,##0\"원\""), "15,000원");
        assert_eq!(format_number(-5.0, "#,##0;[Red]-#,##0"), "-5");
        assert_eq!(format_number(3.0, "General"), "3");
        assert_eq!(format_number(0.1 + 0.2, "General"), "0.3");
        assert_eq!(format_number(45291.0, "yyyy-mm-dd"), "2023-12-31");
        assert_eq!(format_number(45292.5, "yyyy\"년\" m\"월\" d\"일\" h:mm"), "2024년 1월 1일 12:00");
        assert_eq!(format_number(45292.75, "h:mm AM/PM"), "6:00 PM");
        assert_eq!(format_number(45292.0, "mm/dd (aaa)"), "01/01 (월)");
        assert_eq!(format_number(1.0, "yyyy-mm-dd"), "1900-01-01");
        assert_eq!(format_number(61.0, "yyyy-mm-dd"), "1900-03-01");
        assert_eq!(format_number(1234.5, "[$₩-412]#,##0"), "₩1,235");
    }

    #[test]
    fn cell_names() {
        assert_eq!(cell_ref("A1"), Some((0, 0)));
        assert_eq!(cell_ref("AB12"), Some((11, 27)));
        assert_eq!(cell_ref("$C$3"), Some((2, 2)));
    }

    /// A small workbook written by hand: two sheets (one hidden), shared
    /// strings, a merged title, a bordered and filled header, numbers in
    /// formats, a hidden column and a formula's saved value.
    pub(crate) fn workbook() -> Vec<u8> {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        let mut put = |name: &str, s: &str| {
            z.start_file(name, o).unwrap();
            z.write_all(s.as_bytes()).unwrap();
        };
        put("xl/workbook.xml", r#"<workbook xmlns:r="r"><sheets><sheet name="견적" sheetId="1" r:id="rId1"/><sheet name="숨김" sheetId="2" state="hidden" r:id="rId2"/><sheet name="메모" sheetId="3" r:id="rId3"/></sheets></workbook>"#);
        put("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Target="/xl/worksheets/sheet3.xml"/></Relationships>"#);
        put("xl/sharedStrings.xml", r#"<sst><si><t>견적서</t></si><si><t>품목</t></si><si><t>금액</t></si><si><r><t>철근</t></r><r><t> D13</t></r></si><si><t>숨은 값</t></si></sst>"#);
        put(
            "xl/styles.xml",
            r##"<styleSheet><numFmts><numFmt numFmtId="164" formatCode="#,##0&quot;원&quot;"/></numFmts>
            <fonts><font><sz val="11"/><name val="맑은 고딕"/></font><font><b/><sz val="16"/><color rgb="FF0000FF"/><name val="맑은 고딕"/></font></fonts>
            <fills><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFFF00"/></patternFill></fill></fills>
            <borders><border/><border><left style="thin"/><right style="thin"/><top style="medium"/><bottom style="double"/></border></borders>
            <cellXfs><xf/><xf fontId="1"><alignment horizontal="center" vertical="center"/></xf><xf fillId="2" borderId="1"/><xf numFmtId="164" borderId="1"/></cellXfs></styleSheet>"##,
        );
        put(
            "xl/worksheets/sheet1.xml",
            r#"<worksheet><cols><col min="2" max="2" width="20" customWidth="1"/><col min="3" max="3" hidden="1"/></cols><sheetData>
            <row r="2" ht="30"><c r="B2" s="1" t="s"><v>0</v></c></row>
            <row r="3"><c r="B3" s="2" t="s"><v>1</v></c><c r="C3" t="s"><v>4</v></c><c r="D3" s="2" t="s"><v>2</v></c></row>
            <row r="4"><c r="B4" t="s"><v>3</v></c><c r="D4" s="3"><f>SUM(1,2)</f><v>1500000</v></c></row>
            </sheetData><mergeCells><mergeCell ref="B2:D2"/></mergeCells><pageSetup orientation="portrait"/></worksheet>"#,
        );
        put("xl/worksheets/sheet2.xml", r#"<worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>보이면 안 됨</t></is></c></row></sheetData></worksheet>"#);
        put("xl/worksheets/sheet3.xml", r#"<worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>메모 한 줄</t></is></c><c r="B1" t="b"><v>1</v></c></row></sheetData></worksheet>"#);
        z.finish().unwrap().into_inner()
    }

    /// One sheet of plain numbers and words, no borders, with `view` as
    /// its sheetView's attributes.
    fn plain_sheet(view: &str) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        let mut put = |name: &str, s: &str| {
            z.start_file(name, o).unwrap();
            z.write_all(s.as_bytes()).unwrap();
        };
        put("xl/workbook.xml", r#"<workbook xmlns:r="r"><sheets><sheet name="가계부" sheetId="1" r:id="rId1"/></sheets></workbook>"#);
        put("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#);
        put("xl/styles.xml", r#"<styleSheet><fonts><font><sz val="10"/></font></fonts><fills><fill/></fills><borders><border/></borders><cellXfs><xf/></cellXfs></styleSheet>"#);
        put(
            "xl/worksheets/sheet1.xml",
            &format!(
                r#"<worksheet><sheetViews><sheetView {view} workbookViewId="0"/></sheetViews><sheetData>
                <row r="1"><c r="A1" t="inlineStr"><is><t>식비</t></is></c><c r="B1"><v>600000</v></c></row>
                <row r="2"><c r="A2" t="inlineStr"><is><t>통신비</t></is></c><c r="B2"><v>150000</v></c></row>
                </sheetData></worksheet>"#
            ),
        );
        z.finish().unwrap().into_inner()
    }

    /// A sheet with no borders of its own gets Excel's screen gridlines, in
    /// grey; not when the sheet has them turned off; a sheet with its own
    /// borders keeps just those (the 견적 sheet: its bare cells stay bare).
    #[test]
    fn a_sheet_without_borders_gets_its_screen_grid() {
        let lines = |d: &Document| {
            let t = d.sections[0].blocks.iter().find_map(|b| if let Block::Table(t) = b { Some(t) } else { None }).unwrap();
            t.cells.iter().map(|c| d.border_fills[c.bf].left).collect::<Vec<_>>()
        };
        let d = read(&plain_sheet("")).unwrap();
        let l = lines(&d);
        assert!(l.iter().all(|b| b.visible() && b.color != Color::BLACK), "{l:?}");
        let d = read(&plain_sheet(r#"showGridLines="0""#)).unwrap();
        assert!(lines(&d).iter().all(|b| !b.visible()));
        let d = read(&workbook()).unwrap();
        assert!(lines(&d).iter().any(|b| !b.visible()));
    }

    fn cell_text(c: &Cell) -> String {
        let Block::Para(p) = &c.blocks[0] else { panic!() };
        p.plain_text()
    }

    #[test]
    fn a_workbook_opens_as_tables() {
        let d = read(&workbook()).unwrap();
        // Two visible sheets, each on its own pages, named over its table.
        assert_eq!(d.sections.len(), 2);
        let Block::Para(title) = &d.sections[0].blocks[0] else { panic!() };
        assert_eq!(title.plain_text(), "견적");
        let Block::Table(t) = &d.sections[0].blocks[1] else { panic!() };
        // B..D with C hidden: two columns; rows 2..4.
        assert_eq!(t.col_widths.len(), 2);
        assert_eq!(t.rows(), 3);
        // Excel's 105, and the room its cell is given on paper each side.
        assert!((t.col_widths[0] - (105.0 + 2.0 * (PAD_ROOMY - PAD_EXCEL))).abs() < 0.01, "{}", t.col_widths[0]);
        assert_eq!(t.cells[0].margin, [PAD_ROOMY, PAD_ROOMY, PAD_TOP, PAD_TOP]);
        assert_eq!(t.row_heights[0], 30.0);
        let at = |r: usize, c: usize| t.cells.iter().find(|x| x.row == r && x.col == c).unwrap();
        let top = at(0, 0);
        assert_eq!((top.rows, top.cols), (1, 2));
        assert_eq!(cell_text(top), "견적서");
        let Block::Para(p) = &top.blocks[0] else { panic!() };
        let cs = &d.char_styles[p.runs[0].cs];
        assert!(cs.bold && cs.size == 16.0 && cs.color == Color(0, 0, 255));
        assert_eq!(d.para_styles[p.ps].align, Align::Center);
        assert_eq!(top.valign, VAlign::Center);
        let head = at(1, 0);
        assert_eq!(cell_text(head), "품목");
        let bf = &d.border_fills[head.bf];
        assert_eq!(bf.fill, Some(Color(255, 255, 0)));
        assert_eq!(bf.bottom.kind, LineKind::Double);
        assert_eq!(cell_text(at(2, 0)), "철근 D13");
        assert_eq!(cell_text(at(2, 1)), "1,500,000원");
        let Block::Para(money) = &at(2, 1).blocks[0] else { panic!() };
        assert_eq!(d.para_styles[money.ps].align, Align::Right);
        // The second visible sheet.
        let Block::Table(t2) = &d.sections[1].blocks[1] else { panic!() };
        assert_eq!(cell_text(&t2.cells[0]), "메모 한 줄");
        assert_eq!(cell_text(&t2.cells[1]), "TRUE");
    }

    #[test]
    fn a_wide_sheet_turns_sideways_and_fits() {
        let row: String = (0..30).map(|c| format!(r#"<c r="{}1"><v>{c}</v></c>"#, col_name(c))).collect();
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        for (n, s) in [
            ("xl/workbook.xml", r#"<workbook><sheets><sheet name="넓음" id="rId1"/></sheets></workbook>"#.to_string()),
            ("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#.to_string()),
            ("xl/worksheets/sheet1.xml", format!(r#"<worksheet><sheetData><row r="1">{row}</row></sheetData></worksheet>"#)),
        ] {
            z.start_file(n, o).unwrap();
            z.write_all(s.as_bytes()).unwrap();
        }
        let d = read(&z.finish().unwrap().into_inner()).unwrap();
        let s = &d.sections[0];
        assert!(s.page.width > s.page.height);
        let Block::Table(t) = &s.blocks[0] else { panic!() };
        assert_eq!(t.col_widths.len(), 30);
        assert!(t.width() <= s.page.text_width() + 0.01);
    }

    fn col_name(c: usize) -> String {
        if c < 26 { ((b'A' + c as u8) as char).to_string() } else { format!("A{}", (b'A' + (c - 26) as u8) as char) }
    }
}
