//! The window: library on the left, preview in the middle, the clip's
//! settings on the right, the timeline below.

mod checks;
pub mod cli;
pub mod describe;
pub mod headless;
pub mod mcp;
pub mod ops;
mod files;
mod keys;
mod menu;
mod side;
mod tabs;
mod toolbar;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, RichText};

use crate::entities::media::library::{Library, Loaded};
use crate::entities::project::model::*;
use crate::features::export::ui::Dialog as ExportDialog;
use crate::features::history::model::History;
use crate::features::import::model::{Importer, Place};
use crate::features::playback::model::Player;
use crate::features::grid_snap::{self, model::Grid};
use crate::features::{titles, transition};
use crate::shared::ui::strip::Strip;
use crate::shared::lib::{ffmpeg, timecode};
use crate::shared::ui::controls::small_icon;
use crate::shared::ui::icons::Icon;
use crate::shared::ui::theme;
use crate::widgets::library::{self, Tab};
use crate::widgets::timeline::Timeline;
use crate::widgets::viewer::{Picture, Viewer};
use crate::widgets::inspector;
use ttukttak_ui::controls::reveal;
use ttukttak_ui::widgets::{Combo, button, choose};

/// What waits for the "save first?" answer.
#[derive(Clone)]
enum Then {
    /// Closing the window (asked for each project with changes in turn).
    Close,
    /// Closing the tab on screen.
    CloseTab,
}

pub struct App {
    /// `TTUK_PERF`: frame timing (see `ttukttak_ui::perf`).
    perf: Option<ttukttak_ui::perf::Perf>,
    /// Where the window was, without a minimized window's place.
    window: ttukttak_app::window::WindowMemory,
    project: Project,
    path: Option<PathBuf>,
    /// The project as last saved (or opened), to tell whether it changed.
    saved: Project,
    history: History,
    playhead: f64,
    selected: Vec<Id>,
    /// Clips copied: (track index, clip), and the earliest start among them.
    clipboard: Option<(Vec<(usize, Clip)>, f64)>,
    library: Library,
    importer: Importer,
    strips: HashMap<Id, Strip>,
    player: Player,
    /// The project as last handed to the player.
    shared: Arc<Project>,
    viewer: Viewer,
    timeline: Timeline,
    tab: Tab,
    grid: Grid,
    /// Preview pixels across: 1 full, 0.5 half.
    quality: f32,
    export: Option<ExportDialog>,
    ask_save: Option<Then>,
    allow_close: bool,
    status: String,
    /// The mouse is moving something (no undo step until it lets go).
    busy: bool,
    frames: u64,
    /// The window title last sent: sent again only when it changes, as
    /// sending it makes the window draw again.
    shown_title: String,
    capture: Option<PathBuf>,
    /// Projects being read in the background (ttukttak_app::opening).
    opener: ttukttak_app::opening::Opener<crate::entities::project::model::Project>,
    /// The frame to take the --capture screenshot on.
    shot_at: Option<u64>,
    /// Every open project; the one on screen is None (its state is in the fields above).
    tabs: Vec<Option<tabs::Session>>,
    cur: usize,
    /// The page of a clip's settings shown.
    insp_page: inspector::Page,
    /// Clips whose settings are in windows of their own.
    windows: Vec<side::ClipWindow>,
    /// The chosen clip whose window was last brought to the front.
    raised: Option<Id>,
    ctx: egui::Context,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, open: Option<PathBuf>, capture: Option<PathBuf>) -> Self {
        theme::apply(&cc.egui_ctx);
        let library = Library::default();
        let ctx = cc.egui_ctx.clone();
        let player = Player::new(library.audio.clone(), move || ctx.request_repaint());
        let project = Project::new();
        let mut app = App {
            perf: ttukttak_ui::perf::Perf::from_env(),
            window: ttukttak_app::window::WindowMemory::load(cc.storage.and_then(|st| st.get_string(ttukttak_app::window::KEY))),
            saved: project.clone(),
            history: History::new(&project),
            shared: Arc::new(project.clone()),
            project,
            path: None,
            playhead: 0.0,
            selected: Vec::new(),
            clipboard: None,
            library,
            importer: Importer::default(),
            strips: HashMap::new(),
            player,
            viewer: Viewer::default(),
            timeline: Timeline::default(),
            tab: Tab::Media,
            grid: Grid::default(),
            quality: 1.0,
            export: None,
            ask_save: None,
            allow_close: false,
            status: String::new(),
            busy: false,
            frames: 0,
            shown_title: String::new(),
            capture,
            opener: ttukttak_app::opening::Opener::new(&cc.egui_ctx, "프로젝트를 여는 중", |path, _| crate::entities::project::api::load(path)),
            shot_at: None,
            tabs: vec![None],
            cur: 0,
            insp_page: inspector::Page::default(),
            windows: Vec::new(),
            raised: None,
            ctx: cc.egui_ctx.clone(),
        };
        if !ffmpeg::available() {
            app.status = "FFmpeg를 찾지 못했습니다: 영상과 소리를 열 수 없습니다 (ffmpeg 폴더를 프로그램 옆에 두세요)".into();
        } else if let Some(e) = &app.player.audio_error {
            app.status = format!("소리를 낼 수 없습니다: {e}");
        }
        if let Some(path) = open {
            app.open_path(path);
        }
        app
    }

    fn dirty(&self) -> bool {
        self.project != self.saved
    }

    fn title(&self) -> String {
        let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "새 프로젝트".into());
        format!("{}{} - 뚝딱클립", if self.dirty() { "● " } else { "" }, name)
    }

    fn seek(&mut self, t: f64) {
        self.playhead = self.project.snap_frame(t.max(0.0));
        if self.player.playing() {
            self.player.play(self.playhead, &self.shared);
        }
    }

    fn toggle_play(&mut self) {
        if self.player.playing() {
            self.player.pause();
            self.playhead = self.project.snap_frame(self.playhead);
        } else {
            if self.playhead >= self.project.duration() - self.project.frame_dur() {
                self.playhead = 0.0;
            }
            self.sync_shared();
            self.player.play(self.playhead, &self.shared);
        }
    }

    fn sync_shared(&mut self) {
        if *self.shared != self.project {
            self.shared = Arc::new(self.project.clone());
            self.player.update_project(&self.shared);
        }
    }

    /// Files read in the background: into the project, onto the timeline.
    fn take_imports(&mut self, ctx: &egui::Context) {
        let mut next_at: HashMap<Option<usize>, f64> = HashMap::new();
        for (r, place) in self.importer.poll() {
            match r {
                Ok(m) => {
                    let id = self.project.add_media(m);
                    if let Some(m) = self.project.media(id).cloned() {
                        self.library.ensure(&m);
                    }
                    if let Place::Timeline(t, track) = place {
                        let at = *next_at.get(&track).unwrap_or(&t);
                        if let Some(c) = self.project.place_media(id, at, track) {
                            let end = self.project.clip(c).map(Clip::end).unwrap_or(at);
                            next_at.insert(track, end);
                            self.selected = vec![c];
                        }
                    }
                    self.status = format!("가져왔습니다: {}", self.project.media(id).map(|m| m.name()).unwrap_or_default());
                }
                Err(e) => self.status = e,
            }
        }
        for got in self.library.poll() {
            match got {
                Loaded::Strip(id, frames) => {
                    let parts: Vec<(u32, u32, &[u8])> = frames.iter().map(|f| (f.w, f.h, f.data.as_slice())).collect();
                    if let Some(s) = Strip::new(ctx, &format!("strip{id}"), &parts) {
                        self.strips.insert(id, s);
                    }
                }
                Loaded::Sound(_) => {}
                Loaded::Failed(_, e) => self.status = e,
            }
        }
    }

    fn place_at_playhead(&mut self, id: Id) {
        if let Some(c) = self.project.place_media(id, self.playhead, None) {
            self.selected = vec![c];
        }
    }

    fn library_action(&mut self, a: library::Action) {
        match a {
            library::Action::Import => self.import_dialog(),
            library::Action::Place(id) => self.place_at_playhead(id),
            library::Action::Remove(id) => {
                self.project.remove_media(id);
                self.strips.remove(&id);
            }
            library::Action::AddText(st) => self.selected = vec![titles::model::add_title(&mut self.project, st, self.playhead)],
            library::Action::AddSolid(c) => self.selected = vec![titles::model::add_solid(&mut self.project, c, self.playhead)],
            library::Action::Transition(kind) => {
                transition::model::apply(&mut self.project, &self.selected, kind);
                self.status = format!("전환 '{}'을(를) 넣었습니다", kind.label());
            }
        }
    }

    /// The row under the preview. When it is too narrow for all of it, the
    /// least needed go first: the frame size (also in the project panel),
    /// the length, the preview quality's words, the quality, the grid. The
    /// buttons and the time stay.
    fn transport(&mut self, ui: &mut egui::Ui) {
        // How wide each part was when last drawn (a guess before that).
        let id = ui.scope_id().with("transport widths");
        let mut w: [f32; 6] = ui.data(|d| d.get_temp(id)).unwrap_or([280.0, 100.0, 110.0, 130.0, 70.0, 50.0]);
        const CORE: usize = 0;
        const LENGTH: usize = 1;
        const SIZE: usize = 2;
        const QUALITY: usize = 3;
        const QUALITY_SHORT: usize = 4;
        const GRID: usize = 5;
        let gap = 12.0;
        // In that order, and once one does not fit none after it shows:
        // a later one in the room an earlier one left would come and go
        // out of order as the window is sized.
        let mut room = ui.available_width() - w[CORE];
        let mut full = false;
        let mut fits = |need: f32| {
            full = full || need + gap > room;
            if !full {
                room -= need + gap;
            }
            !full
        };
        let grid = fits(w[GRID]);
        let quality = fits(w[QUALITY_SHORT]);
        // The long words take only what is left once the short ones fit.
        let quality_words = quality && fits(w[QUALITY] - w[QUALITY_SHORT] - gap);
        let length = fits(w[LENGTH]);
        let size = fits(w[SIZE]);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let dur = self.project.duration();
            let core = ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if small_icon(ui, Icon::ToStart, false, "처음으로 (Home)").clicked() {
                    self.seek(0.0);
                }
                if small_icon(ui, Icon::PrevFrame, false, "한 프레임 뒤로 (←, Shift: 1초)").clicked() {
                    self.seek(self.playhead - self.project.frame_dur());
                }
                let playing = self.player.playing();
                if small_icon(ui, if playing { Icon::Pause } else { Icon::Play }, true, "재생 / 멈춤 (Space)").clicked() {
                    self.toggle_play();
                }
                if small_icon(ui, Icon::NextFrame, false, "한 프레임 앞으로 (→, Shift: 1초)").clicked() {
                    self.seek(self.playhead + self.project.frame_dur());
                }
                if small_icon(ui, Icon::ToEnd, false, "끝으로 (End)").clicked() {
                    self.seek(dur);
                }
                ui.add_space(10.0);
                ui.label(RichText::new(timecode::timecode(self.playhead, self.project.fps)).monospace().size(15.0).color(theme::TEXT));
            });
            w[CORE] = core.response.rect.width();
            // Parts come and go smoothly (ttukttak_ui::controls::reveal).
            let length_w = reveal(ui, id.with("length"), length, |ui| {
                ui.label(RichText::new(format!("/ {}", timecode::timecode(dur, self.project.fps))).monospace().color(theme::TEXT_DIM));
            });
            if let Some(lw) = length_w {
                w[LENGTH] = lw + ui.spacing().item_spacing.x;
            }
            // The right-hand parts slide under the left-hand ones, never over.
            let left_end = ui.min_rect().right() + 6.0;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clip = ui.clip_rect();
                ui.set_clip_rect(egui::Rect::from_x_y_ranges(left_end.max(clip.left())..=clip.right(), clip.y_range()));
                let quality_w = reveal(ui, id.with("quality"), quality, |ui| {
                    let (long, short) = match self.quality {
                        q if q >= 1.0 => ("미리보기: 선명", "선명"),
                        q if q >= 0.5 => ("미리보기: 1/2", "1/2"),
                        _ => ("미리보기: 1/4", "1/4"),
                    };
                    Combo::from_id_salt("quality")
                        .fit()
                        .selected_text(if quality_words { long } else { short })
                        .show_ui(ui, |ui| {
                            choose(ui, &mut self.quality, 1.0, "선명");
                            choose(ui, &mut self.quality, 0.5, "1/2 (빠름)");
                            choose(ui, &mut self.quality, 0.25, "1/4 (가장 빠름)");
                        })
                        .response
                        .on_hover_text("미리보기 화질");
                });
                if let Some(qw) = quality_w {
                    w[if quality_words { QUALITY } else { QUALITY_SHORT }] = qw;
                }
                let mut clicked = false;
                let size_w = reveal(ui, id.with("size"), size, |ui| {
                    clicked = ui.add(button(RichText::new(format!("{}×{} · {}fps", self.project.width, self.project.height, (self.project.fps * 100.0).round() / 100.0)).small().color(theme::TEXT)).frame(false)).on_hover_text("프로젝트 화면 모양·화질·프레임 바꾸기").on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                });
                if let Some(sw) = size_w {
                    w[SIZE] = sw;
                }
                if clicked {
                    self.selected.clear();
                }
                let grid_w = reveal(ui, id.with("grid"), grid, |ui| {
                    ui.add_space(8.0);
                    ui.spacing_mut().item_spacing.x = 2.0;
                    grid_snap::ui::controls(ui, &mut self.grid);
                });
                if let Some(gw) = grid_w {
                    w[GRID] = gw;
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(id, w));
    }

    fn timeline_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if small_icon(ui, Icon::Cut, false, "재생 위치에서 자르기 (S)\n클립을 골랐으면 그 클립만").clicked() {
                self.split();
            }
            if small_icon(ui, Icon::Delete, false, "고른 클립 지우기 (Delete)").clicked() {
                self.project.delete(&self.selected);
                self.selected.clear();
            }
            if small_icon(ui, Icon::Ripple, false, "빈틈 메우기: 영상 사이 빈 공간이 있으면 당겨줍니다\n자막·소리 등 다른 트랙도 함께 당겨 맞춥니다\n기준: 고른 클립의 트랙, 없으면 맨 아래 비디오 트랙 (V1)").clicked() {
                self.close_gaps();
            }
            ui.add_space(6.0);
            if small_icon(ui, Icon::VideoTrack, false, "비디오 트랙 추가").clicked() {
                self.project.add_track(TrackKind::Video);
            }
            if small_icon(ui, Icon::AudioTrack, false, "오디오 트랙 추가").clicked() {
                self.project.add_track(TrackKind::Audio);
            }
            self.timeline.checked.retain(|id| self.project.tracks.iter().any(|t| t.id == *id));
            let n = self.timeline.checked.len();
            if n > 0 {
                ui.add_space(6.0);
                let all: Vec<Id> = self.project.tracks.iter().map(|t| t.id).collect();
                if ui.add(button(RichText::new(format!("체크한 트랙 {n}개 지우기")).color(egui::Color32::WHITE)).fill(theme::ACCENT_DIM)).on_hover_text("체크한 트랙을 그 안의 클립과 함께 지웁니다\n(비디오·오디오는 하나씩 남깁니다 · Ctrl+Z로 되돌리기)").clicked() {
                    let ids = std::mem::take(&mut self.timeline.checked);
                    let gone = self.project.remove_tracks(&ids);
                    self.selected.retain(|c| self.project.clip(*c).is_some());
                    self.status = if gone < ids.len() { format!("트랙 {gone}개를 지웠습니다 (비디오·오디오 트랙은 하나씩 남깁니다)") } else { format!("트랙 {gone}개를 지웠습니다") };
                }
                if ui.add(button(if n == all.len() { "체크 풀기" } else { "모두 체크" })).clicked() {
                    self.timeline.checked = if n == all.len() { Vec::new() } else { all };
                }
            }
            ui.add_space(6.0);
            if small_icon(ui, Icon::Snap, self.timeline.snap, "붙이기: 클립 끝과 재생 위치에 맞춰 붙습니다").clicked() {
                self.timeline.snap = !self.timeline.snap;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if small_icon(ui, Icon::Fit, false, "전체 보기").clicked() {
                    self.timeline.fit(self.project.duration());
                }
                match ttukttak_ui::controls::zoom_bar(ui, &mut self.timeline.pps, 2.0..=1200.0, "축소 (Ctrl+휠, −)", "확대 (Ctrl+휠, +)") {
                    Some(ttukttak_ui::controls::Zoom::In) => self.timeline.zoom_by(1.4, self.playhead),
                    Some(ttukttak_ui::controls::Zoom::Out) => self.timeline.zoom_by(1.0 / 1.4, self.playhead),
                    None => {}
                }
            });
        });
    }

    /// 빈틈 메우기: on the chosen clip's track, or else the bottom video
    /// track (the main pictures); the other tracks move along.
    fn close_gaps(&mut self) {
        let main = self.selected.first().and_then(|id| self.project.find(*id)).map(|f| f.0).or_else(|| self.project.tracks.iter().rposition(|t| t.kind == TrackKind::Video));
        let Some(main) = main else { return };
        let name = self.project.tracks[main].name.clone();
        let (closed, kept) = self.project.close_gaps(main);
        let kept = if kept > 0 { format!(" · 다른 트랙에 클립이 걸친 빈 공간 {kept}곳은 그대로 두었습니다") } else { String::new() };
        self.status = if closed == 0 { format!("{name}에 당길 빈 공간이 없습니다{kept}") } else { format!("{name}의 빈 공간 {closed}곳을 메웠습니다 (다른 트랙도 함께 당김){kept}") };
    }

    fn split(&mut self) {
        let n = self.project.split_at(self.playhead, &self.selected);
        self.status = if n == 0 { "재생 위치에 자를 클립이 없습니다".into() } else { format!("{n}개 클립을 잘랐습니다") };
    }

    fn ask_save_window(&mut self, ctx: &egui::Context) {
        let Some(then) = self.ask_save.clone() else { return };
        use ttukttak_ui::dialog::{confirm_save, SaveChoice};
        let answer = confirm_save(ctx, &tabs::tab_name(&self.path)).map(|c| match c {
            SaveChoice::Save => 1,
            SaveChoice::Discard => 2,
            SaveChoice::Cancel => 0,
        });
        match answer {
            Some(0) => self.ask_save = None,
            Some(a) => {
                self.ask_save = None;
                if a == 1 && !self.save(false) {
                    return;
                }
                self.saved = self.project.clone();
                match then {
                    // On to the next project with changes, or out.
                    Then::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    Then::CloseTab => self.close_now(),
                }
            }
            None => {}
        }
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        match self.window.keep(storage.get_string(ttukttak_app::window::KEY), self.capture.is_some()) {
            Some(v) => storage.set_string(ttukttak_app::window::KEY, v),
            None => storage.remove_string(ttukttak_app::window::KEY),
        }
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(p) = &mut self.perf {
            p.input(raw);
        }
    }

    /// Runs whether or not the window shows (minimized, only this): so a
    /// close asked for then still asks about each project with changes.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let ask = !self.allow_close && self.capture.is_none() && self.first_dirty().is_some();
        if ttukttak_app::closing::hold(ctx, ask)
            && let Some(i) = self.first_dirty()
        {
            self.switch_to(i);
            self.ask_save = Some(Then::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.window.watch(&ctx, self.capture.is_some());
        if let Some(p) = &mut self.perf {
            p.begin();
        }
        self.frames += 1;
        // A check run pictures the project, not the wait for it.
        self.poll_open(self.capture.is_some());
        let title = self.title();
        if title != self.shown_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shown_title = title;
        }
        self.outside_events(&ctx);
        self.take_imports(&ctx);
        self.checks(&ctx);
        if self.ask_save.is_none() && self.export.is_none() {
            self.keys(&ctx);
        }
        if self.player.playing() {
            let t = self.player.clock();
            let dur = self.project.duration();
            if t >= dur {
                self.player.pause();
                self.playhead = dur;
            } else {
                self.playhead = t;
            }
        }
        self.selected.retain(|id| self.project.find(*id).is_some());

        egui::Panel::top("menu").frame(ttukttak_ui::controls::menu_bar_frame()).show(ui, |ui| self.menu_bar(ui));
        egui::Panel::top("toolbar").frame(ttukttak_ui::controls::toolbar_frame()).show(ui, |ui| self.toolbar(ui));
        egui::Panel::top("tabs").frame(ttukttak_ui::tabs::panel_frame()).show(ui, |ui| self.tab_bar(ui));
        egui::Panel::bottom("status").frame(ttukttak_ui::tabs::status_frame()).show(ui, |ui| {
            use ttukttak_ui::status;
            let busy = self.library.busy.len() + self.importer.pending;
            let clips: usize = self.project.tracks.iter().map(|t| t.clips.len()).sum();
            status::bar(
                ui,
                |ui| {
                    status::text(ui, self.status.clone());
                },
                |ui| {
                    status::version(ui, env!("CARGO_PKG_VERSION"));
                    status::dim(ui, format!("클립 {clips}개 · 트랙 {}개", self.project.tracks.len()));
                    if busy > 0 {
                        status::dim(ui, format!("파일 {busy}개 읽는 중"));
                        ui.spinner();
                    }
                },
            );
        });
        let mut tl_out = None;
        egui::Panel::bottom("timeline").resizable(true).default_size(330.0).size_range(160.0..=900.0).frame(ttukttak_ui::controls::edge_panel_frame()).show(ui, |ui| {
            ttukttak_ui::controls::strip_frame().fill(egui::Color32::TRANSPARENT).show(ui, |ui| self.timeline_bar(ui));
            let playing = self.player.playing();
            tl_out = Some(self.timeline.show(ui, &mut self.project, &mut self.playhead, &mut self.selected, &self.strips, &self.library, playing));
        });
        let mut lib_act = None;
        egui::Panel::left("library").resizable(true).default_size(290.0).size_range(200.0..=520.0).frame(ttukttak_ui::controls::side_panel_frame()).show(ui, |ui| {
            lib_act = library::show(ui, &mut self.tab, &self.project, &self.strips, &self.library.busy, !self.selected.is_empty());
        });
        let insp = self.settings(ui);
        let mut v_out = None;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            let bar_h = 40.0;
            let view_rect = egui::Rect::from_min_max(full.min, egui::pos2(full.right(), full.bottom() - bar_h));
            let bar_rect = egui::Rect::from_min_max(egui::pos2(full.left(), full.bottom() - bar_h), full.max);
            let mut vui = ui.new_child(egui::UiBuilder::new().max_rect(view_rect));
            v_out = Some(self.viewer.show(&mut vui, &mut self.project, self.playhead, &self.selected, self.quality, &self.grid));
            let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(bar_rect.shrink2(egui::vec2(10.0, 4.0))));
            self.transport(&mut bui);
        });

        if let Some(a) = lib_act {
            self.library_action(a);
        }
        for (id, o) in insp {
            if let Some(t) = o.seek {
                self.seek(t);
            }
            match o.making {
                Some(true) => {
                    // The stretch is dragged on that clip, so it is the one chosen.
                    self.selected = vec![id];
                    self.timeline.making = Some(id);
                }
                Some(false) => self.timeline.making = None,
                None => {}
            }
        }
        // Waiting for a stretch only while that clip is the one chosen.
        if self.timeline.making.is_some() && self.selected.as_slice() != [self.timeline.making.unwrap()] {
            self.timeline.making = None;
        }
        self.busy = false;
        if let Some(o) = tl_out {
            if o.seeked {
                self.seek(self.playhead);
            }
            if let Some((id, t, track)) = o.drop_media
                && let Some(c) = self.project.place_media(id, t, track)
            {
                self.selected = vec![c];
            }
            if let Some(s) = o.status {
                self.status = s;
            }
            if let Some((id, a, b)) = o.new_move
                && let Some(c) = self.project.clip_mut(id)
            {
                match c.add_move(a, b) {
                    Ok(m) => {
                        let start = c.start;
                        self.status = "움직임을 만들었습니다. 오른쪽에서 시작과 끝 모습을 정하세요".into();
                        self.seek(start + m.start);
                    }
                    Err(e) => self.status = format!("움직임을 만들지 못했습니다: {e}"),
                }
            }
            self.busy |= o.busy;
        }
        if let Some(pick) = v_out.as_ref().and_then(|v| v.pick) {
            match pick {
                Some(id) if ctx.input(|i| i.modifiers.command || i.modifiers.shift) => {
                    if let Some(k) = self.selected.iter().position(|s| *s == id) {
                        self.selected.remove(k);
                    } else {
                        self.selected.push(id);
                    }
                }
                Some(id) => self.selected = vec![id],
                None => self.selected.clear(),
            }
        }
        let want = v_out.as_ref().map(|v| v.want).unwrap_or((640, 360));
        self.busy |= v_out.is_some_and(|v| v.busy);

        if let Some(d) = &mut self.export
            && !d.show(&ctx, &self.project, &self.library.audio.read().unwrap())
        {
            self.export = None;
        }
        self.ask_save_window(&ctx);
        self.opener.show(&ctx);

        // Undo steps once an edit is finished.
        if !self.busy && !ctx.input(|i| i.pointer.any_down()) && !ctx.egui_wants_keyboard_input() {
            self.history.commit(&self.project);
        }
        // The picture for the preview.
        self.sync_shared();
        let t = if self.player.playing() { self.player.clock() } else { self.playhead };
        self.player.request(&self.shared, t, want.0, want.1);
        if let Some(r) = self.player.latest.lock().unwrap().take() {
            self.viewer.set_picture(&ctx, Picture { w: r.w, h: r.h, rgba: &r.rgba });
        }
        if self.player.playing() || !self.library.busy.is_empty() || self.importer.pending > 0 {
            ctx.request_repaint();
        }
        if let Some(p) = &mut self.perf {
            p.end(&ctx);
        }
    }
}
