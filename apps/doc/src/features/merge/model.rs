//! Reading the files to join, in the background, and joining them.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use eframe::egui;

use crate::entities::document::merge;
use crate::entities::document::model::Document;

/// The files of the 문서 합치기 window, in the order they go in.
#[derive(Default)]
pub struct MergeDlg {
    pub files: Vec<PathBuf>,
    /// The row picked (to move up or down, or take out).
    pub picked: Option<usize>,
}

impl MergeDlg {
    /// Adds files at the end; one already in the list is not added twice.
    pub fn add(&mut self, files: impl IntoIterator<Item = PathBuf>) {
        for f in files {
            if !self.files.iter().any(|g| g == &f) {
                self.files.push(f);
                self.picked = Some(self.files.len() - 1);
            }
        }
    }

    /// Moves the picked file `by` places (-1 up, 1 down).
    pub fn shift(&mut self, by: isize) {
        let Some(i) = self.picked else { return };
        let j = i as isize + by;
        if j < 0 || j as usize >= self.files.len() {
            return;
        }
        self.files.swap(i, j as usize);
        self.picked = Some(j as usize);
    }

    pub fn remove(&mut self) {
        let Some(i) = self.picked else { return };
        if i < self.files.len() {
            self.files.remove(i);
        }
        self.picked = if self.files.is_empty() { None } else { Some(i.min(self.files.len() - 1)) };
    }
}

/// Where what is read goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest {
    /// A new document of its own (문서 합치기).
    NewDoc,
    /// In at the caret (파일 끼워 넣기).
    Caret,
    /// Its first table's rows under the caret's table (파일에서 줄 이어 붙이기).
    TableRows,
}

/// The files being read and joined.
pub struct Job {
    pub into: Dest,
    /// How many files.
    pub count: usize,
    rx: Receiver<Result<Document, String>>,
    /// The file being read now ("2/5 견적.xlsx").
    on: Arc<Mutex<String>>,
    since: Instant,
}

impl Job {
    pub fn start(ctx: &egui::Context, files: Vec<PathBuf>, into: Dest) -> Job {
        let count = files.len();
        let (tx, rx) = std::sync::mpsc::channel();
        let on = Arc::new(Mutex::new(String::new()));
        let (said, ctx) = (on.clone(), ctx.clone());
        std::thread::spawn(move || {
            let say = |s: String| {
                *said.lock().unwrap() = s;
                ctx.request_repaint();
            };
            let _ = tx.send(join(&files, &say));
            ctx.request_repaint();
        });
        Job { into, count, rx, on, since: Instant::now() }
    }

    /// The joined document once it is ready; `wait`: until it is.
    pub fn take(&self, wait: bool) -> Option<Result<Document, String>> {
        if wait {
            return Some(self.rx.recv().unwrap_or_else(|_| Err("읽는 중에 멈췄습니다".into())));
        }
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("읽는 중에 멈췄습니다".into())),
        }
    }

    pub fn show(&self, ctx: &egui::Context) {
        let what = match self.into {
            Dest::NewDoc => "문서를 합치는 중",
            Dest::Caret => "파일을 끼워 넣는 중",
            Dest::TableRows => "표에 줄을 이어 붙이는 중",
        };
        let on = self.on.lock().unwrap().clone();
        ttukttak_ui::dialog::busy(ctx, "merging", what, &on, None, self.since.elapsed().as_secs_f64());
    }
}

fn name(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// The files read one after another and joined, each from a new page. A
/// file that cannot be read stops it, saying which.
pub fn join(files: &[PathBuf], say: &dyn Fn(String)) -> Result<Document, String> {
    let mut out: Option<Document> = None;
    for (i, f) in files.iter().enumerate() {
        say(if files.len() > 1 { format!("{}/{} {}", i + 1, files.len(), name(f)) } else { name(f) });
        let d = crate::entities::document::api::open(f).map_err(|e| format!("{}: {e}", name(f)))?;
        match &mut out {
            None => out = Some(d),
            Some(o) => merge::append(o, d),
        }
    }
    let mut d = out.ok_or("합칠 파일이 없습니다")?;
    // The joined document is new: saving asks where.
    d.path = None;
    d.format = None;
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_moves() {
        let mut d = MergeDlg::default();
        d.add(["a".into(), "b".into(), "a".into(), "c".into()]);
        assert_eq!(d.files.len(), 3);
        d.picked = Some(2);
        d.shift(-1);
        d.shift(-1);
        d.shift(-1);
        assert_eq!(d.files, [PathBuf::from("c"), "a".into(), "b".into()]);
        d.remove();
        assert_eq!(d.files, [PathBuf::from("a"), "b".into()]);
        assert_eq!(d.picked, Some(0));
    }

    #[test]
    fn files_join_in_order_into_a_new_document() {
        let dir = std::env::temp_dir().join(format!("ttdoc-merge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let book = dir.join("a.xlsx");
        std::fs::write(&book, crate::entities::document::api::xlsx::tests::workbook()).unwrap();
        let said = std::cell::RefCell::new(Vec::new());
        let d = join(&[book.clone(), book.clone()], &|s| said.borrow_mut().push(s)).unwrap();
        // Two visible sheets a file, each on pages of its own.
        assert_eq!(d.sections.len(), 4);
        assert!(d.path.is_none() && d.format.is_none());
        assert_eq!(*said.borrow(), ["1/2 a.xlsx", "2/2 a.xlsx"]);
        let bad = dir.join("없음.hwpx");
        let e = join(&[book, bad], &|_| {}).unwrap_err();
        assert!(e.starts_with("없음.hwpx:"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
