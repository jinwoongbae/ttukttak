//! The series' look: dark chrome, the Korean UI font with 뚝딱체 for titles,
//! and widgets that keep their size under the pointer. Each program gives
//! its own accent (뚝딱캐드 blue, 뚝딱문서 green, 뚝딱클립 red).

use egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle, Visuals};

// --- Colours ------------------------------------------------------------
// Every grey the series uses has a name here; programs use these, never a
// number of their own. Darkest first.

/// Behind status bars and fields: the deepest grey.
pub const PANEL_DARK: Color32 = Color32::from_rgb(25, 28, 32);
/// Panels, toolbars, menus' ground.
pub const PANEL: Color32 = Color32::from_rgb(32, 35, 40);
/// Something sitting on a panel that is not pressed: an idle tab, the new-tab button.
pub const SUNKEN: Color32 = Color32::from_rgb(36, 40, 46);
/// Cards, joined-button tracks, list rows' ground, windows and dialogs.
pub const SURFACE: Color32 = Color32::from_rgb(38, 42, 48);
/// Widgets at rest (egui buttons, fields).
pub const WIDGET: Color32 = Color32::from_rgb(44, 48, 55);
/// Lines between parts.
pub const BORDER: Color32 = Color32::from_rgb(48, 52, 59);
/// Under the pointer.
pub const HOVER: Color32 = Color32::from_rgb(52, 57, 65);
/// Raised above the rest: the open tab.
pub const RAISED: Color32 = Color32::from_rgb(50, 55, 63);
/// Under the pointer, stronger (egui widgets).
pub const HOVER_STRONG: Color32 = Color32::from_rgb(56, 61, 70);

/// What a part looks like while held down: its pointed-at colour, a
/// little deeper. Every part that can be pressed uses this.
pub fn pressed(hover: Color32) -> Color32 {
    hover.lerp_to_gamma(Color32::BLACK, 0.22)
}

/// Over a picture-like part (a colour tile) while held down.
pub const PRESS_SHADE: Color32 = Color32::from_black_alpha(60);
/// A border that has to show: around the open tab, a hovered field.
pub const BORDER_STRONG: Color32 = Color32::from_rgb(72, 78, 88);

pub const TEXT: Color32 = Color32::from_rgb(214, 218, 224);
pub const TEXT_DIM: Color32 = Color32::from_rgb(140, 147, 158);
/// Words that cannot be used now.
pub const TEXT_OFF: Color32 = Color32::from_rgb(92, 98, 108);

/// Behind the page or canvas, around the work.
pub const DESK: Color32 = Color32::from_rgb(58, 62, 69);
/// Track rows of a timeline, alternating.
pub const ROW_EVEN: Color32 = Color32::from_rgb(30, 33, 38);
pub const ROW_ODD: Color32 = Color32::from_rgb(27, 30, 34);

/// Marks to notice that are not the accent: favourites, a picked range.
pub const HIGHLIGHT: Color32 = Color32::from_rgb(255, 204, 80);
/// Careful: unsaved, a missing file, a caution.
pub const WARN: Color32 = Color32::from_rgb(255, 196, 92);
/// Errors and what destroys (delete), as text or a mark.
pub const DANGER: Color32 = Color32::from_rgb(255, 120, 110);
/// Behind a dangerous choice under the pointer.
pub const DANGER_DIM: Color32 = Color32::from_rgb(92, 40, 44);

/// The colours of file formats, on tab badges and save choices, so a file
/// kind looks the same in every program.
pub mod format {
    use egui::Color32;
    pub const DWG: Color32 = Color32::from_rgb(200, 70, 60);
    pub const DXF: Color32 = Color32::from_rgb(52, 112, 220);
    pub const WORD: Color32 = Color32::from_rgb(52, 112, 220);
    pub const HWP: Color32 = Color32::from_rgb(28, 150, 190);
}

// --- Sizes ----------------------------------------------------------------

/// The font sizes, in points. Five, nothing in between.
pub mod size {
    /// Captions, hints, group names, counts.
    pub const SMALL: f32 = 11.5;
    /// Words on buttons, tabs and joined buttons.
    pub const BUTTON: f32 = 12.5;
    /// Body text, list rows, fields.
    pub const BODY: f32 = 13.5;
    /// Panel and dialog titles (in 뚝딱체, `title_font`).
    pub const TITLE: f32 = 16.0;
    /// The one big line of an empty screen.
    pub const DISPLAY: f32 = 20.0;
}

/// Corner radii.
pub mod radius {
    /// Buttons, fields, swatches, the chosen box in a joined row.
    pub const BUTTON: f32 = 4.0;
    /// Cards, list rows, joined-button tracks, floating bars.
    pub const CARD: f32 = 6.0;
    /// Windows, dialogs, menus, tabs.
    pub const WINDOW: f32 = 8.0;
}

/// Spacing steps between and inside parts.
pub mod space {
    pub const XS: f32 = 2.0;
    pub const S: f32 = 4.0;
    pub const M: f32 = 8.0;
    pub const L: f32 = 12.0;
    pub const XL: f32 = 20.0;
    /// Inside a side panel, on every side.
    pub const PANEL: f32 = 10.0;
}

/// How tall interactive parts are.
pub mod height {
    /// Small icon buttons, joined buttons, setting rows, fields.
    pub const CONTROL: f32 = 26.0;
    /// One-line list rows and menu-like rows.
    pub const ROW: f32 = 28.0;
    /// Big ribbon buttons (icon over name).
    pub const TOOL: f32 = 56.0;
}

/// A program's own colour: `main` for marks and the chosen, `dim` behind them.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pub main: Color32,
    pub dim: Color32,
}

/// 뚝딱체 Bold for the UI: the 2,350 common Hangul syllables, Latin and
/// punctuation (anything else falls back to the UI font).
pub const TTUKTTAK_BOLD_UI: &[u8] = include_bytes!("../assets/fonts/Ttukttak-Bold-ui.ttf");

/// The family for titles: 뚝딱체 Bold, the 뚝딱 series' own typeface.
pub fn title_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(TITLE.into()))
}

const TITLE: &str = "ttukttak";

/// How far the letters' middle sits below the middle of their line, for a
/// proportional font of `size` points: measured from the ink of "가" in the
/// font actually installed, so text of any size lands in the middle of its
/// box (the Korean UI fonts sit low in egui's line, small sizes less so).
/// Used by `controls::text_centered`; nothing else should nudge text by hand.
pub fn text_lift(ctx: &egui::Context, size: f32) -> f32 {
    let g = ctx.fonts_mut(|f| f.layout_no_wrap("가".into(), FontId::proportional(size), Color32::WHITE));
    let Some(row) = g.rows.first() else { return 0.0 };
    let Some(glyph) = row.row.glyphs.first() else { return 0.0 };
    let top = row.pos.y + glyph.pos.y + glyph.uv_rect.offset.y;
    top + glyph.uv_rect.size.y / 2.0 - g.size().y / 2.0
}

/// The first Korean UI font installed: Malgun Gothic, NanumGothic or Gulim
/// on Windows, Apple SD Gothic Neo on a Mac, Noto Sans CJK on Linux.
pub fn system_korean_font() -> Option<egui::FontData> {
    let win = std::env::var("WINDIR").map(|w| std::path::PathBuf::from(w).join("Fonts")).unwrap_or_else(|_| "C:/Windows/Fonts".into());
    let places = [
        win.join("malgun.ttf"),
        win.join("NanumGothic.ttf"),
        win.join("gulim.ttc"),
        "/System/Library/Fonts/AppleSDGothicNeo.ttc".into(),
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc".into(),
    ];
    places.iter().find_map(|p| std::fs::read(p).ok()).map(egui::FontData::from_owned)
}

/// The Korean UI font first, so Hangul and Latin share one typeface; titles
/// in 뚝딱체.
fn install_fonts(ctx: &egui::Context, korean: Option<egui::FontData>) {
    let mut defs = egui::FontDefinitions::default();
    if let Some(fd) = korean {
        defs.font_data.insert("korean".into(), fd.into());
        defs.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "korean".into());
        // Monospace keeps its Latin font; Hangul falls back to this one.
        defs.families.entry(egui::FontFamily::Monospace).or_default().push("korean".into());
    }
    defs.font_data.insert(TITLE.into(), egui::FontData::from_static(TTUKTTAK_BOLD_UI).into());
    let mut title = vec![TITLE.to_string()];
    title.extend(defs.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default());
    defs.families.insert(egui::FontFamily::Name(TITLE.into()), title);
    ctx.set_fonts(defs);
}

/// Sets the series' look on `ctx`, in `accent`. `korean`: the UI font for
/// Hangul (and Latin with it), say from `system_korean_font`.
pub fn apply(ctx: &egui::Context, accent: Accent, korean: Option<egui::FontData>) {
    install_fonts(ctx, korean);
    pointer_on_clickables(ctx);
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = SURFACE;
    v.extreme_bg_color = PANEL_DARK;
    v.faint_bg_color = SUNKEN;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(radius::WINDOW as u8);
    v.menu_corner_radius = CornerRadius::same(radius::CARD as u8);
    v.selection.bg_fill = accent.dim;
    v.selection.stroke = Stroke::new(1.0, accent.main);
    v.hyperlink_color = accent.main;
    let r = CornerRadius::same(radius::BUTTON as u8);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.bg_fill = WIDGET;
    v.widgets.inactive.weak_bg_fill = WIDGET;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.bg_fill = HOVER_STRONG;
    v.widgets.hovered.weak_bg_fill = HOVER_STRONG;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    v.widgets.active.bg_fill = pressed(HOVER_STRONG);
    v.widgets.active.weak_bg_fill = pressed(HOVER_STRONG);
    v.widgets.active.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    v.widgets.open.weak_bg_fill = HOVER_STRONG;
    steady_widgets(&mut v);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(size::SMALL)),
            (TextStyle::Body, FontId::proportional(size::BODY)),
            (TextStyle::Button, FontId::proportional(size::BODY)),
            (TextStyle::Heading, title_font(size::TITLE)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(6.0, 5.0);
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        // Scroll bars keep their own strip at the side instead of floating
        // over the words and buttons at the edge; faintly there at rest so
        // it shows there is more.
        s.spacing.scroll = egui::style::ScrollStyle { bar_width: 6.0, bar_inner_margin: 4.0, dormant_handle_opacity: 0.45, ..egui::style::ScrollStyle::solid() };
    });
}

/// Anything you click (a button, a card, a row, a tab, a swatch), hand-made
/// or not, shows the pointing hand when the pointer is on it, in every
/// program. Things you drag (sliders, the canvas, the timeline) and things
/// that pick their own cursor (text fields, resize edges) are left alone.
fn pointer_on_clickables(ctx: &egui::Context) {
    let flag = egui::Id::unique("ttukttak-pointer-on-clickables");
    if ctx.data(|d| d.get_temp::<bool>(flag)).is_some() {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(flag, true));
    ctx.on_end_pass(
        "ttukttak-pointer",
        std::sync::Arc::new(|ui: &mut egui::Ui| {
            let ctx = ui.ctx();
            if ctx.output(|o| o.cursor_icon) != egui::CursorIcon::Default {
                return;
            }
            let click = ctx.viewport(|v| {
                v.interact_widgets.hovered.iter().any(|id| {
                    v.this_pass.widgets.get(*id).is_some_and(|w| w.enabled && w.sense.senses_click() && !w.sense.senses_drag())
                })
            });
            if click {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }),
    );
}

/// Every widget state gets a 1px border (clear where none shows) and no
/// grow-on-hover. egui keeps a button's size steady across hover only when
/// the states agree on these; a button given its own `.stroke(...)` would
/// otherwise shrink a pixel on hover and make its window jump in size.
fn steady_widgets(v: &mut Visuals) {
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.expansion = 0.0;
        if w.bg_stroke.width != 1.0 {
            w.bg_stroke = Stroke::new(1.0, if w.bg_stroke.width > 0.0 { w.bg_stroke.color } else { Color32::TRANSPARENT });
        }
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // egui's own widgets, to check the theme keeps their size
mod tests {
    use egui::{self, Color32, Stroke};

    /// Lays out buttons (plain and with their own colours) and returns their
    /// sizes, with the pointer resting on the first or away from all.
    fn sizes(hover: bool) -> Vec<egui::Vec2> {
        let ctx = egui::Context::default();
        let mut v = egui::Visuals::dark();
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::GRAY);
        super::steady_widgets(&mut v);
        ctx.set_visuals_of(egui::Theme::Dark, v);
        ctx.set_theme(egui::Theme::Dark);
        let mut out = Vec::new();
        for frame in 0..3 {
            let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))), ..Default::default() };
            if hover && frame > 0 {
                input.events.push(egui::Event::PointerMoved(egui::pos2(20.0, 20.0)));
            }
            out.clear();
            let mut o = ctx.run_ui(input, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    out.push(ui.add(egui::Button::new("번역").fill(Color32::DARK_GREEN).stroke(Stroke::new(1.0, Color32::GREEN))).rect.size());
                    out.push(ui.button("취소").rect.size());
                });
            });
            o.textures_delta.clear();
        }
        out
    }

    #[test]
    fn buttons_keep_their_size_under_the_pointer() {
        assert_eq!(sizes(false), sizes(true));
    }

    /// Every kind of egui widget the program uses, laid out with the
    /// program's own look; the place and size of each.
    fn layout(pointer: Option<egui::Pos2>) -> Vec<egui::Rect> {
        let ctx = egui::Context::default();
        super::apply(&ctx, super::Accent { main: Color32::RED, dim: Color32::DARK_RED }, None);
        let mut out = Vec::new();
        let (mut on, mut off, mut n, mut f, mut text, mut col) = (true, false, 1, 0.5f32, String::from("글자"), Color32::RED);
        for frame in 0..4 {
            let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))), ..Default::default() };
            if let Some(p) = pointer.filter(|_| frame > 0) {
                input.events.push(egui::Event::PointerMoved(p));
            }
            out.clear();
            let mut o = ctx.run_ui(input, |ui| {
                ui.horizontal_wrapped(|ui| {
                    out.push(ui.button("버튼").rect);
                    out.push(ui.small_button("작은").rect);
                    out.push(ui.add(egui::Button::new("틀 없음").frame(false)).rect);
                    out.push(ui.add(egui::Button::new("색").fill(Color32::DARK_GREEN).stroke(Stroke::new(1.0, Color32::GREEN))).rect);
                    out.push(ui.add(egui::Button::selectable(true, "고름")).rect);
                    out.push(ui.selectable_label(false, "안 고름").rect);
                    out.push(ui.checkbox(&mut on, "체크").rect);
                    out.push(ui.radio(off, "라디오").rect);
                    out.push(ui.toggle_value(&mut off, "토글").rect);
                    out.push(ui.add(egui::DragValue::new(&mut n)).rect);
                    out.push(ui.add(egui::Slider::new(&mut f, 0.0..=1.0)).rect);
                    out.push(egui::ComboBox::from_id_salt("c").selected_text("목록").show_ui(ui, |_| {}).response.rect);
                    out.push(ui.menu_button("메뉴", |_| {}).response.rect);
                    out.push(ui.color_edit_button_srgba(&mut col).rect);
                    out.push(ui.add(egui::TextEdit::singleline(&mut text).desired_width(80.0)).rect);
                    out.push(ui.hyperlink_to("링크", "https://example.com").rect);
                });
                out.push(egui::CollapsingHeader::new("접기").show(ui, |ui| ui.label("안")).header_response.rect);
            });
            o.textures_delta.clear();
        }
        out
    }

    #[test]
    fn nothing_moves_or_resizes_under_the_pointer() {
        let still = layout(None);
        for (i, r) in still.iter().enumerate() {
            let hovered = layout(Some(r.center()));
            assert_eq!(still, hovered, "widget {i} changed size (or moved others) when pointed at");
        }
    }
}
