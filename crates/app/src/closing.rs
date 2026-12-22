//! Closing the window with unsaved work. eframe calls the program's `ui`
//! only while the window shows; minimized or hidden behind other windows,
//! it calls `logic` alone, and a close asked for then (from the taskbar,
//! by Windows shutting down, by another program) went through without the
//! program ever asking about the unsaved work. So the question is asked
//! from `logic`, which runs either way:
//!
//! ```ignore
//! fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//!     if ttukttak_app::closing::hold(ctx, !self.allow_close && self.first_dirty().is_some()) {
//!         // show the unsaved one and ask about it
//!     }
//! }
//! ```

/// When the window is asked to close and `keep` (there is unsaved work to
/// ask about), stops the close and brings the window back (out of the
/// taskbar, to the front) so the question can be seen. Returns whether it
/// stopped it.
pub fn hold(ctx: &egui::Context, keep: bool) -> bool {
    if !keep || !ctx.input(|i| i.viewport().close_requested()) {
        return false;
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
    if ctx.input(|i| i.viewport().minimized) == Some(true) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn closing(minimized: bool) -> egui::RawInput {
        let mut raw = egui::RawInput::default();
        let info = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
        info.events.push(egui::ViewportEvent::Close);
        info.minimized = Some(minimized);
        raw
    }

    fn commands(out: &egui::LogicOutput) -> Vec<egui::ViewportCommand> {
        out.viewport_commands.get(&egui::ViewportId::ROOT).cloned().unwrap_or_default()
    }

    /// Minimized, with unsaved work: the close is stopped and the window
    /// comes back; with nothing unsaved it closes.
    #[test]
    fn a_hidden_window_with_unsaved_work_stays_and_comes_back() {
        let ctx = egui::Context::default();
        let mut held = false;
        let out = ctx.run_logic(&closing(true), |ctx| held = hold(ctx, true));
        let c = commands(&out);
        assert!(held && c.contains(&egui::ViewportCommand::CancelClose), "{c:?}");
        assert!(c.contains(&egui::ViewportCommand::Minimized(false)) && c.contains(&egui::ViewportCommand::Focus));

        let out = ctx.run_logic(&closing(true), |ctx| held = hold(ctx, false));
        assert!(!held && !commands(&out).contains(&egui::ViewportCommand::CancelClose));

        // Not asked to close: nothing.
        let out = ctx.run_logic(&egui::RawInput::default(), |ctx| held = hold(ctx, true));
        assert!(!held && commands(&out).is_empty());
    }
}
