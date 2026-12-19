//! Описание игры, состояние и пошаговый игровой цикл.
//!
//! Модуль разбит на три части:
//!
//!   * `state` — [`GameDef`] (статическое описание игры: тайлы, карта,
//!     сущности, условие победы) и [`Game`] (изменяемое состояние партии:
//!     обзор, журнал, счётчики) с пошаговым циклом `Game::step`;
//!   * `app` — экранное приложение: меню, пауза, справка, запуск в
//!     терминале ([`run`], [`run_from_pack`]);
//!   * `sim` — headless-симуляция партии ([`simulate`](crate::game::simulate), [`SimReport`](crate::game::SimReport)).
//!
//! Игровой цикл строго пошаговый: один ход игрока → ход всех монстров →
//! пересчёт обзора → проверка условий победы/поражения.

mod state;
mod screen;
mod app;
mod sim;

pub use state::{Game, GameDef, Victory};
pub use app::{run, run_from_pack};
pub use sim::{simulate, SimReport};

#[cfg(test)]
pub(crate) mod tests;
