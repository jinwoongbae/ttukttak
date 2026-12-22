//! What every 뚝딱 program does around its window, apart from how things
//! look (that is `ttukttak-ui`): it remembers where the window was
//! (`window`), keeps its settings file whole (`storage`), and reads the
//! files it is asked to open in the background while the window says so
//! (`opening`).

pub mod opening;
pub mod storage;
pub mod window;
