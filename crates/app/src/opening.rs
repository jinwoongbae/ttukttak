//! Opening files in the background. A big drawing or document takes
//! seconds to read; read before the window, the window came only after, and
//! nobody could tell the program had started. So the window comes first,
//! the file is read on a thread of its own, and meanwhile the window says
//! what it is opening ([`ttukttak_ui::dialog::busy`]) and, when the reading
//! says, which step it is at. More files wait their turn.
//!
//! ```ignore
//! // Once, when the program starts:
//! let opener = Opener::new(&cc.egui_ctx, "도면을 여는 중", |path, step| { step("도면을 읽는 중"); read(path) });
//! // To open:          opener.open(path);
//! // Every frame:      while let Some((path, got)) = opener.take(false) { /* show it */ }
//! //                   opener.show(ctx);
//! ```

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// How a program reads one of its files: the file, and where to say each
/// step as it starts. Runs on a thread of its own.
pub type Read<T> = fn(&Path, &dyn Fn(&'static str)) -> Result<T, String>;

/// The file being read, and those waiting.
pub struct Opener<T> {
    ctx: egui::Context,
    /// The words over the file's name ("도면을 여는 중").
    what: &'static str,
    read: Read<T>,
    now: Option<Job<T>>,
    queue: VecDeque<PathBuf>,
}

struct Job<T> {
    path: PathBuf,
    rx: Receiver<Result<T, String>>,
    /// The step the reading said last.
    step: Arc<Mutex<Option<&'static str>>>,
    since: Instant,
}

impl<T: Send + 'static> Opener<T> {
    pub fn new(ctx: &egui::Context, what: &'static str, read: Read<T>) -> Self {
        Opener { ctx: ctx.clone(), what, read, now: None, queue: VecDeque::new() }
    }

    /// Starts reading `path`, or puts it in line behind the one being read.
    /// A file already being read or waiting is not read twice.
    pub fn open(&mut self, path: PathBuf) {
        let here = |p: &Path| same_file(p, &path);
        if self.now.as_ref().is_some_and(|j| here(&j.path)) || self.queue.iter().any(|q| here(q)) {
            return;
        }
        if self.now.is_some() {
            self.queue.push_back(path);
        } else {
            self.start(path);
        }
    }

    fn start(&mut self, path: PathBuf) {
        let (tx, rx) = std::sync::mpsc::channel();
        let step = Arc::new(Mutex::new(None));
        let (p, ctx, said, read) = (path.clone(), self.ctx.clone(), step.clone(), self.read);
        std::thread::spawn(move || {
            let say = |s: &'static str| {
                *said.lock().unwrap() = Some(s);
                ctx.request_repaint();
            };
            let _ = tx.send(read(&p, &say));
            // The window may be asleep with nothing to do: wake it.
            ctx.request_repaint();
        });
        self.now = Some(Job { path, rx, step, since: Instant::now() });
    }

    /// A file read by now, with what came of it, and the next one waiting
    /// started; none while the reading goes on. `wait`: until it is done (a
    /// check run that goes on with the file).
    pub fn take(&mut self, wait: bool) -> Option<(PathBuf, Result<T, String>)> {
        let job = self.now.as_ref()?;
        let got = if wait {
            job.rx.recv().ok()
        } else {
            match job.rx.try_recv() {
                Ok(r) => Some(r),
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => None,
            }
        };
        let path = self.now.take()?.path;
        if let Some(next) = self.queue.pop_front() {
            self.start(next);
        }
        Some((path, got.unwrap_or_else(|| Err("읽는 중에 멈췄습니다".into()))))
    }

    /// Whether a file is being read.
    pub fn busy(&self) -> bool {
        self.now.is_some()
    }

    /// Says over the window what is being opened, while it is.
    pub fn show(&self, ctx: &egui::Context) {
        let Some(job) = &self.now else { return };
        let name = job.path.file_name().map_or_else(|| job.path.display().to_string(), |n| n.to_string_lossy().into_owned());
        let on = match self.queue.len() {
            0 => name,
            n => format!("{name} (다음에 {n}개 더)"),
        };
        let step = *job.step.lock().unwrap();
        ttukttak_ui::dialog::busy(ctx, "opening", self.what, &on, step, job.since.elapsed().as_secs_f64());
    }
}

/// The same file, by name or (through other spellings of it) on disk.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || std::fs::canonicalize(a).ok().is_some_and(|c| std::fs::canonicalize(b).ok() == Some(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_slowly(p: &Path, step: &dyn Fn(&'static str)) -> Result<String, String> {
        step("읽는 중");
        std::thread::sleep(std::time::Duration::from_millis(30));
        let name = p.to_string_lossy().into_owned();
        if name.contains("bad") { Err(format!("{name}: 못 읽음")) } else { Ok(name) }
    }

    #[test]
    fn reads_in_turn() {
        let mut o = Opener::new(&egui::Context::default(), "여는 중", read_slowly);
        o.open("a".into());
        o.open("bad".into());
        o.open("a".into()); // already being read
        o.open("c".into());
        assert!(o.busy());
        assert_eq!(o.queue.len(), 2);
        let mut got = Vec::new();
        while let Some((p, r)) = o.take(true) {
            got.push((p.to_string_lossy().into_owned(), r));
        }
        assert_eq!(got, vec![("a".into(), Ok("a".into())), ("bad".into(), Err("bad: 못 읽음".into())), ("c".into(), Ok("c".into()))]);
        assert!(!o.busy());
    }

    #[test]
    fn says_its_step() {
        let mut o = Opener::new(&egui::Context::default(), "여는 중", read_slowly);
        o.open("a".into());
        let step = o.now.as_ref().unwrap().step.clone();
        o.take(true);
        assert_eq!(*step.lock().unwrap(), Some("읽는 중"));
    }

    #[test]
    fn a_reader_that_fails_hard_is_an_error() {
        fn breaks(_: &Path, _: &dyn Fn(&'static str)) -> Result<String, String> {
            panic!("고장");
        }
        let mut o = Opener::new(&egui::Context::default(), "여는 중", breaks);
        o.open("a".into());
        let (_, r) = o.take(true).unwrap();
        assert!(r.is_err());
    }
}
