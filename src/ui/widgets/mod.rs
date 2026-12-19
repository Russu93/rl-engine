//! Виджеты интерфейса: лейблы, меню, диалоги, полосы прогресса, подсказки.
//!
//! Все виджеты рисуют в переданный [`ScreenBuffer`](crate::term::ScreenBuffer)
//! и не зависят от терминала — их легко тестировать headless.

pub mod label;
pub mod menu;
pub mod dialog;
pub mod progress;
pub mod keyhints;

pub use label::Label;
pub use menu::{Menu, MenuResult};
pub use dialog::{Dialog, DialogResult};
pub use progress::ProgressBar;
pub use keyhints::KeyHints;
