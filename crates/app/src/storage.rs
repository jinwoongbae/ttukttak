//! Keeping the settings file whole. eframe writes `app.ron` over itself in
//! place: when the computer goes off halfway through, the next run finds a
//! file it cannot read and starts with every setting gone (recent files,
//! favourite fonts, the window's place). [`mend`], called before eframe
//! starts, keeps a copy of the file while it reads well and puts the copy
//! back when it does not.

use std::collections::HashMap;
use std::path::Path;

/// `file` is eframe's settings file (`eframe::storage_dir(name)` joined
/// with `app.ron`). A missing file is left missing: that is a first run, or
/// settings cleared on purpose.
pub fn mend(file: &Path) {
    let copy = file.with_extension("ron.bak");
    if reads(file) {
        // Copy, then rename, so the copy itself is never half written.
        let part = file.with_extension("ron.bak.part");
        if std::fs::copy(file, &part).is_ok() {
            let _ = std::fs::rename(&part, &copy);
        }
    } else if file.exists() && reads(&copy) {
        let _ = std::fs::copy(&copy, file);
    }
}

/// Whether eframe can read the file (it reads all of it or nothing).
fn reads(file: &Path) -> bool {
    std::fs::File::open(file).ok().is_some_and(|f| ron::de::from_reader::<_, HashMap<String, String>>(std::io::BufReader::new(f)).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_back_a_half_written_file() {
        let dir = std::env::temp_dir().join(format!("ttukttak-ui-storage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.ron");
        let whole = "{\n    \"window\": \"(maximized:true)\",\n    \"recent\": \"a.dxf\",\n}";
        std::fs::write(&file, whole).unwrap();
        mend(&file);
        assert_eq!(std::fs::read_to_string(file.with_extension("ron.bak")).unwrap(), whole);
        // The power went off halfway through eframe's writing.
        std::fs::write(&file, &whole[..20]).unwrap();
        mend(&file);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), whole);
        // Emptied by hand on purpose: stays empty.
        std::fs::remove_file(&file).unwrap();
        mend(&file);
        assert!(!file.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
