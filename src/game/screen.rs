//! Экранное представление состояния игры: [`Game::build_screen`] собирает
//! буфер экрана (карта + HUD), [`Game::render`](struct.Game.html#method.render)
//! выводит его в терминал.
//!
//! Вынесено из `state`, чтобы логика партии и рендер жили отдельно: буфер
//! экрана тестируется headless и может переиспользоваться другим backend'ом.

use super::state::{Game, HUD_H, MIN_SCREEN_W, Victory};
use crate::term::{ScreenBuffer, Terminal};
use crate::tile::Color;
use crate::ui::{self, Align, KeyHints, Label, ProgressBar, Rect};

impl Game {
    /// Собирает буфер экрана для текущего состояния (без ввода-вывода).
    ///
    /// Экран состоит из карты (сверху) и HUD (снизу): полоса здоровья,
    /// полоса прогресса цели, две строки журнала и подсказки по клавишам.
    /// Отделено от [`render`](Game::render), чтобы рендер можно было
    /// тестировать headless и переиспользовать в других backend'ах.
    pub fn build_screen(&self) -> ScreenBuffer {
        let w = self.def.width;
        let map_h = self.def.height;
        // Экран не уже 64 колонок — так HUD и меню помещаются даже на
        // маленьких картах.
        let screen_w = w.max(MIN_SCREEN_W);
        let screen_h = map_h + HUD_H;
        let mut buf = ScreenBuffer::new(screen_w, screen_h);
        let full = Rect::new(0, 0, screen_w, screen_h);
        // Цвета берутся из темы игры (директива `theme` в `.rgl`).
        let th = &self.def.theme;
        // Ночной фон всего экрана.
        ui::clear_rect(&mut buf, full, Some(th.night));

        // --- Рельеф (тайлы карты) ---
        for y in 0..map_h {
            for x in 0..w {
                let (cx, cy) = (x as i32, y as i32);
                // Неисследованные клетки остаются пустыми (ночным фоном).
                if !self.explored.contains(&(cx, cy)) {
                    buf.set_styled(x, y, ' ', None, Some(th.night), false);
                    continue;
                }
                // Видима ли клетка сейчас (в радиусе обзора).
                let visible = self.visible.contains(&(cx, cy));
                let tid = self.def.map.tile_at(cx, cy) as usize;
                // Видимые клетки рисуются полным цветом, исследованные —
                // приглушёнными (dim).
                let color = match self.def.tiles.get(tid) {
                    Some(t) => {
                        if visible {
                            t.color
                        } else {
                            t.color.dim(0.4)
                        }
                    }
                    None => Color::new(120, 120, 120),
                };
                let sym = self
                    .def
                    .tiles
                    .get(tid)
                    .map(|t| t.symbol)
                    .unwrap_or('?');
                buf.set_styled(x, y, sym, Some(color), Some(th.night), false);
            }
        }

        // --- Сущности (поверх рельефа) ---
        for e in &self.def.entities {
            if !e.alive() {
                continue; // мёртвые/подобраны не рисуем
            }
            // Игрока видим всегда; монстров и предметы — только в зоне видимости.
            let seen = e.is_player || self.visible.contains(&(e.x, e.y));
            if !seen {
                continue;
            }
            let tid = e.tile as usize;
            let (sym, color) = match self.def.tiles.get(tid) {
                Some(t) => (t.symbol, t.color),
                None => ('?', Color::new(200, 200, 200)),
            };
            if (e.x as usize) < w && (e.y as usize) < map_h {
                // Игрока выделяем полужирным.
                buf.set_styled(
                    e.x as usize,
                    e.y as usize,
                    sym,
                    Some(color),
                    Some(th.night),
                    e.is_player,
                );
            }
        }

        // --- HUD (нижняя панель) ---
        // Разделительная линия между картой и панелью.
        for x in 0..screen_w {
            buf.set_styled(x, map_h, '─', Some(th.stone), Some(th.night), false);
        }

        // Строка 1: полоса здоровья и номер хода.
        let p = self.player();
        let hp_color = if p.hp * 2 <= p.max_hp {
            th.blood
        } else {
            th.moss
        };
        ProgressBar::new(p.hp.max(0), p.max_hp)
            .fg(hp_color)
            .bg(th.night)
            .render(&mut buf, Rect::new(1, map_h + 1, 22, 1));
        Label::new(format!("Ход: {}", self.turn))
            .fg(th.parchment)
            .bg(th.night)
            .render(&mut buf, Rect::new(25, map_h + 1, 20, 1));

        // Строка 2: полоса прогресса цели и её описание.
        let (done, total, goal_color, goal_text) = match self.def.victory {
            Victory::CollectAllItems => (
                self.items_total - self.remaining_items(),
                self.items_total,
                th.gold,
                "Цель: собрать всё золото",
            ),
            Victory::KillAllHostiles => (
                self.hostiles_total - self.remaining_hostiles(),
                self.hostiles_total,
                th.blood,
                "Цель: поверженные враги",
            ),
        };
        ProgressBar::new(done as i32, total.max(1) as i32)
            .fg(goal_color)
            .bg(th.night)
            .render(&mut buf, Rect::new(1, map_h + 2, 22, 1));
        Label::new(goal_text)
            .fg(th.stone)
            .bg(th.night)
            .render(&mut buf, Rect::new(25, map_h + 2, 38, 1));

        // Строки 3–4: две последние записи журнала (старая сверху, свежая снизу).
        let msg2 = if self.log.len() > 1 {
            self.log[self.log.len() - 2].as_str()
        } else {
            ""
        };
        let msg1 = self.log.last().map(|s| s.as_str()).unwrap_or("");
        buf.print_styled(
            1,
            map_h + 3,
            msg2,
            Some(th.stone),
            Some(th.night),
            false,
        );
        buf.print_styled(
            1,
            map_h + 4,
            msg1,
            Some(th.parchment),
            Some(th.night),
            false,
        );

        // Строка 5: крупный итог партии (если игра завершена).
        if self.over {
            let (text, color) = if self.won {
                ("ПОБЕДА!", th.gold)
            } else {
                ("ПОРАЖЕНИЕ", th.blood)
            };
            Label::new(text)
                .fg(color)
                .bg(th.night)
                .bold()
                .align(Align::Center)
                .render(&mut buf, Rect::new(0, map_h + 5, screen_w, 1));
        }

        // Строка 6: подсказки по клавишам.
        KeyHints::new()
            .add("↑↓←→", "ход")
            .add(".", "ждать")
            .add("Esc", "пауза")
            .add("M", "звук")
            .colors(th.gold, th.parchment)
            .render(&mut buf, Rect::new(1, map_h + 6, screen_w.saturating_sub(2), 1));

        buf
    }

    /// Отрисовывает текущее состояние в терминал.
    pub fn render(&mut self, term: &mut Terminal) {
        let buf = self.build_screen();
        let _ = term.draw(&buf);
    }
}
