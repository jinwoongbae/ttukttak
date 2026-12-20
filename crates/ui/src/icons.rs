//! Icons every 뚝딱 program draws the same way, with the painter (crisp at
//! any DPI, no image files) on a 24x24 grid. A program's own icon set hands
//! these over to `paint` and draws the rest in the same hand.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Common {
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    Eye,
    EyeOff,
    /// Zoom to fit everything.
    Fit,
    Plus,
    Minus,
    /// Out into a window of its own (⧉).
    PopOut,
    /// Back into the panel.
    DockIn,
    /// Let go / shut (✕).
    Close,
}

/// Anything a button can show: a program's own icon set, or `Common`.
/// The shared buttons in `controls` take any of them.
pub trait Paint: Copy {
    /// Paint inside `r` (designed on a 24x24 grid). `accent` colours details.
    fn paint(self, p: &Painter, r: Rect, color: Color32, accent: Color32);
}

impl Paint for Common {
    fn paint(self, p: &Painter, r: Rect, color: Color32, accent: Color32) {
        paint(p, r, self, color, accent);
    }
}

/// Paint `icon` inside `r`. `accent` colours details.
#[allow(unused_variables)]
pub fn paint(p: &Painter, r: Rect, icon: Common, color: Color32, accent: Color32) {
    let s = r.width().min(r.height()) / 24.0;
    let o = r.center() - vec2(12.0, 12.0) * s;
    let at = |x: f32, y: f32| o + vec2(x, y) * s;
    let st = Stroke::new(1.6 * s.max(0.75), color);
    let thin = Stroke::new(1.1 * s.max(0.75), color.gamma_multiply(0.7));
    let acc = Stroke::new(st.width, accent);
    let line = |a: Pos2, b: Pos2, k: Stroke| {
        p.line_segment([a, b], k);
    };
    let poly = |pts: &[(f32, f32)], closed: bool, k: Stroke| {
        let pts: Vec<Pos2> = pts.iter().map(|(x, y)| at(*x, *y)).collect();
        p.add(if closed { Shape::closed_line(pts, k) } else { Shape::line(pts, k) });
    };
    let arrow_head = |tip: Pos2, dir: egui::Vec2, c: Color32| {
        let d = dir.normalized() * 3.6 * s;
        let n = vec2(-d.y, d.x) * 0.75;
        p.add(Shape::convex_polygon(vec![tip, tip - d + n, tip - d - n], c, Stroke::NONE));
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, k: Stroke| {
        p.rect_stroke(Rect::from_min_max(at(x0, y0), at(x1, y1)), rad * s, k, StrokeKind::Middle);
    };
    match icon {
        Common::Open => {
            poly(&[(3.0, 6.0), (9.0, 6.0), (11.0, 8.0), (20.0, 8.0), (20.0, 19.0), (3.0, 19.0)], true, st);
            line(at(3.0, 11.0), at(20.0, 11.0), st);
        }
        Common::Save | Common::SaveAs => {
            poly(&[(4.0, 4.0), (17.0, 4.0), (20.0, 7.0), (20.0, 20.0), (4.0, 20.0)], true, st);
            poly(&[(8.0, 4.0), (8.0, 9.0), (15.0, 9.0), (15.0, 4.0)], false, thin);
            rect(7.5, 13.0, 16.5, 20.0, 0.0, thin);
            if icon == Common::SaveAs {
                line(at(14.0, 22.0), at(22.0, 14.0), acc);
                arrow_head(at(22.5, 13.5), vec2(1.0, -1.0), accent);
            }
        }
        Common::Undo | Common::Redo => {
            let flip = icon == Common::Redo;
            let fx = |x: f32| if flip { 24.0 - x } else { x };
            let pts: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let a = -FRAC_PI_2 + PI * i as f32 / 20.0;
                    at(fx(12.0 + 6.5 * a.cos()), 12.5 + 6.5 * a.sin())
                })
                .collect();
            p.add(Shape::line(pts, st));
            line(at(fx(12.0), 6.0), at(fx(7.0), 6.0), st);
            line(at(fx(12.0), 19.0), at(fx(6.0), 19.0), st);
            arrow_head(at(fx(4.5), 6.0), vec2(if flip { 1.0 } else { -1.0 }, 0.0), color);
        }
        Common::Eye | Common::EyeOff => {
            let top: Vec<Pos2> = (0..=16).map(|i| at(3.0 + i as f32 * 18.0 / 16.0, 12.0 - (PI * i as f32 / 16.0).sin() * 6.0)).collect();
            let bot: Vec<Pos2> = (0..=16).map(|i| at(3.0 + i as f32 * 18.0 / 16.0, 12.0 + (PI * i as f32 / 16.0).sin() * 6.0)).collect();
            p.add(Shape::line(top, st));
            p.add(Shape::line(bot, st));
            p.circle_stroke(at(12.0, 12.0), 2.8 * s, st);
            if icon == Common::EyeOff {
                line(at(4.0, 20.0), at(20.0, 4.0), Stroke::new(st.width, accent));
            } else {
                p.circle_filled(at(12.0, 12.0), 1.2 * s, accent);
            }
        }
        Common::Fit => {
            for (x, y, dx, dy) in [(4.0, 4.0, 1.0, 1.0), (20.0, 4.0, -1.0, 1.0), (4.0, 20.0, 1.0, -1.0), (20.0, 20.0, -1.0, -1.0)] {
                line(at(x, y), at(x + 5.0 * dx, y), st);
                line(at(x, y), at(x, y + 5.0 * dy), st);
            }
            line(at(8.0, 12.0), at(16.0, 12.0), acc);
        }
        Common::Plus => plus(p, r.center(), (6.0 * s).max(5.0), 2.0, color),
        Common::Minus => minus(p, r.center(), (6.0 * s).max(5.0), 2.0, color),
        Common::PopOut => {
            // Two windows, one over the other (⧉): out into a window of its own.
            poly(&[(8.0, 7.0), (8.0, 4.0), (21.0, 4.0), (21.0, 15.0), (17.0, 15.0)], false, thin);
            rect(3.0, 9.0, 16.0, 20.0, 1.0, st);
            line(at(3.0, 12.0), at(16.0, 12.0), acc);
        }
        Common::DockIn => {
            // A window with a panel down its right side: back into the panel.
            rect(3.0, 5.0, 21.0, 19.0, 1.0, st);
            p.rect_filled(Rect::from_min_max(at(14.0, 5.0), at(21.0, 19.0)), 0.0, accent.gamma_multiply(0.55));
            line(at(14.0, 5.0), at(14.0, 19.0), acc);
        }
        Common::Close => {
            line(at(7.0, 7.0), at(17.0, 17.0), st);
            line(at(17.0, 7.0), at(7.0, 17.0), st);
        }
    }
}

/// Snaps a bar of `thick` points to whole screen pixels: returns the pixel
/// count and where the bar's centre must sit so its edges fall on pixel lines.
fn snap(p: &Painter, centre: f32, thick: f32) -> (f32, f32) {
    let ppp = p.pixels_per_point();
    let px = (thick * ppp).round().max(1.0);
    let c = centre * ppp;
    // Odd widths centre on a pixel's middle, even ones on a pixel edge.
    let c = if px as i32 % 2 == 1 { c.floor() + 0.5 } else { c.round() };
    (px / ppp, c / ppp)
}

/// A crisp "+": two filled bars on whole pixels, arms of equal length.
pub fn plus(p: &Painter, centre: Pos2, arm: f32, thick: f32, color: Color32) {
    let (t, cx) = snap(p, centre.x, thick);
    let (_, cy) = snap(p, centre.y, thick);
    let ppp = p.pixels_per_point();
    let a = ((arm - t / 2.0) * ppp).round().max(1.0) / ppp + t / 2.0;
    p.rect_filled(Rect::from_center_size(pos2(cx, cy), vec2(2.0 * a, t)), 0.0, color);
    p.rect_filled(Rect::from_center_size(pos2(cx, cy - (a + t / 2.0) / 2.0), vec2(t, a - t / 2.0)), 0.0, color);
    p.rect_filled(Rect::from_center_size(pos2(cx, cy + (a + t / 2.0) / 2.0), vec2(t, a - t / 2.0)), 0.0, color);
}

/// The matching crisp "−".
pub fn minus(p: &Painter, centre: Pos2, arm: f32, thick: f32, color: Color32) {
    let (t, cx) = snap(p, centre.x, thick);
    let (_, cy) = snap(p, centre.y, thick);
    let ppp = p.pixels_per_point();
    let a = ((arm - t / 2.0) * ppp).round().max(1.0) / ppp + t / 2.0;
    p.rect_filled(Rect::from_center_size(pos2(cx, cy), vec2(2.0 * a, t)), 0.0, color);
}

/// A five-pointed star (★ favourites) of radius `r` at `c`, `filled` or
/// just its outline.
pub fn star(p: &Painter, c: Pos2, r: f32, filled: bool, color: Color32) {
    let pts: Vec<Pos2> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            c + egui::vec2(a.cos(), a.sin()) * rr
        })
        .collect();
    if filled {
        // Concave, so fill the inner pentagon and the five points separately.
        let inner: Vec<Pos2> = pts.iter().skip(1).step_by(2).copied().collect();
        p.add(egui::Shape::convex_polygon(inner, color, Stroke::NONE));
        for i in (0..10).step_by(2) {
            p.add(egui::Shape::convex_polygon(vec![pts[(i + 9) % 10], pts[i], pts[i + 1]], color, Stroke::NONE));
        }
    }
    p.add(egui::Shape::closed_line(pts, Stroke::new(1.2, color)));
}
