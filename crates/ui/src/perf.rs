//! How long each frame takes, for checking speed: run a program with
//! `TTUK_PERF=out.json` and it waits two seconds, then for six seconds feeds
//! itself the input named by `TTUK_PERF_DO` and times every frame, writes
//! what it found to `out.json`, and closes.
//!
//! `TTUK_PERF_DO` is a list split by `;`:
//! - `wheel:x,y,dy` — the mouse at (x, y), as parts of the window (0..1),
//!   turning the wheel by `dy` points a frame; the direction turns round
//!   every two seconds, so a long page goes down and back.
//! - `ctrl-wheel:x,y,dy` — the same with Ctrl held (zoom, in most views).
//! - `hover:x,y` — only the mouse at (x, y).
//! - `key:Space` — that key pressed once as the six seconds start
//!   (any [`egui::Key`] name).
//! - `click:x,y` — one click there as the six seconds start.
//! - `type:words` — those letters typed one by one, ten a second, over and
//!   over (after any click).
//!
//! `TTUK_PERF_SHOT=out.ppm` also keeps a picture of the window at the end
//! (to see that the input did what was meant).
//!
//! The program calls [`Perf::input`] from `raw_input_hook` and
//! [`Perf::begin`] / [`Perf::end`] round its `ui`.

use std::time::Instant;

const WARM: f64 = 2.0;
const RUN: f64 = 6.0;

enum Act {
    Wheel { at: egui::Vec2, dy: f32, ctrl: bool },
    Hover(egui::Vec2),
    Key(egui::Key),
    Click(egui::Vec2),
    Type(Vec<char>),
}

pub struct Perf {
    out: String,
    acts: Vec<Act>,
    first: Option<Instant>,
    pass: Option<Instant>,
    passes: Vec<f64>,
    frames: Vec<Instant>,
    keyed: bool,
    typed: usize,
    done: bool,
}

fn at(s: &str) -> Option<egui::Vec2> {
    let (x, y) = s.split_once(',')?;
    Some(egui::vec2(x.trim().parse().ok()?, y.trim().parse().ok()?))
}

impl Perf {
    /// Only when `TTUK_PERF` is set.
    pub fn from_env() -> Option<Perf> {
        let out = std::env::var("TTUK_PERF").ok().filter(|s| !s.is_empty())?;
        let mut acts = Vec::new();
        for part in std::env::var("TTUK_PERF_DO").unwrap_or_default().split(';') {
            let Some((kind, rest)) = part.trim().split_once(':') else { continue };
            match kind {
                "wheel" | "ctrl-wheel" => {
                    let mut v = rest.split(',');
                    if let (Some(x), Some(y), Some(dy)) = (v.next(), v.next(), v.next())
                        && let (Ok(x), Ok(y), Ok(dy)) = (x.parse(), y.parse(), dy.parse())
                    {
                        acts.push(Act::Wheel { at: egui::vec2(x, y), dy, ctrl: kind == "ctrl-wheel" });
                    }
                }
                "hover" => acts.extend(at(rest).map(Act::Hover)),
                "key" => acts.extend(egui::Key::from_name(rest.trim()).map(Act::Key)),
                "click" => acts.extend(at(rest).map(Act::Click)),
                "type" if !rest.is_empty() => acts.push(Act::Type(rest.chars().collect())),
                _ => {}
            }
        }
        Some(Perf { out, acts, first: None, pass: None, passes: Vec::new(), frames: Vec::new(), keyed: false, typed: 0, done: false })
    }

    /// Seconds into the timed six, if it is going on.
    fn running(&self) -> Option<f64> {
        let t = self.first?.elapsed().as_secs_f64() - WARM;
        (0.0..RUN).contains(&t).then_some(t)
    }

    /// Puts the named input into this frame's.
    pub fn input(&mut self, raw: &mut egui::RawInput) {
        let Some(t) = self.running() else { return };
        let Some(screen) = raw.screen_rect else { return };
        // Started from a script the window may not have the keyboard, and
        // egui lets go of the focused widget then.
        raw.focused = true;
        let place = |f: egui::Vec2| screen.min + f * screen.size();
        for a in &self.acts {
            match a {
                Act::Wheel { at, dy, ctrl } => {
                    let sign = if ((t / 2.0) as u32).is_multiple_of(2) { -1.0 } else { 1.0 };
                    let modifiers = egui::Modifiers { ctrl: *ctrl, command: *ctrl, ..Default::default() };
                    raw.events.push(egui::Event::PointerMoved(place(*at)));
                    raw.events.push(egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, dy * sign),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers,
                    });
                }
                Act::Hover(at) => raw.events.push(egui::Event::PointerMoved(place(*at))),
                Act::Key(key) if !self.keyed => {
                    for pressed in [true, false] {
                        raw.events.push(egui::Event::Key { key: *key, physical_key: None, pressed, repeat: false, modifiers: Default::default() });
                    }
                }
                Act::Click(at) if !self.keyed => {
                    let pos = place(*at);
                    raw.events.push(egui::Event::PointerMoved(pos));
                    for pressed in [true, false] {
                        raw.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
                    }
                }
                Act::Type(word) => {
                    // A letter every tenth of a second, the first a little after any click.
                    let due = ((t - 0.2).max(0.0) * 10.0) as usize;
                    if t >= 0.2 && due >= self.typed {
                        raw.events.push(egui::Event::Text(word[self.typed % word.len()].to_string()));
                        self.typed += 1;
                    }
                }
                Act::Key(_) | Act::Click(_) => {}
            }
        }
        self.keyed = true;
    }

    pub fn begin(&mut self) {
        self.pass = Some(Instant::now());
    }

    pub fn end(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let first = *self.first.get_or_insert(now);
        if self.done {
            return;
        }
        ctx.request_repaint();
        if self.running().is_some() {
            if let Some(p) = self.pass {
                self.passes.push((now - p).as_secs_f64() * 1000.0);
            }
            self.frames.push(now);
        } else if first.elapsed().as_secs_f64() >= WARM + RUN {
            self.done = true;
            let _ = std::fs::write(&self.out, self.report());
            match std::env::var("TTUK_PERF_SHOT").ok().filter(|s| !s.is_empty()) {
                Some(shot) => {
                    let c = ctx.clone();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                        let [w, h] = img.resolution();
                        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
                        ppm.extend(img.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]));
                        let _ = std::fs::write(&shot, ppm);
                        c.send_viewport_cmd(egui::ViewportCommand::Close);
                        c.request_repaint();
                    })));
                }
                None => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    fn report(&self) -> String {
        fn stats(v: &[f64]) -> (f64, f64, f64) {
            let mut s = v.to_vec();
            s.sort_by(f64::total_cmp);
            let avg = s.iter().sum::<f64>() / s.len().max(1) as f64;
            let p95 = s.get(s.len() * 95 / 100).copied().unwrap_or(0.0);
            (avg, p95, s.last().copied().unwrap_or(0.0))
        }
        let gaps: Vec<f64> = self.frames.windows(2).map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0).collect();
        let (pa, pp, pm) = stats(&self.passes);
        let (ga, gp, gm) = stats(&gaps);
        let slow = gaps.iter().filter(|g| **g > 25.0).count();
        format!(
            "{{\"frames\":{},\"ui_avg_ms\":{pa:.2},\"ui_p95_ms\":{pp:.2},\"ui_max_ms\":{pm:.2},\"gap_avg_ms\":{ga:.2},\"gap_p95_ms\":{gp:.2},\"gap_max_ms\":{gm:.2},\"slow_frames\":{slow}}}",
            self.frames.len()
        )
    }
}
