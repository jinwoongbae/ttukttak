//! What every 뚝딱 program looks like: the dark chrome and its fonts
//! (`theme`), the icons they all draw the same way (`icons`), and the
//! toolbar groups and buttons their screens are built from (`controls`), and
//! the colour palette and chooser (`color`), dialogs (`dialog`), the row of
//! open files (`tabs`), and titles, captions and hints (`text`).
//! Each program brings its own accent colour and its own icons on top.

#[cfg(test)]
mod behave;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod interact;
pub mod color;
pub mod controls;
pub mod dialog;
pub mod icons;
pub mod perf;
pub mod status;
pub mod tabs;
pub mod text;
pub mod theme;
pub mod widgets;
