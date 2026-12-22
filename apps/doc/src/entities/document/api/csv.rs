//! CSV and TSV files opened as documents: one table, as Excel would show
//! the rows, with thin lines around the cells (a CSV has no look of its
//! own). Saving goes to hwpx or docx.
//!
//! Korean CSVs come in two encodings: UTF-8 (often with a BOM) and, from
//! Excel's own "CSV (쉼표로 분리)", the Windows Korean code page (CP949).
//! Both are read; UTF-16 too (Excel's "유니코드 텍스트").

use crate::entities::document::model::Document;

/// The table of a CSV (`tab`: a TSV, cut by tabs).
pub fn read(bytes: &[u8], tab: bool) -> Result<Document, String> {
    let text = decode(bytes);
    let sep = if tab { '\t' } else { separator(&text) };
    let rows = parse(&text, sep);
    Ok(super::xlsx::from_rows(rows))
}

/// The text, in whichever encoding it was written.
fn decode(b: &[u8]) -> String {
    if let Some(rest) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if b.starts_with(&[0xFF, 0xFE]) {
        return encoding_rs::UTF_16LE.decode_with_bom_removal(b).0.into_owned();
    }
    if b.starts_with(&[0xFE, 0xFF]) {
        return encoding_rs::UTF_16BE.decode_with_bom_removal(b).0.into_owned();
    }
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        // Not UTF-8: Korean Windows' own (EUC-KR and its extension CP949).
        Err(_) => encoding_rs::EUC_KR.decode(b).0.into_owned(),
    }
}

/// Comma, semicolon or tab: the one the first line is cut by most (outside
/// quotes). A semicolon is what Excel writes where the comma is a decimal point.
fn separator(text: &str) -> char {
    let first = text.lines().next().unwrap_or("");
    let mut counts = [(',', 0), ('\t', 0), (';', 0)];
    let mut quoted = false;
    for c in first.chars() {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted && let Some(n) = counts.iter_mut().find(|(s, _)| *s == c) {
            n.1 += 1;
        }
    }
    counts.iter().max_by_key(|(_, n)| *n).filter(|(_, n)| *n > 0).map_or(',', |(s, _)| *s)
}

/// The rows of the text: fields cut by `sep`; a field in quotes may hold
/// the separator, line breaks and doubled quotes ("" for ").
fn parse(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                '"' => quoted = false,
                '\r' if chars.peek() == Some(&'\n') => {}
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ if c == sep => row.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    // Blank lines at the end are not rows.
    while rows.last().is_some_and(|r| r.iter().all(String::is_empty)) {
        rows.pop();
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::document::model::*;

    #[test]
    fn fields_quotes_and_line_breaks() {
        let rows = parse("이름,메모,금액\r\n\"김, 철수\",\"첫 줄\n둘째 줄\",\"1,500\"\r\n박영희,\"그는 \"\"네\"\"라고\",-3\r\n\r\n", ',');
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1], ["김, 철수", "첫 줄\n둘째 줄", "1,500"]);
        assert_eq!(rows[2], ["박영희", "그는 \"네\"라고", "-3"]);
    }

    #[test]
    fn encodings_and_separators() {
        // "가,나" in CP949, as Korean Excel saves a CSV.
        assert_eq!(decode(&[0xB0, 0xA1, b',', 0xB3, 0xAA]), "가,나");
        assert_eq!(decode("\u{feff}가,나".as_bytes()), "가,나");
        assert_eq!(decode(&[0xFF, 0xFE, 0x00, 0xAC]), "가");
        assert_eq!(separator("a;b;\"c,d\""), ';');
        assert_eq!(separator("a\tb,c\td"), '\t');
        assert_eq!(separator("한 칸"), ',');
    }

    #[test]
    fn a_csv_opens_as_one_table() {
        let d = read("품목,수량,단가\n철근,120,\"8,500\"\n합판,,15400\n".as_bytes(), false).unwrap();
        assert_eq!(d.sections.len(), 1);
        let Block::Table(t) = &d.sections[0].blocks[0] else { panic!() };
        assert_eq!((t.rows(), t.col_widths.len()), (3, 3));
        // Every cell its own (no running over the empty one), lined, numbers to the right.
        assert_eq!(t.cells.len(), 9);
        let at = |r: usize, c: usize| t.cells.iter().find(|x| x.row == r && x.col == c).unwrap();
        let Block::Para(p) = &at(1, 2).blocks[0] else { panic!() };
        assert_eq!(p.plain_text(), "8,500");
        assert_eq!(d.para_styles[p.ps].align, Align::Right);
        let Block::Para(p) = &at(1, 0).blocks[0] else { panic!() };
        assert_eq!(d.para_styles[p.ps].align, Align::Left);
        assert!(d.border_fills[at(2, 1).bf].left.visible());
        // A column of long words is wider than one of numbers.
        assert!(t.col_widths[0] >= t.col_widths[1] * 0.9);
    }
}
