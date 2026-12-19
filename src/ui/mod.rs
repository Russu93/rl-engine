//! Инструменты для создания интерфейсов (UI) текстового рогалика.
//!
//! Модуль предоставляет строительные блоки для ретро-RPG интерфейсов,
//! которые рисуются в [`ScreenBuffer`]:
//!
//!   * [`layout`](crate::ui::layout) — [`Rect`]/[`Size`]: прямоугольные области и компоновка;
//!   * [`frame`](crate::ui::frame) — [`FrameStyle`] и [`draw_frame`]: рамки с заголовком;
//!   * [`theme`](crate::ui::theme) — [`palette`](crate::ui::palette) и [`Theme`]: палитра и цветовые темы;
//!   * [`widgets`](crate::ui::widgets) — [`Label`], [`Menu`], [`Dialog`], [`ProgressBar`],
//!     [`KeyHints`]: готовые виджеты.
//!
//! Все виджеты не зависят от терминала и рисуют в переданный буфер экрана,
//! поэтому их легко тестировать headless и компоновать между собой.
//!
//! Публичные имена реэкспортируются из корня модуля (`crate::ui::Menu` и т.д.),
//! чтобы код движка не зависел от внутренней раскладки файлов.

pub mod layout;
pub mod frame;
pub mod theme;
pub mod widgets;

pub use layout::{Align, Rect, Size};
pub use frame::{clear_rect, draw_frame, fill_rect, FrameStyle};
pub use theme::{palette, Theme};
pub use widgets::{Dialog, DialogResult, KeyHints, Label, Menu, MenuResult, ProgressBar};

#[cfg(test)]
mod tests;
