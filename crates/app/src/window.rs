//! Remembering where the window was. eframe keeps the window's position and
//! size under [`KEY`] and puts the window back there next time, but it also
//! keeps them while the window is minimized: Windows parks a minimized
//! window at (-32000, -32000) with no size, and the next run then opened a
//! window too small to see in the corner of the screen.
//!
//! Other programs keep the window's place when it is neither minimized nor
//! maximized ("normal") apart from whether it is maximized, and never open
//! minimized. This does the same on top of eframe's storage: eframe writes
//! [`KEY`] just before it calls the program's `save`, so the program hands
//! what was written to [`WindowMemory::keep`] there and stores what comes
//! back:
//!
//! ```ignore
//! match self.window.keep(storage.get_string(window::KEY), checking) {
//!     Some(v) => storage.set_string(window::KEY, v),
//!     None => storage.remove_string(window::KEY),
//! }
//! ```
//!
//! and calls [`WindowMemory::watch`] at the top of its `ui`, which notes the
//! normal place and whether the window is maximized every frame (eframe
//! saves only every thirty seconds), and brings back a window that opened
//! too small to see. On its first frame it also keeps the window on the
//! free part of the screen (not under the taskbar, not past a screen that
//! is gone) and out from right on top of another run of the same program.

/// eframe's storage key for the window's position and size.
pub const KEY: &str = "window";

/// A window smaller than this (points) on the first frame opened from a bad
/// place: no program window of ours is meant to be this small.
const TOO_SMALL: egui::Vec2 = egui::vec2(200.0, 150.0);

/// Where the window is when neither minimized nor maximized.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Normal {
    /// Top left of the frame, in screen pixels.
    pos_pixels: egui::Pos2,
    /// Screen pixels per point, without egui's zoom.
    scale: f32,
    /// Inside of the window, in points.
    size_points: egui::Vec2,
}

/// The last good place, and what the window looked like this run.
pub struct WindowMemory {
    /// What [`KEY`] held when the program started.
    start: Option<String>,
    /// The last value eframe wrote that was not a minimized window's.
    good: Option<String>,
    normal: Option<Normal>,
    /// Whether the window was maximized when last not minimized.
    maximized: Option<bool>,
    /// The window opened from a minimized one's place.
    fix: bool,
    /// The first frame that knew the window's size has been looked at.
    checked: bool,
}

impl WindowMemory {
    /// `saved` is what [`KEY`] held when the program started.
    pub fn load(saved: Option<String>) -> Self {
        let bad = saved.as_deref().is_some_and(minimized);
        WindowMemory { good: saved.clone().filter(|_| !bad), start: saved, normal: None, maximized: None, fix: bad, checked: false }
    }

    /// What to store under [`KEY`] in place of what eframe just wrote
    /// (`None`: nothing). While the window is minimized that is where it
    /// was last seen, else the last good value.
    /// `checking`: a checking run that opens its window somewhere else on
    /// purpose leaves [`KEY`] as it found it.
    pub fn keep(&mut self, written: Option<String>, checking: bool) -> Option<String> {
        if checking {
            return self.start.clone();
        }
        if written.as_deref().is_some_and(|w| !minimized(w)) {
            self.good = written.clone();
            return written;
        }
        if let Some(n) = self.normal {
            return Some(encode(n, self.maximized.unwrap_or(false)));
        }
        let good = self.good.as_deref()?;
        Some(match self.maximized {
            Some(true) => good.replace("maximized:false", "maximized:true"),
            Some(false) => good.replace("maximized:true", "maximized:false"),
            None => good.to_owned(),
        })
    }

    /// Notes where the window is and whether it is maximized. And when it
    /// opened from a minimized one's place, or too small to see, gives it a
    /// usable size and fills the screen, as a first run does.
    pub fn watch(&mut self, ctx: &egui::Context, checking: bool) {
        let (v, ppp) = ctx.input(|i| (i.viewport().clone(), i.pixels_per_point));
        let (min, max, full) = (v.minimized == Some(true), v.maximized == Some(true), v.fullscreen == Some(true));
        if !min && v.maximized.is_some() {
            self.maximized = Some(max);
        }
        if !min
            && !max
            && !full
            && let (Some(outer), Some(inner), Some(scale)) = (v.outer_rect, v.inner_rect, v.native_pixels_per_point)
            && inner.width() >= 1.0
            && inner.height() >= 1.0
        {
            // egui's points carry its zoom; eframe keeps sizes without it.
            let zoom = ppp / scale;
            self.normal = Some(Normal { pos_pixels: (outer.min.to_vec2() * ppp).to_pos2(), scale, size_points: inner.size() * zoom });
        }
        if !self.checked && !min && let Some(inner) = v.inner_rect {
            self.checked = true;
            let small = inner.width() < TOO_SMALL.x || inner.height() < TOO_SMALL.y;
            if (self.fix || small) && !checking {
                if small {
                    // Its place is no use: forget it, so it is not kept again.
                    self.normal = None;
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(40.0, 40.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1280.0, 800.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            } else if !max && !full && !checking && let Some(outer) = v.outer_rect {
                self.fit(ctx, outer, inner, ppp);
            }
            self.fix = false;
        }
    }
}

impl WindowMemory {
    /// Keeps the window on the screen it is nearest, inside the part the
    /// taskbar leaves free, and steps it aside from another window of this
    /// program that opened in the very same place.
    fn fit(&self, ctx: &egui::Context, outer: egui::Rect, inner: egui::Rect, ppp: f32) {
        let px = |r: egui::Rect| egui::Rect::from_min_max((r.min.to_vec2() * ppp).to_pos2(), (r.max.to_vec2() * ppp).to_pos2());
        let now = px(outer);
        let Some(work) = screen::work_area(now) else { return };
        let to = place(now, work, &screen::this_programs_windows());
        if to == now {
            return;
        }
        let pt = |p: egui::Pos2| (p.to_vec2() / ppp).to_pos2();
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pt(to.min)));
        if to.size() != now.size() {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(inner.size() - (now.size() - to.size()) / ppp));
        }
    }
}

/// Where a window `win` (screen pixels) goes: no bigger than the free part
/// of its screen `work` and wholly inside it, and 30 pixels down and right
/// of any of `taken` (this program's other windows) it would cover exactly.
fn place(win: egui::Rect, work: egui::Rect, taken: &[egui::Rect]) -> egui::Rect {
    let size = win.size().min(work.size());
    let inside = |p: egui::Pos2| p.clamp(work.min, (work.max - size).max(work.min));
    let mut at = inside(win.min);
    // A window of the same program right on top hides the other one.
    for _ in 0..taken.len() {
        if !taken.iter().any(|t| (t.min - at).length() < 2.0) {
            break;
        }
        let next = at + egui::vec2(30.0, 30.0);
        at = if inside(next) == next { next } else { work.min };
    }
    egui::Rect::from_min_size(at, size)
}

/// The screens, from Windows. Elsewhere eframe's own keeping on a screen
/// is left alone.
#[cfg(windows)]
mod screen {
    use egui::{Rect, pos2};

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Rc {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct MonitorInfo {
        size: u32,
        monitor: Rc,
        work: Rc,
        flags: u32,
    }

    unsafe extern "system" {
        fn MonitorFromRect(r: *const Rc, flags: u32) -> isize;
        fn GetMonitorInfoW(m: isize, info: *mut MonitorInfo) -> i32;
        fn EnumWindows(f: extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
        fn IsWindowVisible(w: isize) -> i32;
        fn IsIconic(w: isize) -> i32;
        fn GetWindowRect(w: isize, r: *mut Rc) -> i32;
        fn GetWindowThreadProcessId(w: isize, pid: *mut u32) -> u32;
        fn GetCurrentProcessId() -> u32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn QueryFullProcessImageNameW(p: isize, flags: u32, name: *mut u16, len: *mut u32) -> i32;
        fn CloseHandle(h: isize) -> i32;
    }

    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    fn rect(r: Rc) -> Rect {
        Rect::from_min_max(pos2(r.left as f32, r.top as f32), pos2(r.right as f32, r.bottom as f32))
    }

    /// The part of the screen nearest `r` (pixels) the taskbar leaves free.
    pub fn work_area(r: Rect) -> Option<Rect> {
        let rc = Rc { left: r.min.x as i32, top: r.min.y as i32, right: r.max.x as i32, bottom: r.max.y as i32 };
        let mut info = MonitorInfo { size: size_of::<MonitorInfo>() as u32, ..Default::default() };
        // SAFETY: both point at live values of the layout Windows expects.
        let ok = unsafe { GetMonitorInfoW(MonitorFromRect(&rc, MONITOR_DEFAULTTONEAREST), &mut info) };
        (ok != 0).then(|| rect(info.work)).filter(|w| w.is_positive())
    }

    fn exe_of(pid: u32) -> Option<String> {
        // SAFETY: the handle is checked and closed; the buffer outlives the call.
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h == 0 {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(h);
            (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]).to_lowercase())
        }
    }

    struct Search {
        me: u32,
        exe: String,
        found: Vec<Rect>,
    }

    extern "system" fn each(w: isize, data: isize) -> i32 {
        // SAFETY: `data` is the `Search` that `this_programs_windows` lends
        // for the length of `EnumWindows`.
        let s = unsafe { &mut *(data as *mut Search) };
        let mut pid = 0;
        let mut r = Rc::default();
        // SAFETY: `w` is a window Windows just handed over.
        let shown = unsafe { IsWindowVisible(w) != 0 && IsIconic(w) == 0 && GetWindowThreadProcessId(w, &mut pid) != 0 && GetWindowRect(w, &mut r) != 0 };
        if shown && pid != s.me && exe_of(pid).as_deref() == Some(s.exe.as_str()) {
            s.found.push(rect(r));
        }
        1
    }

    /// Where the windows of this program's other runs are (pixels).
    pub fn this_programs_windows() -> Vec<Rect> {
        let Some(exe) = std::env::current_exe().ok().map(|p| p.to_string_lossy().to_lowercase()) else { return Vec::new() };
        // SAFETY: a plain call with no arguments.
        let me = unsafe { GetCurrentProcessId() };
        let mut s = Search { me, exe, found: Vec::new() };
        // SAFETY: `each` reads `s` only while `EnumWindows` runs.
        unsafe { EnumWindows(each, &mut s as *mut Search as isize) };
        s.found
    }
}

#[cfg(not(windows))]
mod screen {
    pub fn work_area(_: egui::Rect) -> Option<egui::Rect> {
        None
    }

    pub fn this_programs_windows() -> Vec<egui::Rect> {
        Vec::new()
    }
}

/// eframe's stored form of a window (`egui_winit::WindowSettings`).
fn encode(n: Normal, maximized: bool) -> String {
    format!(
        "(normal_geometry:(outer_position_pixels:Some((x:{:?},y:{:?})),scale_factor:{:?},inner_size_points:(x:{:?},y:{:?})),fullscreen:false,maximized:{maximized})",
        n.pos_pixels.x.round(),
        n.pos_pixels.y.round(),
        n.scale,
        n.size_points.x,
        n.size_points.y,
    )
}

/// Whether a stored value is that of a minimized window: parked far off
/// the screen, or with no size (or numbers that are no numbers).
pub fn minimized(ron: &str) -> bool {
    let pos = ron.find("outer_position_pixels:Some((").map(|i| &ron[i..]);
    let x = pos.and_then(|p| number_after(p, "(x:"));
    let y = pos.and_then(|p| number_after(p, ",y:"));
    let size = ron.find("inner_size_points:").map(|i| &ron[i..]);
    let w = size.and_then(|s| number_after(s, "(x:"));
    let h = size.and_then(|s| number_after(s, ",y:"));
    let far = |v: Option<f32>| v.is_some_and(|v| !v.is_finite() || v <= -30000.0);
    let empty = |v: Option<f32>| v.is_some_and(|v| !v.is_finite() || v < 1.0);
    far(x) || far(y) || empty(w) || empty(h)
}

fn number_after(s: &str, pat: &str) -> Option<f32> {
    let rest = &s[s.find(pat)? + pat.len()..];
    let end = rest.find([',', ')']).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // What eframe 0.38 writes, taken from a real app.ron.
    const MIN: &str = "(normal_geometry:(outer_position_pixels:Some((x:-32000.0,y:-32000.0)),scale_factor:1.0,inner_size_points:(x:0.0,y:0.0)),fullscreen:false,maximized:false)";
    const OK: &str = "(normal_geometry:(outer_position_pixels:Some((x:2270.0,y:86.0)),scale_factor:1.25,inner_size_points:(x:1280.0,y:800.0)),fullscreen:false,maximized:true)";
    const LEFT: &str = "(normal_geometry:(outer_position_pixels:Some((x:-1920.0,y:0.0)),scale_factor:1.0,inner_size_points:(x:1280.0,y:800.0)),fullscreen:false,maximized:false)";

    const PLACE: Normal = Normal { pos_pixels: egui::pos2(250.0, 187.0), scale: 1.25, size_points: egui::vec2(1000.0, 700.0) };

    #[test]
    fn tells_minimized() {
        assert!(minimized(MIN));
        assert!(!minimized(OK));
        // A monitor on the left has negative positions too.
        assert!(!minimized(LEFT));
        assert!(!minimized(&encode(PLACE, false)));
        assert!(minimized(&LEFT.replace("y:0.0", "y:-32000.0")));
        assert!(minimized(&LEFT.replace("y:800.0", "y:NaN")));
    }

    #[test]
    fn keeps_the_last_good_one() {
        let mut m = WindowMemory::load(Some(OK.into()));
        assert_eq!(m.keep(Some(MIN.into()), false).as_deref(), Some(OK));
        assert_eq!(m.keep(Some(LEFT.into()), false).as_deref(), Some(LEFT));
        assert_eq!(m.keep(Some(MIN.into()), false).as_deref(), Some(LEFT));
        // Maximized, then minimized before eframe saved again.
        m.maximized = Some(true);
        assert_eq!(m.keep(Some(MIN.into()), false).as_deref(), Some(LEFT.replace("maximized:false", "maximized:true").as_str()));
        // First run, minimized at once: store nothing.
        let mut m = WindowMemory::load(None);
        assert_eq!(m.keep(Some(MIN.into()), false), None);
    }

    #[test]
    fn keeps_where_it_was_seen() {
        // Moved, then minimized before eframe saved again.
        let mut m = WindowMemory::load(Some(OK.into()));
        m.normal = Some(PLACE);
        m.maximized = Some(false);
        assert_eq!(m.keep(Some(MIN.into()), false), Some(encode(PLACE, false)));
        // What eframe wrote itself wins when it is good.
        assert_eq!(m.keep(Some(LEFT.into()), false).as_deref(), Some(LEFT));
    }

    #[test]
    fn mends_a_bad_start() {
        let m = WindowMemory::load(Some(MIN.into()));
        assert!(m.fix && m.good.is_none());
    }

    #[test]
    fn checking_runs_leave_it() {
        let mut m = WindowMemory::load(Some(OK.into()));
        assert_eq!(m.keep(Some(LEFT.into()), true).as_deref(), Some(OK));
    }

    fn r(x: f32, y: f32, w: f32, h: f32) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h))
    }

    #[test]
    fn places_on_the_free_part_of_the_screen() {
        // Taskbar along the bottom: 1920x1040 free.
        let work = r(0.0, 0.0, 1920.0, 1040.0);
        // Where it was is fine.
        assert_eq!(place(r(200.0, 150.0, 1000.0, 700.0), work, &[]), r(200.0, 150.0, 1000.0, 700.0));
        // Under the taskbar: up above it.
        assert_eq!(place(r(200.0, 900.0, 1000.0, 700.0), work, &[]), r(200.0, 340.0, 1000.0, 700.0));
        // Title bar above the top of the screen, off the left.
        assert_eq!(place(r(-500.0, -20.0, 1000.0, 700.0), work, &[]), r(0.0, 0.0, 1000.0, 700.0));
        // Bigger than the screen (it was on a bigger one).
        assert_eq!(place(r(100.0, 100.0, 2560.0, 1400.0), work, &[]), r(0.0, 0.0, 1920.0, 1040.0));
        // A screen on the left.
        let left = r(-1920.0, 0.0, 1920.0, 1080.0);
        assert_eq!(place(r(-1500.0, 100.0, 1000.0, 700.0), left, &[]), r(-1500.0, 100.0, 1000.0, 700.0));
    }

    #[test]
    fn steps_aside_from_its_twin() {
        let work = r(0.0, 0.0, 1920.0, 1040.0);
        let first = r(200.0, 150.0, 1000.0, 700.0);
        assert_eq!(place(first, work, &[first]), r(230.0, 180.0, 1000.0, 700.0));
        assert_eq!(place(first, work, &[first, r(230.0, 180.0, 1000.0, 700.0)]), r(260.0, 210.0, 1000.0, 700.0));
        // At the bottom right there is no room: back to the top left.
        let corner = r(920.0, 340.0, 1000.0, 700.0);
        assert_eq!(place(corner, work, &[corner]), r(0.0, 0.0, 1000.0, 700.0));
        // Another window elsewhere is no matter.
        assert_eq!(place(first, work, &[r(600.0, 150.0, 1000.0, 700.0)]), first);
    }

    /// eframe reads what [`encode`] writes, and [`minimized`] reads what
    /// eframe writes. Fails when an egui update changes the stored form.
    #[test]
    fn matches_eframes_form() {
        use egui_winit::WindowSettings;
        let read: WindowSettings = ron::from_str(&encode(PLACE, true)).expect("eframe reads ours");
        assert_eq!(read.inner_size_points(), PLACE.size_points);
        assert_eq!(ron::to_string(&read).unwrap(), encode(PLACE, true));
        for s in [MIN, OK, LEFT] {
            let w: WindowSettings = ron::from_str(s).expect("still eframe's form");
            assert_eq!(ron::to_string(&w).unwrap(), s);
        }
    }
}
