//! Checking runs (`--capture`, `--type`): what to type, which window or
//! menu to show (TTDOC_SHOW=…), set up on fixed frames before the screenshot.

use super::*;

impl App {
    pub(super) fn checks(&mut self, ctx: &egui::Context) {
        if self.frames == 3 && (self.capture.is_some() || self.perf.is_some()) {
            // Screenshots and speed checks are not about recovery copies.
            self.recovery.leftovers.clear();
        }
        // A speed check closes itself without asking about what it typed.
        if self.perf.is_some() {
            self.allow_close = true;
        }
        // TTDOC_SHOW opens that window at start, in a screenshot run or a
        // normal one (to look at it by hand).
        if self.frames == 3 && (self.capture.is_some() || std::env::var("TTDOC_SHOW").is_ok()) {
            self.show_at_start(ctx);
        }
        // TTDOC_UI_ZOOM: the whole window smaller (or bigger), to see a long toolbar at once.
        if self.frames == 2
            && let Some(z) = std::env::var("TTDOC_UI_ZOOM").ok().and_then(|z| z.parse::<f32>().ok())
        {
            ctx.set_zoom_factor(z);
        }
        if self.frames == 3 {
            self.type_script(ctx);
        }
        if self.capture.is_some() {
            self.later_steps(ctx);
        }
    }

    /// TTDOC_SHOW: the window or menu to have open (some with made-up content).
    fn show_at_start(&mut self, ctx: &egui::Context) {
        match std::env::var("TTDOC_SHOW").as_deref() {
            Ok("fontwin") => self.picker.open_window(),
            Ok("fontmenu") => egui::Popup::open_id(ctx, egui::Id::unique("font-menu")),
            Ok("confirm") => {
                self.ed.insert("고친 내용");
                self.pending = Some(Pending::Close);
                self.confirm_close = true;
            }
            Ok("savekind") => {
                self.ed.insert("고친 내용");
                self.choose_format = true;
            }
            Ok("colors") => egui::Popup::open_id(ctx, egui::Id::unique("ink-text").with("pop")),
            Ok("mycolors") => {
                self.pens.mine = parse_colors("C00000,2F5597,548235,BF9000,7030A0");
                egui::Popup::open_id(ctx, egui::Id::unique("ink-text").with("pop"));
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("ink-text").with("more"), true));
            }
            Ok("picture") => {
                // TTDOC_PIC=<png>: put that picture in, as the 그림 button would.
                if let Ok(f) = std::env::var("TTDOC_PIC")
                    && let Ok(b) = std::fs::read(f)
                {
                    self.ed.insert("그림 앞 ");
                    self.ed.insert_picture(b, "png", 200.0, 120.0);
                    self.ed.insert(" 그림 뒤");
                }
            }
            Ok("table") => egui::Popup::open_id(ctx, egui::Id::unique("table-menu")),
            // 글 배치: a table on the right, three lines and a long paragraph beside it.
            Ok("wrap") => {
                self.ed.insert("표 위의 글은 표 위에 그대로 있습니다.");
                self.ed.insert_table(4, 2);
                for k in 0..8 {
                    self.ed.insert(&format!("칸 {}", k + 1));
                    if k < 7 {
                        self.ed.next_cell(false);
                    }
                }
                self.ed.wrap_table(Some(crate::entities::document::model::Align::Right));
                // To the paragraph after the table.
                let p = self.ed.caret.path.0.clone();
                self.ed.set_caret(Pos { path: crate::entities::document::model::ParaPath(vec![p[0], p[1] + 1]), off: 0 }, false);
                self.ed.insert("첫째 줄: 표 옆에 쓰는 글");
                self.ed.newline();
                self.ed.insert("둘째 줄");
                self.ed.newline();
                self.ed.insert("셋째 줄");
                self.ed.newline();
                self.ed.insert(&"긴 문단은 표 옆에서 시작해 표 아래로 내려가면 다시 쪽 너비 전체를 씁니다. ".repeat(4));
            }
            // The opened file's first table with a column added right of its
            // second cell and a row under it (to see they match the rest).
            Ok("addcol") => {
                use crate::entities::document::model::{Block, ParaPath};
                if let Some(b) = self.ed.doc.sections[0].blocks.iter().position(|b| matches!(b, Block::Table(_))) {
                    self.ed.set_caret(Pos { path: ParaPath(vec![0, b, 2, 0]), off: 0 }, false);
                    self.ed.add_col(true);
                    self.ed.add_row(true);
                }
            }
            // A table with a block of cells picked, filled and lined.
            Ok("cells") => {
                self.ed.insert("표 위의 글");
                self.ed.insert_table(4, 4);
                for r in 0..4 {
                    for c in 0..4 {
                        self.ed.insert(&format!("{}{}", ["가", "나", "다", "라"][r], c + 1));
                        if (r, c) != (3, 3) {
                            self.ed.next_cell(false);
                        }
                    }
                }
                self.ed.pick_cells(vec![0, 1], 5, 10);
                self.ed.fill_cells(Some(crate::entities::document::model::Color(255, 242, 204)));
                self.ed.line_cells(crate::entities::editor::Lines::Outer, crate::entities::document::model::Border::solid(1.2));
                self.ed.restyle(&|s| s.bold = true);
            }
            // TTDOC_SAVE=<file>: save the open document there, as the save
            // button would (with the notice about fonts the reader lacks).
            Ok("fontnotice") => {
                if let Ok(p) = std::env::var("TTDOC_SAVE") {
                    self.write_to(PathBuf::from(p));
                }
            }
            Ok("page") => self.open_page_setup(),
            Ok("pageapply") => {
                self.ed.insert("가로 용지에 좁은 여백으로 바꾼 쪽입니다. ".repeat(12).as_str());
                let mut d = PageDlg::from_page(&self.ed.doc.sections[0].page);
                std::mem::swap(&mut d.w, &mut d.h);
                [d.top, d.bottom, d.left, d.right] = MARGIN_PRESETS[2].1;
                self.ed.set_page(d.to_page(), true);
            }
            Ok("symbols") => egui::Popup::open_id(ctx, egui::Id::unique("symbols")),
            Ok("dates") => egui::Popup::open_id(ctx, egui::Id::unique("dates")),
            Ok("colormore") => {
                egui::Popup::open_id(ctx, egui::Id::unique("ink-text").with("pop"));
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("ink-text").with("more"), true));
            }
            Ok("markers") => egui::Popup::open_id(ctx, egui::Id::unique("ink-marker").with("pop")),
            Ok("tabs") => {
                for p in std::env::var("TTDOC_OPEN2").unwrap_or_default().split(';').filter(|p| !p.is_empty()) {
                    self.open(PathBuf::from(p));
                }
                self.new_doc();
                self.ed.insert("새 탭");
                self.switch_to(1);
            }
            _ => {}
        }
    }

    /// `--type`: the words to type, lines split at "\\n".
    fn type_script(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.script.take() {
            for line in t.split("\\n") {
                if !self.ed.doc.para(&self.ed.caret.path).is_some_and(|p| p.is_empty()) {
                    self.ed.newline();
                }
                self.ed.insert(line);
            }
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique("document")));
        }
    }

    /// Steps on later frames: windows that need the document laid out first,
    /// 쪽 추가, a made-up key for the translation window.
    fn later_steps(&mut self, ctx: &egui::Context) {
        if self.frames == 5 && std::env::var("TTDOC_SHOW").as_deref() == Ok("header") {
            let (header, footer, num) = self.ed.header_footer();
            self.hf_dlg = Some(crate::features::header_footer::ui::Dialog { header, footer, num });
        }
        if self.frames == 5 && std::env::var("TTDOC_SHOW").as_deref() == Ok("find") {
            self.open_find();
        }
        // 쪽 추가 checked: two pages, then a new one put after the first.
        if std::env::var("TTDOC_SHOW").as_deref() == Ok("addpage") {
            if self.frames == 8 {
                self.ed.set_caret(Pos { path: crate::entities::document::model::ParaPath(vec![0, 1]), off: 0 }, false);
                self.page_break();
            }
            if self.frames == 10 {
                self.zoom = 0.35;
            }
            if self.frames == 12 {
                self.ed.set_caret(Pos { path: crate::entities::document::model::ParaPath(vec![0, 0]), off: 0 }, false);
                self.add_page();
            }
        }
        // 문서 합치기: TTDOC_MERGE=a;b;c, the window with those files
        // (TTDOC_SHOW=merge), or joined into a new tab (TTDOC_SHOW=merged).
        if self.frames == 5
            && let Ok(files) = std::env::var("TTDOC_MERGE")
        {
            let files: Vec<std::path::PathBuf> = files.split(';').map(Into::into).collect();
            match std::env::var("TTDOC_SHOW").as_deref() {
                Ok("merge") => {
                    self.open_merge();
                    if let Some(d) = &mut self.merge_dlg {
                        d.add(files);
                    }
                }
                Ok("merged") => {
                    self.merging = Some(crate::features::merge::model::Job::start(ctx, files, crate::features::merge::model::Dest::NewDoc));
                }
                _ => {}
            }
        }
        if self.frames == 5 && std::env::var("TTDOC_SHOW").as_deref() == Ok("hanja") {
            self.open_hanja();
        }
        // Checking runs get a made-up key in memory only (never on the
        // clipboard, where a real window could pick it up), and never save it.
        if self.frames == 4
            && let Ok(k) = std::env::var("TTDOC_FAKE_KEY")
        {
            self.translate.setup().key = k;
        }
        if self.frames == 5 && std::env::var("TTDOC_SHOW").as_deref() == Ok("translate") {
            self.translate.open(&mut self.ed);
        }
        if self.frames == 20 && std::env::var("TTDOC_SHOW").as_deref() == Ok("translate") && std::env::var("TTDOC_SETTINGS").is_ok()
            && let Some(t) = &mut self.translate.win
        {
            t.settings = true;
            t.editing_key = std::env::var("TTDOC_SETTINGS").as_deref() == Ok("key");
        }
    }
}
