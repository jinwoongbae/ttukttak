//! The bar at the bottom: coordinates, drawing aids, model and sheets.

use super::*;

impl App {
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        use ttukttak_ui::status;
        let mut done = None;
        let proj = if self.camera.projection == Projection::Perspective { "원근" } else { "평행" };
        let right = format!("{proj} · 객체 {}", self.s.doc.entities.len());
        status::bar(
            ui,
            |ui| {
                let c = self.cursor.unwrap_or(DVec3::ZERO);
                status::mono(ui, format!("{:>12}  {:>12}  {:>10}", fmt4(c.x), fmt4(c.y), fmt4(c.z)));
                status::divider(ui);
                ttukttak_ui::controls::toggle_chip(ui, &mut self.grid, "그리드", "그리드 켜기/끄기 (F7)");
                ttukttak_ui::controls::toggle_chip(ui, &mut self.ortho, "직교", "직교 켜기/끄기 (F8)");
                ttukttak_ui::controls::toggle_chip(ui, &mut self.osnap, "객체 스냅", "객체 스냅 켜기/끄기 (F3)");
                status::divider(ui);
                let l = &self.s.doc.layers[self.s.doc.current_layer];
                swatch(ui, l.color);
                status::text(ui, l.name.clone());
                // Model space and the drawing's sheets.
                status::divider(ui);
                done = Some(self.sheets.show(ui, &mut self.s));
            },
            |ui| {
                status::version(ui, env!("CARGO_PKG_VERSION"));
                status::dim(ui, right);
            },
        );
        if let Some(done) = done {
            if done.deleted {
                // The views kept by sheet index shift with it.
                self.follow_space();
                self.space_cams.retain(|s, _| s.is_none());
            }
            if let Some(to) = done.to {
                self.switch_space(to);
            }
        }
    }
}
