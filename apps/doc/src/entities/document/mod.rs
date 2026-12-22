//! The document: `model` (its parts), `layout` (lines and pages), `render`
//! (drawing pages), `api` (opening hwp, hwpx, docx, xlsx; saving hwpx,
//! docx; PDF out) and `merge` (joining documents).

pub mod api;
pub mod layout;
pub mod merge;
pub mod model;
pub mod render;
