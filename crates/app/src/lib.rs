//! What every 뚝딱 program does around its window, apart from how things
//! look (that is `ttukttak-ui`): it remembers where the window was
//! (`window`), keeps its settings file whole (`storage`), and reads the
//! files it is asked to open in the background while the window says so
//! (`opening`), and asks about unsaved work before the window closes, even
//! a minimized one (`closing`).

pub mod closing;
pub mod opening;
pub mod storage;
pub mod window;
