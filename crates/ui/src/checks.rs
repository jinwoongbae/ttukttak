//! Checks that the shared parts put their words where the eye expects:
//! each part is drawn headless with the real Korean UI font, and the ink of
//! its words is measured against the box it sits in. A part that drifts by
//! more than a pixel fails here instead of on screen.

use egui::{Color32, Rect, Shape};

use crate::controls::ink_span;
use crate::theme::{self, Accent};

const ACCENT: Accent = Accent { main: Color32::from_rgb(234, 88, 74), dim: Color32::from_rgb(112, 46, 42) };

/// What `add` drew, flattened, after a first frame that installs the fonts.
fn draw(mut add: impl FnMut(&mut egui::Ui)) -> Vec<Shape> {
    let ctx = egui::Context::default();
    theme::apply(&ctx, ACCENT, theme::system_korean_font());
    let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), ..Default::default() };
    ctx.run_ui(input(), |ui| add(ui)).textures_delta.clear();
    let mut out = ctx.run_ui(input(), |ui| add(ui));
    out.textures_delta.clear();
    let mut shapes = Vec::new();
    for c in out.shapes {
        flatten(c.shape, &mut shapes);
    }
    shapes
}

fn flatten(s: Shape, out: &mut Vec<Shape>) {
    match s {
        Shape::Vec(v) => v.into_iter().for_each(|s| flatten(s, out)),
        s => out.push(s),
    }
}

/// The words drawn and where their ink starts and ends, top to bottom.
fn texts(shapes: &[Shape]) -> Vec<(String, f32, f32)> {
    shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Text(t) => {
                let (top, bottom) = ink_span(&t.galley);
                Some((t.galley.text().to_string(), t.pos.y + top, t.pos.y + bottom))
            }
            _ => None,
        })
        .collect()
}

fn ink(shapes: &[Shape], text: &str) -> (f32, f32) {
    let t = texts(shapes).into_iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("'{text}' was not drawn"));
    (t.1, t.2)
}

fn rects(shapes: &[Shape], pick: impl Fn(&egui::epaint::RectShape) -> bool) -> Vec<Rect> {
    shapes.iter().filter_map(|s| if let Shape::Rect(r) = s { pick(r).then_some(r.rect) } else { None }).collect()
}

/// `ink` sits in the middle of `top..bottom` within `slack` points.
fn centred(what: &str, ink: (f32, f32), top: f32, bottom: f32, slack: f32) {
    let off = (ink.0 + ink.1) / 2.0 - (top + bottom) / 2.0;
    assert!(off.abs() <= slack, "{what}: ink {:.1}..{:.1} in {top:.1}..{bottom:.1} is {off:+.2} off the middle", ink.0, ink.1);
}

#[test]
fn labels_sit_in_the_middle_of_their_box_at_every_size() {
    let words = ["사용 중", "1080p", "30", "Gemini", "세로", "한글 기본", "×0.5"];
    for size in [10.5, 11.5, 12.5, 13.5, 16.0, 22.0] {
        for h in [18.0, 22.0, 26.0, 28.0] {
            let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, h));
            let shapes = draw(|ui| {
                for w in words {
                    crate::controls::text_centered(ui.painter(), rect, w, egui::FontId::proportional(size), Color32::WHITE);
                }
            });
            for w in words {
                centred(&format!("'{w}' at {size}pt in {h}"), ink(&shapes, w), rect.top(), rect.bottom(), 0.6);
            }
        }
    }
}

#[test]
fn joined_buttons_centre_their_words_in_the_chosen_box_and_the_track() {
    let shapes = draw(|ui| {
        ui.set_width(300.0);
        crate::controls::segmented(ui, Some(1), &[(0, "720p", ""), (1, "1080p", ""), (2, "4K", "")], None);
        crate::controls::segmented(ui, Some(false), &[(false, "세로", ""), (true, "가로", "")], None);
    });
    let chosen = rects(&shapes, |r| r.stroke.color == ACCENT.main);
    assert_eq!(chosen.len(), 2, "one chosen box per row");
    centred("1080p in its box", ink(&shapes, "1080p"), chosen[0].top(), chosen[0].bottom(), 0.6);
    centred("세로 in its box", ink(&shapes, "세로"), chosen[1].top(), chosen[1].bottom(), 0.6);
    let tracks = rects(&shapes, |r| r.fill == theme::SURFACE);
    centred("720p in the track", ink(&shapes, "720p"), tracks[0].top(), tracks[0].bottom(), 0.6);
    centred("가로 in the track", ink(&shapes, "가로"), tracks[1].top(), tracks[1].bottom(), 0.6);
}

#[test]
fn a_badge_centres_its_words_and_sits_level_with_the_words_beside_it() {
    let font = egui::FontId::proportional(12.0);
    let shapes = draw(|ui| {
        let p = ui.painter();
        p.text(egui::pos2(10.0, 20.0), egui::Align2::LEFT_TOP, "맑은 고딕", font.clone(), Color32::WHITE);
        let mid = crate::controls::letters_middle(p, &font, 20.0);
        crate::controls::badge(p, egui::pos2(80.0, mid), "사용 중", ACCENT.dim, Color32::WHITE);
    });
    let pill = rects(&shapes, |r| r.fill == ACCENT.dim)[0];
    centred("badge words in the pill", ink(&shapes, "사용 중"), pill.top(), pill.bottom(), 0.6);
    centred("pill beside its neighbour", ink(&shapes, "맑은 고딕"), pill.top(), pill.bottom(), 1.0);
}

#[test]
fn panel_tabs_at_a_panels_top_centre_their_words_between_the_edge_and_the_line() {
    let mut page = 0;
    let shapes = draw(|ui| {
        egui::Frame::new().inner_margin(7).show(ui, |ui| crate::controls::panel_tabs(ui, &mut page, &[(0, "미디어"), (1, "글자"), (2, "전환")]));
    });
    let line = rects(&shapes, |r| r.fill == ACCENT.main)[0];
    centred("미디어 between edge and line", ink(&shapes, "미디어"), 0.0, line.top(), 1.0);
}

#[test]
fn list_rows_and_setting_rows_centre_their_words() {
    let mut gap = 0.0;
    let shapes = draw(|ui| {
        gap = ui.spacing().item_spacing.y;
        let (r, _) = crate::controls::list_row(ui, 200.0, theme::height::ROW, true);
        crate::controls::row_text(ui.painter(), r, crate::controls::ROW_INSET, "2026년 12월 21일", Color32::WHITE);
        crate::controls::setting_row(ui, "초당 프레임", |ui| {
            ui.label("x");
        });
    });
    let row = rects(&shapes, |r| r.fill == ACCENT.dim)[0];
    centred("list row words", ink(&shapes, "2026년 12월 21일"), row.top(), row.bottom(), 0.6);
    let (t, b) = ink(&shapes, "초당 프레임");
    let top = row.bottom() + gap;
    centred("setting row name", (t, b), top, top + theme::height::CONTROL, 0.6);
}

#[test]
fn file_tabs_centre_their_names() {
    use crate::tabs::{Badge, Tab};
    let shapes = draw(|ui| {
        let tabs = [
            Tab { name: "새 문서".into(), dirty: false, tip: String::new(), badge: Badge::Blank },
            Tab { name: "도면 1층".into(), dirty: false, tip: String::new(), badge: Badge::Letters("DWG", Color32::from_rgb(200, 70, 60)) },
        ];
        crate::tabs::show(ui, &tabs, 0, "새 탭");
    });
    let tab = rects(&shapes, |r| r.fill == theme::RAISED)[0];
    centred("open tab's name", ink(&shapes, "새 문서"), tab.top(), tab.bottom(), 0.6);
    let badge = rects(&shapes, |r| r.fill == Color32::from_rgb(200, 70, 60).gamma_multiply(0.7))[0];
    centred("badge letters", ink(&shapes, "DWG"), badge.top(), badge.bottom(), 0.6);
}

#[test]
fn dialog_buttons_centre_their_words() {
    let shapes = draw(|ui| {
        ui.add(crate::dialog::button("저장 안 함"));
        ui.add(crate::dialog::primary("저장"));
        ui.add_enabled(false, crate::dialog::button("1080p"));
    });
    for (t, top, bottom) in texts(&shapes) {
        let b = rects(&shapes, |r| r.rect.top() <= top && r.rect.bottom() >= bottom)[0];
        centred(&format!("dialog button '{t}'"), (top, bottom), b.top(), b.bottom(), 0.6);
    }
}

/// egui's own buttons (menus, small panel buttons) place words by their line,
/// not their ink: up to a pixel low. Held to that pixel so it cannot grow.
#[test]
fn egui_buttons_stay_within_a_pixel() {
    let shapes = draw(|ui| {
        let _ = ui.button("되돌리기");
        let _ = ui.button("1080p");
    });
    let boxes = rects(&shapes, |r| r.fill != Color32::TRANSPARENT);
    for (t, top, bottom) in texts(&shapes) {
        let b = boxes.iter().find(|b| b.top() <= top && b.bottom() >= bottom).unwrap_or_else(|| panic!("no button around '{t}'"));
        centred(&format!("egui button '{t}'"), (top, bottom), b.top(), b.bottom(), 1.0);
    }
}

/// egui's own widgets, given `words`, centre the ink like ours (half a pixel
/// left over goes above the words).
#[test]
fn egui_widgets_given_words_centre_their_ink() {
    let mut on = true;
    let mut pick = 0;
    let shapes = draw(|ui| {
        use crate::controls::{small_words, words};
        let _ = ui.button(words(ui, "1080p"));
        let _ = ui.button(words(ui, "되돌리기"));
        let _ = ui.button(words(ui, egui::RichText::new("크게 30").size(16.0).strong()));
        let _ = ui.small_button(small_words(ui, "작게 4K"));
        ui.checkbox(&mut on, words(ui, "격자 맞춤"));
        egui::ComboBox::from_id_salt("c").selected_text(words(ui, "A4 (210×297)")).show_ui(ui, |_| {});
        ui.selectable_value(&mut pick, 0, words(ui, "고른 24"));
    });
    let boxes = rects(&shapes, |r| r.fill != Color32::TRANSPARENT);
    for (t, top, bottom) in texts(&shapes) {
        let b = boxes.iter().filter(|b| b.top() <= top && b.bottom() >= bottom).min_by(|a, b| a.height().total_cmp(&b.height()));
        let b = b.unwrap_or_else(|| panic!("no box around '{t}'"));
        centred(&format!("egui widget '{t}'"), (top, bottom), b.top(), b.bottom(), 0.6);
    }
}
