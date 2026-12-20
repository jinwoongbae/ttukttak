//! Picking a colour the same way in every 뚝딱 program: swatches, the theme
//! and standard palette, a chooser for any colour (field, hue bar, code and
//! R G B), and `color_well`, a small box that opens all of that.

use egui::{self, Color32, Rect, Sense, Stroke, ecolor::Hsva};

use crate::controls::accent;
use crate::theme;

/// Office-like theme colours: the top row, then tints and shades of each below.
pub const THEME: [(u8, u8, u8); 10] = [
    (0, 0, 0), (255, 255, 255), (231, 230, 230), (68, 84, 106), (68, 114, 196),
    (237, 125, 49), (165, 165, 165), (255, 192, 0), (91, 155, 213), (112, 173, 71),
];

/// Strong plain colours, one row under the theme ones.
pub const STANDARD: [(u8, u8, u8); 10] = [
    (192, 0, 0), (255, 0, 0), (255, 192, 0), (255, 255, 0), (146, 208, 80),
    (0, 176, 80), (0, 176, 240), (0, 112, 192), (0, 32, 96), (112, 48, 160),
];

/// The size of a palette swatch, and the gap between two.
pub const SWATCH: f32 = 18.0;
pub const GAP: f32 = 4.0;
/// A palette ten swatches across.
pub const PALETTE_W: f32 = 10.0 * SWATCH + 9.0 * GAP;

/// A tint (t > 0, toward white) or shade (t < 0, toward black) of a colour.
pub fn tint(c: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let f = |v: u8| {
        let v = v as f32;
        (if t >= 0.0 { v + (255.0 - v) * t } else { v * (1.0 + t) }).round() as u8
    };
    (f(c.0), f(c.1), f(c.2))
}

/// One swatch; true when clicked.
pub fn swatch(ui: &mut egui::Ui, c: (u8, u8, u8), size: f32, selected: bool, tip: &str) -> bool {
    let resp = swatch_tile(ui, c, egui::vec2(size, size), selected);
    let resp = if tip.is_empty() { resp } else { resp.on_hover_text(tip) };
    resp.clicked()
}

/// A colour tile of any size, the one way every program shows a colour to
/// pick: a faint edge so dark colours show on the dark panel, ringed in the
/// accent when `selected` and in white under the pointer. The response for
/// tips and right clicks.
pub fn swatch_tile(ui: &mut egui::Ui, c: (u8, u8, u8), size: egui::Vec2, selected: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 3.0, Color32::from_rgb(c.0, c.1, c.2));
    p.rect_stroke(r, 3.0, Stroke::new(1.0, Color32::from_white_alpha(28)), egui::StrokeKind::Inside);
    if resp.is_pointer_button_down_on() {
        p.rect_filled(r, 3.0, theme::PRESS_SHADE);
    }
    if selected || resp.hovered() {
        swatch_ring(p, r, if selected { accent(ui).main } else { Color32::WHITE });
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The hover/selected mark, kept inside the swatch so it never touches a neighbour:
/// a 2px ring in `col` with a thin dark line inside so it shows on any colour.
pub fn swatch_ring(p: &egui::Painter, r: Rect, col: Color32) {
    p.rect_stroke(r, 3.0, Stroke::new(2.0, col), egui::StrokeKind::Inside);
    p.rect_stroke(r.shrink(2.0), 1.5, Stroke::new(1.0, Color32::from_black_alpha(150)), egui::StrokeKind::Inside);
}

/// A small caption over a part of a palette.
pub fn caption(ui: &mut egui::Ui, t: &str) {
    crate::text::caption(ui, t);
}

/// 테마 색 (the row, then five rows of tints and shades) and 표준 색, `sz`
/// big; the one clicked. `cur` is ringed.
pub fn theme_palette(ui: &mut egui::Ui, sz: f32, cur: Option<(u8, u8, u8)>) -> Option<(u8, u8, u8)> {
    let mut chosen = None;
    caption(ui, "테마 색");
    ui.horizontal(|ui| {
        for c in THEME {
            if swatch(ui, c, sz, cur == Some(c), "") {
                chosen = Some(c);
            }
        }
    });
    ui.add_space(2.0);
    for row in 0..5 {
        ui.horizontal(|ui| {
            for c in THEME {
                // Black gets lighter greys and white darker ones; the rest tints then shades.
                let t = match c {
                    (0, 0, 0) => [0.5, 0.35, 0.25, 0.15, 0.05][row],
                    (255, 255, 255) => [-0.05, -0.15, -0.25, -0.35, -0.5][row],
                    _ => [0.8, 0.6, 0.4, -0.25, -0.5][row],
                };
                let c = tint(c, t);
                if swatch(ui, c, sz, cur == Some(c), "") {
                    chosen = Some(c);
                }
            }
        });
    }
    caption(ui, "표준 색");
    ui.horizontal(|ui| {
        for c in STANDARD {
            if swatch(ui, c, sz, cur == Some(c), "") {
                chosen = Some(c);
            }
        }
    });
    chosen
}

/// The "다른 색…" row: a small colour wheel and its words; true when clicked.
pub fn more_row(ui: &mut egui::Ui, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), Sense::click());
    ui.painter().rect_filled(r, 4.0, crate::controls::hand_fill(&resp, Color32::TRANSPARENT, theme::HOVER));
    let wc = egui::pos2(r.left() + 14.0, r.center().y);
    for k in 0..12 {
        let a0 = k as f32 / 12.0 * std::f32::consts::TAU;
        let a1 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
        let col: Color32 = Hsva::new(k as f32 / 12.0, 0.85, 0.95, 1.0).into();
        ui.painter().add(egui::Shape::convex_polygon(vec![wc, wc + egui::vec2(a0.cos(), a0.sin()) * 8.0, wc + egui::vec2(a1.cos(), a1.sin()) * 8.0], col, Stroke::NONE));
    }
    ui.painter().text(egui::pos2(r.left() + 32.0, r.center().y), egui::Align2::LEFT_CENTER, if open { "다른 색 닫기" } else { "다른 색…" }, egui::FontId::proportional(13.0), theme::TEXT);
    resp.clicked()
}

/// A chooser for any colour: a saturation/brightness field, a hue bar, the
/// old and new colour side by side, hex and R G B fields, and "이 색 적용"
/// (with "내 색에 넣기" beside it when `keep`). The colour when one of
/// them is pressed, and whether it was "내 색에 넣기".
pub fn custom_color(ui: &mut egui::Ui, id: egui::Id, start: Color32, keep: bool) -> Option<(Color32, bool)> {
    let hsv_id = id.with("hsv");
    let hex_id = id.with("hex");
    let mut hsv: Hsva = ui.data(|d| d.get_temp(hsv_id)).unwrap_or_else(|| Hsva::from(start));
    let w = ui.available_width();
    let mut changed = false;
    changed |= sat_value_field(ui, &mut hsv, w);
    ui.add_space(6.0);
    changed |= hue_bar(ui, &mut hsv, w);
    ui.add_space(8.0);
    let mut col: Color32 = hsv.into();
    values(ui, start, &mut hsv, &mut col, hex_id);
    if changed {
        ui.data_mut(|d| d.remove::<String>(hex_id));
    }
    ui.data_mut(|d| d.insert_temp(hsv_id, hsv));
    ui.add_space(8.0);
    let a = accent(ui);
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let keep_w = if keep { 104.0 } else { 0.0 };
        if keep && ui.add_sized([keep_w, 30.0], crate::widgets::button("내 색에 넣기")).on_hover_text("이 색을 '내 색'에 넣어 두기").clicked() {
            out = Some((col, true));
        }
        let apply_w = if keep { w - keep_w - 6.0 } else { w };
        let apply = ui.add_sized([apply_w, 30.0], crate::widgets::button(egui::RichText::new("이 색 적용").color(Color32::WHITE).strong()).fill(a.dim).stroke(Stroke::new(1.0, a.main)));
        if apply.clicked() {
            ui.data_mut(|d| d.remove::<Hsva>(hsv_id));
            out = Some((col, false));
        }
    });
    out
}

/// Saturation (x) and brightness (y) for the chosen hue; true when moved.
fn sat_value_field(ui: &mut egui::Ui, hsv: &mut Hsva, w: f32) -> bool {
    let mut changed = false;
    let (field, resp) = ui.allocate_exact_size(egui::vec2(w, 132.0), Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        hsv.s = ((p.x - field.left()) / field.width()).clamp(0.0, 1.0);
        hsv.v = 1.0 - ((p.y - field.top()) / field.height()).clamp(0.0, 1.0);
        changed = true;
    }
    let n = 24;
    let mut mesh = egui::Mesh::default();
    for j in 0..=n {
        for i in 0..=n {
            let (x, y) = (i as f32 / n as f32, j as f32 / n as f32);
            let col: Color32 = Hsva::new(hsv.h, x, 1.0 - y, 1.0).into();
            mesh.colored_vertex(field.min + egui::vec2(x * field.width(), y * field.height()), col);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = (j * (n + 1) + i) as u32;
            let b = a + 1;
            let c = a + (n + 1) as u32;
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(b, c + 1, c);
        }
    }
    let p = ui.painter();
    p.add(mesh);
    p.rect_stroke(field, 4.0, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let knob = egui::pos2(field.left() + hsv.s * field.width(), field.top() + (1.0 - hsv.v) * field.height());
    p.circle_stroke(knob, 6.0, Stroke::new(2.0, Color32::WHITE));
    p.circle_stroke(knob, 7.5, Stroke::new(1.0, Color32::from_black_alpha(140)));
    changed
}

/// The hue bar; true when moved.
fn hue_bar(ui: &mut egui::Ui, hsv: &mut Hsva, w: f32) -> bool {
    let mut changed = false;
    let (bar, resp) = ui.allocate_exact_size(egui::vec2(w, 14.0), Sense::click_and_drag());
    if let Some(pt) = resp.interact_pointer_pos() {
        hsv.h = ((pt.x - bar.left()) / bar.width()).clamp(0.0, 0.9999);
        changed = true;
    }
    let mut mesh = egui::Mesh::default();
    let segs = 36;
    for k in 0..=segs {
        let t = k as f32 / segs as f32;
        let col: Color32 = Hsva::new(t, 1.0, 1.0, 1.0).into();
        let x = bar.left() + t * bar.width();
        mesh.colored_vertex(egui::pos2(x, bar.top()), col);
        mesh.colored_vertex(egui::pos2(x, bar.bottom()), col);
    }
    for k in 0..segs as u32 {
        let a = k * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    let p = ui.painter();
    p.add(mesh);
    let hx = bar.left() + hsv.h * bar.width();
    let handle = Rect::from_center_size(egui::pos2(hx, bar.center().y), egui::vec2(6.0, 18.0));
    p.rect_filled(handle, 3.0, Color32::WHITE);
    p.rect_stroke(handle, 3.0, Stroke::new(1.0, Color32::from_black_alpha(140)), egui::StrokeKind::Outside);
    changed
}

/// Old | new, then hex and R G B (typing in them changes the colour).
fn values(ui: &mut egui::Ui, start: Color32, hsv: &mut Hsva, col: &mut Color32, hex_id: egui::Id) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(52.0, 44.0), Sense::hover());
        let (top, bottom) = r.split_top_bottom_at_fraction(0.5);
        let p = ui.painter();
        p.rect_filled(top, egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }, start);
        p.rect_filled(bottom, egui::CornerRadius { nw: 0, ne: 0, sw: 5, se: 5 }, *col);
        p.rect_stroke(r, 5.0, Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let mut hex: String = ui.data(|d| d.get_temp(hex_id)).unwrap_or_else(|| format!("#{:02X}{:02X}{:02X}", col.r(), col.g(), col.b()));
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("코드").size(11.5).color(theme::TEXT_DIM));
                let r = ui.add(egui::TextEdit::singleline(&mut hex).desired_width(76.0).font(egui::TextStyle::Monospace));
                if r.changed() {
                    let h = hex.trim().trim_start_matches('#');
                    if h.len() == 6
                        && let Ok(v) = u32::from_str_radix(h, 16)
                    {
                        let c = Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
                        *hsv = Hsva::from(c);
                        *col = c;
                    }
                    ui.data_mut(|d| d.insert_temp(hex_id, hex.clone()));
                } else if !r.has_focus() {
                    ui.data_mut(|d| d.remove::<String>(hex_id));
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let mut rgb = [col.r(), col.g(), col.b()];
                let mut edited = false;
                for (k, label) in ["R", "G", "B"].iter().enumerate() {
                    ui.label(egui::RichText::new(*label).size(11.0).color(theme::TEXT_DIM));
                    // Fixed width: the popup mustn't grow when 9 becomes 10 or 100.
                    edited |= ui.add(crate::widgets::number(&mut rgb[k]).range(0..=255).width(36.0)).changed();
                }
                if edited {
                    *col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    *hsv = Hsva::from(*col);
                    ui.data_mut(|d| d.remove::<String>(hex_id));
                }
            });
        });
    });
}

/// A checkerboard under see-through colours.
fn checkers(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 3.0, Color32::from_gray(200));
    let k = 5.0;
    let (nx, ny) = ((r.width() / k).ceil() as i32, (r.height() / k).ceil() as i32);
    for j in 0..ny {
        for i in 0..nx {
            if (i + j) % 2 == 0 {
                continue;
            }
            let c = Rect::from_min_size(r.min + egui::vec2(i as f32 * k, j as f32 * k), egui::vec2(k, k)).intersect(r);
            p.rect_filled(c, 0.0, Color32::from_gray(140));
        }
    }
}

/// Colours picked lately in any well, newest first (for this run).
fn recent_id() -> egui::Id {
    egui::Id::unique("ttukttak-ui::color::recent")
}

/// A colour well: the colour (RGBA, not premultiplied) in a small box that
/// opens the series' palette: theme and standard colours, those used lately,
/// 불투명도 when `alpha`, and any colour under "다른 색…". Marked changed
/// when the colour changes.
pub fn color_well(ui: &mut egui::Ui, rgba: &mut [u8; 4], alpha: bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(40.0, 22.0), Sense::click());
    let id = resp.id;
    let pop = id.with("pop");
    let open = egui::Popup::is_id_open(ui.ctx(), pop);
    {
        let p = ui.painter();
        if rgba[3] < 255 {
            checkers(p, rect.shrink(3.0));
        }
        p.rect_filled(rect.shrink(3.0), 3.0, Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]));
        if resp.is_pointer_button_down_on() {
            p.rect_filled(rect.shrink(3.0), 3.0, theme::PRESS_SHADE);
        }
        let edge = if open { accent(ui).main } else if resp.hovered() { Color32::from_rgb(110, 118, 130) } else { Color32::from_rgb(72, 78, 88) };
        p.rect_stroke(rect, 5.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    }
    resp = resp.on_hover_text(format!("#{:02X}{:02X}{:02X}{}\n눌러서 색 고르기", rgba[0], rgba[1], rgba[2], if alpha && rgba[3] < 255 { format!(" · 불투명도 {}%", (rgba[3] as u32 * 100 + 127) / 255) } else { String::new() }));
    let cur = (rgba[0], rgba[1], rgba[2]);
    let mut changed = false;
    crate::widgets::drop_down(&resp).id(pop).show(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(GAP, GAP);
        ui.set_width(PALETTE_W);
        ui.set_max_width(PALETTE_W);
        let mut chosen = theme_palette(ui, SWATCH, Some(cur));
        let mut recent: Vec<(u8, u8, u8)> = ui.data(|d| d.get_temp(recent_id())).unwrap_or_default();
        if !recent.is_empty() {
            caption(ui, "최근에 쓴 색");
            ui.horizontal(|ui| {
                for &c in &recent {
                    if swatch(ui, c, SWATCH, c == cur, "") {
                        chosen = Some(c);
                    }
                }
            });
        }
        if alpha {
            caption(ui, "불투명도");
            let mut pct = (rgba[3] as f32 * 100.0 / 255.0).round();
            ui.spacing_mut().slider_width = PALETTE_W - 64.0;
            if ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).suffix("%").fixed_decimals(0)).changed() {
                rgba[3] = (pct * 255.0 / 100.0).round() as u8;
                changed = true;
            }
        }
        ui.add_space(4.0);
        ui.separator();
        let more_id = id.with("more");
        let mut more = ui.data(|d| d.get_temp::<bool>(more_id).unwrap_or(false));
        if more_row(ui, more) {
            more = !more;
            ui.data_mut(|d| d.insert_temp(more_id, more));
        }
        if more && let Some((c, _)) = custom_color(ui, id.with("custom"), Color32::from_rgb(cur.0, cur.1, cur.2), false) {
            chosen = Some((c.r(), c.g(), c.b()));
        }
        if let Some(c) = chosen {
            (rgba[0], rgba[1], rgba[2]) = c;
            recent.retain(|r| *r != c);
            recent.insert(0, c);
            recent.truncate(10);
            ui.data_mut(|d| {
                d.insert_temp(recent_id(), recent);
                d.insert_temp(more_id, false);
            });
            changed = true;
            ui.close();
        }
    });
    if changed {
        resp.mark_changed();
    }
    resp
}
