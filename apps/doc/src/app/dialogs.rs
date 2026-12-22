//! Feature windows on top of the document, and what follows their answers.

use super::*;

impl App {
    pub(super) fn find_bar(&mut self, ui: &mut egui::Ui) {
        let esc_ok = !self.picker.is_open() && !self.confirm_close;
        let Some(bar) = &mut self.find else { return };
        let done = bar.show(ui, &mut self.ed, esc_ok);
        if let Some(st) = done.status {
            self.status = st;
        }
        if done.scroll {
            self.scroll_to_caret = true;
        }
        if done.closed {
            self.find = None;
            ui.memory_mut(|m| m.request_focus(egui::Id::unique("document")));
        }
    }

    pub(super) fn open_find(&mut self) {
        if self.find.is_none() {
            let sel = self.ed.selected_text();
            self.find = Some(crate::features::find_replace::ui::FindBar { query: if sel.contains('\n') { String::new() } else { sel }, ..Default::default() });
        }
        if let Some(f) = &mut self.find {
            f.focus = true;
        }
    }

    pub(super) fn open_hanja(&mut self) {
        if self.hanja.open(&mut self.ed) {
            self.status.clear();
        } else {
            self.status = "한자로 바꿀 글자를 고르거나 그 뒤에 커서를 두고 한자 키나 F9를 누르세요".into();
        }
    }

    pub(super) fn hanja_window(&mut self, ctx: &egui::Context) {
        let caret = self.caret_screen();
        let done = self.hanja.show(ctx, &mut self.ed, caret);
        if done.edited {
            self.after_edit();
        }
        if done.closed {
            self.want_focus = true;
        }
    }

    /// The 머리말·꼬리말 window.
    pub(super) fn header_window(&mut self, ctx: &egui::Context) {
        let Some(dlg) = &mut self.hf_dlg else { return };
        match crate::features::header_footer::ui::show(ctx, dlg, self.ed.doc.sections.len() > 1) {
            Some(true) => {
                let d = self.hf_dlg.take().unwrap();
                self.ed.set_header_footer(&d.header, &d.footer, d.num);
                self.want_focus = true;
            }
            Some(false) => {
                self.hf_dlg = None;
                self.want_focus = true;
            }
            None => {}
        }
    }

    pub(super) fn fix_input_mode(&mut self) {
        if crate::features::han_eng_fix::model::fix_input_mode(&mut self.ed) {
            self.after_edit();
            self.status.clear();
        } else {
            self.status = "한/영 고침: 고칠 글자를 고르거나 그 뒤에 커서를 두고 F8을 누르세요".into();
        }
    }

    pub(super) fn open_page_setup(&mut self) {
        let page = self.ed.doc.sections[self.ed.caret.path.0[0]].page.clone();
        self.page_dlg = Some(PageDlg::from_page(&page));
    }

    /// The 쪽 설정 window: paper, direction, margins, with a preview.
    pub(super) fn page_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.page_dlg.take() else { return };
        let several = self.ed.doc.sections.len() > 1;
        let done = crate::features::page_setup::ui::show(ctx, &mut d, several);
        match done {
            Some(true) => {
                let page = d.to_page();
                self.ed.set_page(page, d.all || !several);
                self.after_edit();
                self.want_focus = true;
            }
            Some(false) => self.want_focus = true,
            None => self.page_dlg = Some(d),
        }
    }
}

impl App {
    pub(super) fn open_merge(&mut self) {
        let mut d = crate::features::merge::model::MergeDlg::default();
        // The document open now goes first, when it is a file.
        if let Some(p) = &self.ed.doc.path {
            d.add([p.clone()]);
        }
        self.merge_dlg = Some(d);
    }

    /// The 문서 합치기 window: the files and their order.
    pub(super) fn merge_window(&mut self, ctx: &egui::Context) {
        use crate::features::merge::model::{Dest, Job};
        let Some(mut d) = self.merge_dlg.take() else { return };
        match crate::features::merge::ui::show(ctx, &mut d) {
            Some(true) => self.merging = Some(Job::start(ctx, d.files, Dest::NewDoc)),
            Some(false) => self.want_focus = true,
            None => self.merge_dlg = Some(d),
        }
    }

    /// 파일 끼워 넣기: another file's contents where the caret is.
    pub(super) fn insert_file(&mut self, ctx: &egui::Context) {
        use crate::features::merge::model::{Dest, Job};
        if self.merging.is_some() {
            return;
        }
        let Some(p) = crate::features::merge::ui::pick_file() else { return };
        self.merging = Some(Job::start(ctx, vec![p], Dest::Caret));
    }

    /// 파일에서 줄 이어 붙이기: an Excel sheet's, a CSV file's (or any
    /// document's first table's) rows under the caret's table.
    pub(super) fn append_rows(&mut self, ctx: &egui::Context) {
        use crate::features::merge::model::{Dest, Job};
        if self.merging.is_some() {
            return;
        }
        if !self.ed.in_table() {
            self.status = "줄을 이어 붙일 표 안을 먼저 누르세요".into();
            return;
        }
        let Some(p) = crate::features::merge::ui::pick_file() else { return };
        self.merging = Some(Job::start(ctx, vec![p], Dest::TableRows));
    }

    /// Takes the joined files once they are read. `wait`: until they are.
    pub(super) fn poll_merge(&mut self, wait: bool) {
        use crate::features::merge::model::Dest;
        let Some(job) = &self.merging else { return };
        let Some(got) = job.take(wait) else { return };
        let (into, count) = (job.into, job.count);
        self.merging = None;
        match got {
            Ok(d) => match into {
                Dest::NewDoc => {
                    let status = format!("파일 {count}개를 이어 붙였습니다. 새 문서라 저장할 때 이름을 정합니다");
                    let status = match skipped_message(&d) {
                        s if s.is_empty() => status,
                        s => format!("{status} · {s}"),
                    };
                    self.show_doc(d, status);
                    self.ed.mark_unsaved();
                    self.relayout();
                }
                Dest::Caret => {
                    self.ed.insert_document(d);
                    self.after_edit();
                    self.want_focus = true;
                }
                Dest::TableRows => {
                    self.status = match self.ed.append_rows_from(&d) {
                        None if !self.ed.in_table() => "표 밖으로 나가서 줄을 이어 붙이지 못했습니다. 표 안을 누르고 다시 하세요".into(),
                        None => "그 파일에는 가져올 표가 없습니다".into(),
                        Some(a) if a.rows == 0 => "그 파일에는 이어 붙일 줄이 없습니다 (머리글뿐이거나 비어 있음)".into(),
                        Some(a) => {
                            let mut s = format!("표 아래에 {}줄을 이어 붙였습니다", a.rows);
                            if a.header_skipped {
                                s += " · 같은 머리글 줄은 뺐습니다";
                            }
                            if a.cols_dropped > 0 {
                                s += &format!(" · 표보다 많은 칸 {}개는 뺐습니다", a.cols_dropped);
                            }
                            s
                        }
                    };
                    self.after_edit();
                    self.want_focus = true;
                }
            },
            Err(e) => self.status = e,
        }
    }
}
