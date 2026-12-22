//! The toolbar: its groups and what their buttons do.

use super::*;
use ttukttak_ui::widgets::{Combo, choice};

/// Where a style keeps an on/off look (진하게, 기울임, …).
type Flag = fn(&mut CharStyle) -> &mut bool;

impl App {
    pub(super) fn step_size(&mut self, up: bool, by_point: bool) {
        let cur = self.ed.doc.char_styles[self.ed.style_shown()].size;
        let v = crate::features::font_size::model::step(cur, up, by_point);
        self.ed.restyle(&|s| s.size = v);
    }

    /// One row that scrolls sideways when the window is narrow, like the
    /// other programs' toolbars.
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        ttukttak_ui::controls::toolbar_row(ui, |ui| self.toolbar_groups(ui));
    }

    pub(super) fn toolbar_groups(&mut self, ui: &mut egui::Ui) {
        {
            {
                group(ui, "파일", |ui| {
                    if tool_button(ui, Icon::New, "새 문서", "새 문서 (Ctrl+N)").clicked() {
                        self.new_doc();
                    }
                    if tool_button(ui, Icon::Open, "열기", "열기 (Ctrl+O)\nhwp · hwpx · docx · xlsx · csv (엑셀·csv는 표로)").clicked() {
                        self.open_dialog();
                    }
                    if tool_button(ui, Icon::Merge, "합치기", "문서 합치기: 여러 파일을 고른 차례대로 이어 붙여 새 문서로\n파일마다 새 쪽에서 시작합니다 (hwp · hwpx · docx · xlsx · csv)").clicked() {
                        self.open_merge();
                    }
                    let resp = tool_button(ui, Icon::Recent, "최근", "최근에 연 문서");
                    ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("recent-files")).show(|ui| {
                        ui.set_min_width(320.0);
                        if let Some(p) = crate::features::recent_files::ui::list(ui, &self.recent) {
                            self.open(p);
                            ui.close();
                        }
                    });
                    if tool_button(ui, Icon::Save, "저장", "저장 (Ctrl+S)").clicked() {
                        self.save(false);
                    }
                    if tool_button(ui, Icon::SaveAs, "다른 이름", "다른 이름으로 저장 (Ctrl+Shift+S)\nhwpx · docx").clicked() {
                        self.save(true);
                    }
                    if tool_button(ui, Icon::Pdf, "PDF", "PDF로 저장 (보내기용)").clicked() {
                        self.export_pdf(false);
                    }
                    if tool_button(ui, Icon::Print, "인쇄", "인쇄 (Ctrl+P)\nPDF로 만들어 열어 줍니다. 열린 창에서 인쇄하세요").clicked() {
                        self.export_pdf(true);
                    }
                });
                group(ui, "편집", |ui| {
                    if tool_button(ui, Icon::Undo, "되돌리기", "되돌리기 (Ctrl+Z)").clicked() && self.ed.undo() {
                        self.after_edit();
                    }
                    if tool_button(ui, Icon::Redo, "다시", "다시 하기 (Ctrl+Y)").clicked() && self.ed.redo() {
                        self.after_edit();
                    }
                    if tool_button(ui, Icon::Find, "찾기", "찾기·바꾸기 (Ctrl+F)").clicked() {
                        self.open_find();
                    }
                    let on = self.painter.is_on();
                    let r = tool_button(ui, Icon::Painter, "모양 복사", "모양 복사: 지금 글자의 모양을 집어서, 다음에 끌어서 고른 글자에 입힙니다 (Esc: 그만두기)");
                    if on {
                        ui.painter().rect_stroke(r.rect, 4.0, Stroke::new(1.5, theme::ACCENT), egui::StrokeKind::Inside);
                    }
                    if r.clicked() {
                        self.painter.toggle(&self.ed);
                        self.status = if on { String::new() } else { "모양 복사: 모양을 입힐 글자를 끌어서 고르세요 (Esc: 그만두기)".into() };
                    }
                    if tool_button(ui, Icon::ClearFormat, "서식 지우기", "서식 지우기 (Ctrl+Space): 고른 글자를 기본 모양으로 (글꼴은 그대로)").clicked() {
                        self.ed.clear_format();
                    }
                });
                group(ui, "글자", |ui| self.char_group(ui));
                group(ui, "문단", |ui| self.para_group(ui));
                group(ui, "번역", |ui| {
                    if tool_button(ui, Icon::Translate, "번역", "번역 (Ctrl+Shift+T)\n고른 부분이나 문서 전체를 다른 언어로. 문서 전체의 맥락을 읽고 번역합니다\n(Gemini · DeepL · Claude · ChatGPT · 직접 지정 중에서 고름)").clicked() {
                        self.translate.open(&mut self.ed);
                    }
                    if tool_button(ui, Icon::Hanja, "한자", "한자로 바꾸기 (한자 키, F9)\n커서 앞 낱말·글자(또는 고른 글자)를 한자로, 한자는 한글로.\n영어 낱말은 한국어 낱말로 바꾼 뒤 한자로.").clicked() {
                        self.open_hanja();
                    }
                    if tool_button(ui, Icon::HanEng, "한/영", "한/영 고침 (F8): 한/영을 잘못 놓고 친 글자를 고칩니다\neogkr → 대학, ㅗ디ㅣㅐ → hello").clicked() {
                        self.fix_input_mode();
                    }
                });
                group(ui, "넣기", |ui| self.insert_group(ui));
                // Always there, so it can be found and nothing after it moves;
                // greyed out until the caret is in a table.
                let in_table = self.ed.in_table();
                group(ui, "표", |ui| {
                    let r = ui.add_enabled_ui(in_table, |ui| self.table_group(ui)).response;
                    if !in_table {
                        r.on_disabled_hover_text("표 안을 누르면 쓸 수 있습니다").on_hover_text("표 안을 누르면 쓸 수 있습니다");
                    }
                });
                group(ui, "쪽", |ui| {
                    if tool_button(ui, Icon::PageSetup, "쪽 설정", "쪽 설정: 용지 크기, 방향, 여백 (F7)").clicked() {
                        self.open_page_setup();
                    }
                    if tool_button(ui, Icon::HeaderFooter, "머리말", "머리말·꼬리말·쪽 번호").clicked() {
                        let (header, footer, num) = self.ed.header_footer();
                        self.hf_dlg = Some(crate::features::header_footer::ui::Dialog { header, footer, num });
                    }
                });
            }
        }
    }

    pub(super) fn doc_fonts(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for c in &self.ed.doc.char_styles {
            if v.len() < 12 && !c.font.is_empty() && !v.iter().any(|f| f.eq_ignore_ascii_case(&c.font)) {
                v.push(c.font.clone());
            }
        }
        v
    }

    pub(super) fn set_font(&mut self, font: String) {
        self.ed.restyle(&|s| {
            s.font = font.clone();
            s.latin = font.clone();
        });
        self.scroll_to_caret = false;
    }

    pub(super) fn char_group(&mut self, ui: &mut egui::Ui) {
        let cs = self.ed.doc.char_styles[self.ed.style_shown()].clone();
        // Both rows are laid out on one grid so they start and end together:
        // row 2 = B I U S | x² x₂ | 글자 색 형광펜, row 1 = 글꼴, 크기, 가+ 가-.
        const SP: f32 = 2.0;
        const GAP: f32 = 8.0;
        let row2 = 6.0 * BTN.x + 3.0 * SP + GAP + SP + GAP + 2.0 * COLOR_W + SP;
        let size_w = 54.0;
        let font_w = row2 - size_w - 2.0 * BTN.x - 3.0 * SP;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SP;
                let in_doc = self.doc_fonts();
                if let Some(font) = self.picker.combo(ui, &mut self.fonts, &cs.font, &in_doc, egui::vec2(font_w, BTN.y)) {
                    self.set_font(font);
                }
                use crate::features::font_size::model::{SIZES, step};
                let mut pick = self.size_box.show(ui, cs.size, &SIZES, size_w);
                if size_step_button(ui, true, "글자 크게").clicked() {
                    pick = Some(step(cs.size, true, false));
                }
                if size_step_button(ui, false, "글자 작게").clicked() {
                    pick = Some(step(cs.size, false, false));
                }
                if let Some(v) = pick {
                    self.ed.restyle(&|s| s.size = v);
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SP;
                let toggles: [(Deco, &str, Flag); 4] = [
                    (Deco::Bold, "진하게 (Ctrl+B)", |s| &mut s.bold),
                    (Deco::Italic, "기울임 (Ctrl+I)", |s| &mut s.italic),
                    (Deco::Underline, "밑줄 (Ctrl+U)", |s| &mut s.underline),
                    (Deco::Strike, "취소선", |s| &mut s.strike),
                ];
                for (deco, tip, get) in toggles {
                    let on = *get(&mut cs.clone());
                    if deco_button(ui, deco, on, tip).clicked() {
                        self.toggle(get);
                    }
                }
                ui.add_space(GAP);
                let sup = cs.vert > 0;
                let sub = cs.vert < 0;
                if deco_button(ui, Deco::Sup, sup, "위 첨자").clicked() {
                    self.ed.restyle(&|s| s.vert = if sup { 0 } else { 1 });
                }
                if deco_button(ui, Deco::Sub, sub, "아래 첨자").clicked() {
                    self.ed.restyle(&|s| s.vert = if sub { 0 } else { -1 });
                }
                ui.add_space(GAP);
                if let Some(col) = self.pens.button(ui, Ink::Text, Some(cs.color), "글자 색") {
                    let col = col.unwrap_or(Color(0, 0, 0));
                    self.ed.restyle(&|s| s.color = col);
                }
                if let Some(col) = self.pens.button(ui, Ink::Marker, cs.highlight, "형광펜") {
                    self.ed.restyle(&|s| s.highlight = col);
                }
            });
        });
    }

    pub(super) fn para_group(&mut self, ui: &mut egui::Ui) {
        let ps = self.ed.doc.para_styles.get(self.ed.para_style_here()).cloned().unwrap_or_default();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (a, icon, tip) in [(Align::Left, Icon::AlignLeft, "왼쪽 정렬 (Ctrl+L, Ctrl+Shift+L)"), (Align::Center, Icon::AlignCenter, "가운데 정렬 (Ctrl+E, Ctrl+Shift+C)"), (Align::Right, Icon::AlignRight, "오른쪽 정렬 (Ctrl+R, Ctrl+Shift+R)"), (Align::Justify, Icon::AlignJustify, "양쪽 정렬 (Ctrl+J, Ctrl+Shift+M)")] {
                    if small_icon(ui, icon, ps.align == a, tip).clicked() {
                        self.ed.restyle_paras(&|p| p.align = a);
                    }
                }
                let mark = self.ed.doc.para(&self.ed.caret.path).and_then(|p| crate::entities::editor::list_mark(&p.plain_text())).map(|m| m.0);
                if small_icon(ui, Icon::Bullets, mark == Some(ListKind::Bullet), "글머리표 (•)").clicked() {
                    self.ed.toggle_list(ListKind::Bullet);
                    self.after_edit();
                }
                if small_icon(ui, Icon::Numbering, mark == Some(ListKind::Number), "문단 번호 (1. 2. 3.)").clicked() {
                    self.ed.toggle_list(ListKind::Number);
                    self.after_edit();
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let cur = match ps.line {
                    LineSpacing::Percent(p) => format!("{}%", trim_num(p)),
                    LineSpacing::Multiple(m) => format!("{}배", trim_num(m)),
                    LineSpacing::Exactly(v) => format!("고정 {}pt", trim_num(v)),
                    LineSpacing::AtLeast(v) => format!("최소 {}pt", trim_num(v)),
                };
                let mut pick = None;
                Combo::from_id_salt("linesp").width(84.0).selected_text(format!("줄 {cur}")).show_ui(ui, |ui| {
                    for p in [100.0, 130.0, 160.0, 180.0, 200.0, 250.0, 300.0] {
                        if choice(ui, matches!(ps.line, LineSpacing::Percent(x) if (x - p).abs() < 0.5), format!("{p}%")).clicked() {
                            pick = Some(p);
                        }
                    }
                })
                .response
                .on_hover_text("줄 간격");
                if let Some(p) = pick {
                    self.ed.restyle_paras(&|s| s.line = LineSpacing::Percent(p));
                }
                let kind = self.ed.para_kind_here();
                let mut pick_kind = None;
                Combo::from_id_salt("parakind").width(64.0).selected_text(kind.map(|k| crate::entities::editor::PARA_KINDS[k].0).unwrap_or("모양")).show_ui(ui, |ui| {
                    for (i, k) in crate::entities::editor::PARA_KINDS.iter().enumerate() {
                        if choice(ui, kind == Some(i), egui::RichText::new(k.0).size(11.0 + k.1 * 0.25).strong()).clicked() {
                            pick_kind = Some(i);
                        }
                    }
                })
                .response
                .on_hover_text("문단 모양: 본문, 제목 1·2·3");
                if let Some(k) = pick_kind {
                    self.ed.set_para_kind(k);
                }
                if small_icon(ui, Icon::IndentLess, false, "들여쓰기 줄이기 (왼쪽 여백 10pt 줄임)").clicked() {
                    self.ed.restyle_paras(&|s| s.left = (s.left - 10.0).max(0.0));
                }
                if small_icon(ui, Icon::IndentMore, false, "들여쓰기 늘리기 (왼쪽 여백 10pt 늘림)").clicked() {
                    self.ed.restyle_paras(&|s| s.left += 10.0);
                }
            });
        });
    }

    pub(super) fn insert_group(&mut self, ui: &mut egui::Ui) {
        let resp = tool_button(ui, Icon::Table, "표", "표 만들기와 고치기");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("table-menu")).show(|ui| {
            if self.table.menu(ui, &mut self.ed) {
                self.after_edit();
            }
        });
        if tool_button(ui, Icon::Picture, "그림", "그림 넣기 (png, jpg, bmp, gif)").clicked() {
            self.insert_picture();
        }
        if tool_button(ui, Icon::InsertFile, "파일", "파일 끼워 넣기: 다른 문서(hwp · hwpx · docx · xlsx · csv)의 내용을 커서 자리에 넣습니다").clicked() {
            self.insert_file(&ui.ctx().clone());
        }
        if tool_button(ui, Icon::AddPage, "쪽 추가", "쪽 추가: 지금 쪽 바로 뒤에 빈 쪽을 넣고 그리로 갑니다\n(지금 쪽의 글은 그대로)").clicked() {
            self.add_page();
        }
        if tool_button(ui, Icon::PageBreak, "쪽 나눔", "쪽 나누기: 여기서 다음 쪽으로 넘기기 (Ctrl+Enter)").clicked() {
            self.page_break();
        }
        let resp = tool_button(ui, Icon::Symbol, "기호", "특수 문자: 기호, 원 숫자, 단위 넣기");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("symbols")).show(|ui| {
            if let Some(t) = self.symbols.panel(ui) {
                self.ed.insert(&t);
                self.after_edit();
                self.doc_focus = true;
            }
        });
        let resp = tool_button(ui, Icon::Date, "날짜", "오늘 날짜·지금 시각 넣기");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("dates")).show(|ui| {
            if let Some(t) = date_panel(ui) {
                self.ed.insert(&t);
                self.after_edit();
                self.doc_focus = true;
                ui.close();
            }
        });
    }

    /// The 표 group: rows and columns, merging, fill, lines, alignment,
    /// picking the whole table. On the picked cells, or the caret's cell.
    pub(super) fn table_group(&mut self, ui: &mut egui::Ui) {
        use crate::entities::document::model::{Border, VAlign};
        use crate::entities::editor::Lines;
        use ttukttak_ui::controls::menu_entry;
        let mut changed = false;
        let resp = tool_button(ui, Icon::CellsAdd, "줄/칸 넣기", "줄이나 칸 넣기 (표의 마지막 칸에서 Tab: 아래에 줄)");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("cells-add")).show(|ui| {
            ui.set_min_width(150.0);
            for (label, f) in [
                ("위에 줄 넣기", (|e| e.add_row(false)) as fn(&mut Editor)),
                ("아래에 줄 넣기", |e| e.add_row(true)),
                ("왼쪽에 칸 넣기", |e| e.add_col(false)),
                ("오른쪽에 칸 넣기", |e| e.add_col(true)),
            ] {
                if menu_entry(ui, true, label, "").clicked() {
                    f(&mut self.ed);
                    changed = true;
                    ui.close();
                }
            }
        });
        let resp = tool_button(ui, Icon::CellsDelete, "지우기", "줄·칸·표 지우기 (고른 칸들의 줄이나 칸을 한꺼번에)");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("cells-delete")).show(|ui| {
            ui.set_min_width(150.0);
            for (label, f) in [("줄 지우기", (|e| e.delete_row()) as fn(&mut Editor)), ("칸 지우기", |e| e.delete_col()), ("표 지우기", |e| e.delete_table())] {
                if menu_entry(ui, true, label, "").clicked() {
                    f(&mut self.ed);
                    changed = true;
                    ui.close();
                }
            }
        });
        if tool_button(ui, Icon::CellsMerge, "합치기", "칸 합치기: 고른 칸들을 한 칸으로\n(칸에서 칸으로 끌어서 고른 뒤)").clicked() {
            if self.ed.merge_cells() {
                changed = true;
            } else {
                self.status = "합칠 칸들을 먼저 고르세요: 한 칸에서 다른 칸으로 끌기, 또는 Shift+클릭".into();
            }
        }
        if tool_button(ui, Icon::CellsSplit, "나누기", "칸 나누기: 합친 칸을 원래 칸들로").clicked() {
            if self.ed.split_cell() {
                changed = true;
            } else {
                self.status = "합쳐진 칸 안에서 누르세요".into();
            }
        }
        // 배경색: the colour button, its name under it as the big buttons have.
        let fill = ui
            .allocate_ui_with_layout(egui::vec2(52.0, 56.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                let got = self.pens.button(ui, Ink::Fill, None, "칸 배경색");
                let r = ui.max_rect();
                ui.painter().text(egui::pos2(r.center().x, r.top() + 46.0), egui::Align2::CENTER_CENTER, "배경색", egui::FontId::proportional(11.5), theme::TEXT_DIM);
                got
            })
            .inner;
        if let Some(col) = fill {
            self.ed.fill_cells(col);
            changed = true;
        }
        let resp = tool_button(ui, Icon::CellLines, "테두리", "고른 칸들의 테두리 선");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("cell-lines")).show(|ui| {
            ui.set_min_width(150.0);
            let thin = Border::solid(0.4);
            for (label, which, line) in [
                ("모든 선", Lines::All, thin),
                ("바깥 선", Lines::Outer, thin),
                ("바깥 굵은 선", Lines::Outer, Border::solid(1.2)),
                ("안쪽 선", Lines::Inner, thin),
                ("선 없음", Lines::None, Border::default()),
            ] {
                if menu_entry(ui, true, label, "").clicked() {
                    self.ed.line_cells(which, line);
                    changed = true;
                    ui.close();
                }
            }
        });
        let resp = tool_button(ui, Icon::CellVAlign, "세로 정렬", "칸 안에서 글을 위·가운데·아래로");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("cell-valign")).show(|ui| {
            ui.set_min_width(120.0);
            let now = self.ed.valign_here();
            for (label, v) in [("위", VAlign::Top), ("가운데", VAlign::Center), ("아래", VAlign::Bottom)] {
                if choice(ui, now == Some(v), label).clicked() {
                    self.ed.valign_cells(v);
                    changed = true;
                    ui.close();
                }
            }
        });
        let resp = tool_button(ui, Icon::TableWrap, "글 배치", "표 옆에 글 쓰기 (한글의 어울림)\n표를 왼쪽이나 오른쪽에 두고, 표 뒤의 글이 그 옆으로 흐릅니다");
        ttukttak_ui::widgets::drop_down(&resp).id(egui::Id::unique("table-wrap")).show(|ui| {
            use crate::entities::document::model::Align;
            ui.set_min_width(190.0);
            let now = self.ed.table_wrap_here();
            for (label, side) in [("표만 한 줄에 (글은 위아래)", None), ("표 왼쪽, 글은 오른쪽", Some(Align::Left)), ("표 오른쪽, 글은 왼쪽", Some(Align::Right))] {
                if choice(ui, now == Some(side), label).clicked() {
                    self.ed.wrap_table(side);
                    changed = true;
                    ui.close();
                }
            }
        });
        if tool_button(ui, Icon::TablePick, "표 전체", "표 전체 고르기 (Esc: 그만두기)\n그 뒤 글자 모양·정렬·배경색·테두리가 표 전체에 들어갑니다").clicked() {
            self.ed.pick_table();
        }
        if changed {
            self.after_edit();
        }
        self.doc_focus = true;
    }

    pub(super) fn insert_picture(&mut self) {
        use crate::features::insert_picture::{model, ui};
        let Some(path) = ui::pick_file() else { return };
        let pic = match model::read(&path) {
            Ok(p) => p,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let page = &self.ed.doc.sections[self.ed.caret.path.0[0]].page;
        let (w, h) = model::fit(pic.size, self.ed.room_here(), page);
        let i = self.ed.insert_picture(pic.bytes, pic.ext, w, h);
        // An undo may have dropped a picture that had this number.
        self.renderer.forget_image(i);
        self.after_edit();
        self.want_focus = true;
    }

    /// 쪽 추가: an empty page right after the caret's page.
    pub(super) fn add_page(&mut self) {
        let here = self.layout.caret(&self.ed.caret.path, self.ed.caret.off).map(|c| c.0).unwrap_or(0);
        // Where the next page's body text begins, if there is a next page.
        let next = self.layout.lines.iter().find(|l| l.page == here + 1 && l.path.0.get(1).is_some_and(|&b| b < usize::MAX - 2)).map(|l| Pos { path: l.path.clone(), off: l.start });
        self.ed.add_page(next);
        self.after_edit();
        self.status = format!("{}쪽 뒤에 빈 쪽을 넣었습니다", here + 1);
        self.doc_focus = true;
    }

    pub(super) fn page_break(&mut self) {
        if self.ed.page_break() {
            self.after_edit();
        } else {
            self.status = "표 안에서는 쪽을 나눌 수 없습니다".into();
        }
        self.doc_focus = true;
    }
}
