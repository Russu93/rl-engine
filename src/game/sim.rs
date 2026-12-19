//! Headless-симуляция партии без терминала: [`simulate`] прогоняет игру
//! с ботом и возвращает итог ([`SimReport`]).
//!
//! Используется тестами песочницы и инструментами балансировки.

use super::state::{Game, GameDef};
use crate::term::Input;

/// Итог headless-симуляции партии ([`simulate`]).
#[derive(Clone, Debug)]
pub struct SimReport {
    /// Сколько ходов сыграно.
    pub turns: usize,
    /// Завершилась ли игра (победа, поражение или выход).
    pub over: bool,
    /// Завершилась ли игра победой (актуально при `over`).
    pub won: bool,
    /// Хвост журнала: последние сообщения партии.
    pub log: Vec<String>,
}

/// Песочница для тестов: прогоняет игру headless без терминала.
///
/// Функция `bot` выбирает действие игрока на каждом шаге (например, «жадно»
/// идти к цели или случайно блуждать). Симуляция идёт до `max_turns` ходов
/// или до конца партии. Удобно для интеграционных тестов и подкрутки баланса:
/// движок, скрипты и AI крутятся без экрана и звука.
pub fn simulate(def: &GameDef, bot: impl Fn(&Game) -> Input, max_turns: usize) -> SimReport {
    let mut game = Game::new(def.clone());
    let mut turns = 0;
    while turns < max_turns && !game.over {
        let input = bot(&game);
        game.step(input);
        turns += 1;
    }
    // Последние записи журнала (не больше пяти).
    let log = game.log.iter().rev().take(5).rev().cloned().collect();
    SimReport {
        turns,
        over: game.over,
        won: game.won,
        log,
    }
}
