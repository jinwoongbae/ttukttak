//! The fonts every 뚝딱 program ships, and what stands in for fonts a file
//! names that are not on the computer.
//!
//! A file's own fonts (맑은 고딕, HY 글꼴, Calibri, AutoCAD's SHX) may not be
//! given away with a program, so they are used where the computer has them.
//! Where it does not, free fonts that come with the program take their
//! place, the same on every computer: 나눔·Noto·고운 for Korean, and Carlito,
//! Caladea, Tinos and Cousine, which keep Calibri's, Cambria's, Times New
//! Roman's and Courier New's widths so lines break where they did.
//!
//! The free fonts are downloaded and checked by hash (`scripts/fonts.txt`,
//! `scripts/fetch_fonts.ps1`) into `third_party/fonts`; 뚝딱체 is kept in
//! `assets/fonts`. Each program's package puts both in a `fonts` folder next
//! to its exe (`scripts/ship_fonts.ps1`).

use std::path::{Path, PathBuf};

/// 뚝딱체 Bold, built into the program (titles).
pub static TTUKTTAK_BOLD: &[u8] = include_bytes!("../assets/fonts/Ttukttak-Bold.ttf");
/// 뚝딱체 Black, built into the program (titles).
pub static TTUKTTAK_BLACK: &[u8] = include_bytes!("../assets/fonts/Ttukttak-Black.ttf");

/// Folders with the fonts that ship: `fonts` next to the exe when installed,
/// this crate's own when run from a build.
pub fn shipped_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(d) = exe.parent()
    {
        v.push(d.join("fonts"));
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    v.push(here.join("third_party").join("fonts"));
    v.push(here.join("assets").join("fonts"));
    v
}

/// The computer's own font folders.
pub fn system_dirs() -> Vec<PathBuf> {
    let mut v = vec![windows_fonts()];
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        v.push(PathBuf::from(l).join(r"Microsoft\Windows\Fonts"));
    }
    for d in ["/usr/share/fonts", "/System/Library/Fonts", "/Library/Fonts"] {
        v.push(PathBuf::from(d));
    }
    v
}

/// Windows' font folder.
pub fn windows_fonts() -> PathBuf {
    std::env::var_os("WINDIR").map(|w| PathBuf::from(w).join("Fonts")).unwrap_or_else(|| PathBuf::from(r"C:\Windows\Fonts"))
}

/// A file named `name` in the shipped fonts.
pub fn shipped(name: &str) -> Option<PathBuf> {
    shipped_dirs().into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// Font families documents often name, by lower-case name, with what to
/// draw them with in their place, best first (the computer's own, then
/// those that ship).
const STAND_INS: &[(&str, &[&str])] = &[
    ("함초롬바탕", &["나눔명조", "바탕", "noto serif kr"]),
    ("함초롬돋움", &["나눔고딕", "맑은 고딕", "noto sans kr"]),
    ("한컴바탕", &["나눔명조", "바탕"]),
    ("한컴돋움", &["나눔고딕", "맑은 고딕"]),
    ("새바탕", &["바탕", "나눔명조"]),
    ("새돋움", &["돋움", "나눔고딕"]),
    ("새굴림", &["굴림", "나눔고딕"]),
    ("신명조", &["나눔명조", "바탕"]),
    ("중고딕", &["나눔고딕", "돋움"]),
    ("hy신명조", &["나눔명조", "바탕"]),
    ("hy견명조", &["나눔명조", "바탕"]),
    ("hy중고딕", &["나눔고딕", "돋움"]),
    ("hy견고딕", &["나눔고딕", "맑은 고딕"]),
    ("hy헤드라인m", &["검은고딕", "black han sans", "나눔고딕"]),
    ("휴먼명조", &["나눔명조", "바탕"]),
    ("휴먼고딕", &["나눔고딕", "맑은 고딕"]),
    ("나눔바른고딕", &["나눔고딕"]),
    ("본고딕", &["noto sans kr"]),
    ("본명조", &["noto serif kr"]),
    ("source han sans kr", &["noto sans kr"]),
    ("source han serif kr", &["noto serif kr"]),
    ("바탕", &["나눔명조", "noto serif kr"]),
    ("바탕체", &["나눔명조", "바탕"]),
    ("돋움", &["나눔고딕", "맑은 고딕"]),
    ("돋움체", &["나눔고딕코딩", "돋움"]),
    ("굴림", &["나눔고딕", "맑은 고딕"]),
    ("굴림체", &["나눔고딕코딩", "굴림"]),
    ("궁서", &["나눔명조"]),
    ("맑은 고딕", &["나눔고딕", "noto sans kr"]),
    ("batang", &["바탕", "나눔명조"]),
    ("dotum", &["돋움", "나눔고딕"]),
    ("gulim", &["굴림", "나눔고딕"]),
    ("malgun gothic", &["맑은 고딕", "나눔고딕"]),
    // Metric-compatible stand-ins: lines break where Word breaks them.
    ("calibri", &["carlito", "arial"]),
    ("cambria", &["caladea", "times new roman"]),
    ("times new roman", &["tinos"]),
    ("courier new", &["cousine"]),
    ("arial", &["arimo", "liberation sans", "맑은 고딕"]),
    ("helvetica", &["arial", "arimo"]),
    ("times", &["times new roman", "tinos"]),
    ("courier", &["courier new", "cousine"]),
];

/// What may be drawn in place of the font family `name` (lower case), best
/// first; none known: empty.
pub fn stand_ins(name: &str) -> &'static [&'static str] {
    STAND_INS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, alts)| *alts)
}

/// The kind of letters a font has, told from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// 명조·바탕, Times: strokes with feet.
    Serif,
    /// Every letter the same width (코딩, Courier, 굴림체).
    Mono,
    /// 고딕·돋움, Arial: plain strokes.
    Sans,
}

/// A shipped font file to draw with in place of the font file `file` (a
/// TrueType file a drawing names, such as `HYGTRE.TTF`) where the computer
/// does not have it: one that keeps the widths when there is such, else
/// one with letters of the same kind.
pub fn stand_in_file(file: &str) -> Option<PathBuf> {
    let stem = Path::new(file).file_stem()?.to_string_lossy().to_lowercase();
    let by_width = match stem.as_str() {
        "calibri" => Some("Carlito-Regular.ttf"),
        "calibrib" => Some("Carlito-Bold.ttf"),
        "cambria" => Some("Caladea-Regular.ttf"),
        "cambriab" => Some("Caladea-Bold.ttf"),
        "times" => Some("Tinos-Regular.ttf"),
        "timesbd" => Some("Tinos-Bold.ttf"),
        "cour" => Some("Cousine-Regular.ttf"),
        "courbd" => Some("Cousine-Bold.ttf"),
        _ => None,
    };
    let file = by_width.unwrap_or(match look(&stem) {
        Look::Serif => "NanumMyeongjo-Regular.ttf",
        Look::Mono => "NanumGothicCoding-Regular.ttf",
        Look::Sans => "NanumGothic-Regular.ttf",
    });
    shipped(file)
}

/// The kind of letters in a font, from its name or its file's name.
pub fn look(name: &str) -> Look {
    let n = name.to_lowercase();
    let has = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if has(&["coding", "cour", "consol", "mono", "굴림체", "돋움체", "바탕체", "gulimche", "dotumche", "batangche"]) {
        Look::Mono
    } else if has(&["명조", "바탕", "궁서", "myeongjo", "batang", "gungsuh", "serif", "times", "cambria", "georgia", "garamond", "mj", "hysn", "hygs"]) {
        Look::Serif
    } else {
        Look::Sans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_what_stands_in() {
        assert_eq!(stand_ins("calibri")[0], "carlito");
        assert!(stand_ins("없는 글꼴").is_empty());
    }

    #[test]
    fn tells_the_kind_from_the_name() {
        assert_eq!(look("HYGTRE"), Look::Sans); // HY견고딕
        assert_eq!(look("H2MJSM"), Look::Serif); // HY신명조
        assert_eq!(look("batang"), Look::Serif);
        assert_eq!(look("gulimche"), Look::Mono);
        assert_eq!(look("malgun"), Look::Sans);
        assert_eq!(look("뚝딱체"), Look::Sans);
    }

    #[test]
    fn a_missing_drawing_font_has_a_shipped_stand_in() {
        // The fonts are fetched by scripts/fetch_fonts.ps1; not yet: nothing to check.
        if shipped("NanumGothic-Regular.ttf").is_none() {
            return;
        }
        assert!(stand_in_file("HYWULM.TTF").unwrap().ends_with("NanumGothic-Regular.ttf"));
        assert!(stand_in_file("H2MJSM.TTF").unwrap().ends_with("NanumMyeongjo-Regular.ttf"));
        assert!(stand_in_file("times.ttf").unwrap().ends_with("Tinos-Regular.ttf"));
    }

    #[test]
    fn the_built_in_ones_are_fonts() {
        for f in [TTUKTTAK_BOLD, TTUKTTAK_BLACK] {
            assert_eq!(&f[..4], &[0, 1, 0, 0]);
        }
    }
}
