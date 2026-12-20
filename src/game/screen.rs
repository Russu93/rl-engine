//! Экранное представление состояния игры: [`Game::build_screen`] собирает
//! буфер экрана (карта + HUD), [`Game::render`](struct.Game.html#method.render)
//! выводит его в терминал.
//!
//! Вынесено из `state`, чтобы логика партии и рендер жили отдельно: буфер
//! экрана тестируется headless и может переиспользоваться другим backend'ом.

use super::state::{Game, HUD_H, MAX_BAR_W, MIN_BAR_W, MIN_MAP_H, MIN_SCREEN_W, Victory};
use crate::term::{ScreenBuffer, Terminal};
use crate::tile::Color;
use crate::ui::{self, Align, KeyHints, Label, ProgressBar, Rect};

impl Game {
    /// Запасной размер экрана, когда реальный размер терминала неизвестен.
    ///
    /// Это «размер по карте»: ширина не уже [`MIN_SCREEN_W`], высота — карта
    /// плюс [`HUD_H`]. Используется headless-сборкой кадра и тестами.
    pub fn fallback_screen_size(&self) -> (usize, usize) {
        (
            self.def.width.max(MIN_SCREEN_W),
            self.def.height + HUD_H,
        )
    }

    /// Собирает буфер экрана для текущего состояния (без ввода-вывода).
    ///
    /// Размер берётся из запасного ([`fallback_screen_size`](Game::fallback_screen_size)),
    /// потому что реального терминала здесь нет. Для отрисовки в окне используйте
    /// [`build_screen_with`](Game::build_screen_with) с размером терминала.
    pub fn build_screen(&self) -> ScreenBuffer {
        let (w, h) = self.fallback_screen_size();
        self.build_screen_with(w, h)
    }

    /// Собирает буфер экрана ровно под заданный размер терминала.
    ///
    /// Отличия от «размера по карте»:
    ///
    ///   * буфер всегда равен запрошенному `term_w x term_h` — лишние строки не
    ///     переносятся и не ломают картинку;
    ///   * HUD прижат к **низу** экрана, а карте отдаётся всё остальное место;
    ///   * полосы прогресса и подписи растягиваются по ширине экрана;
    ///   * если карта не помещается, показывается её часть вокруг игрока
    ///     (камера центрируется на герое).
    pub fn build_screen_with(&self, term_w: usize, term_h: usize) -> ScreenBuffer {
        let map_w = self.def.width;
        let map_h = self.def.height;
        // Экран = размер терминала (не меньше пары клеток, иначе буфера не
        // существует).
        let screen_w = term_w.max(2);
        let screen_h = term_h.max(2);
        // HUD прижат к низу: разделитель и 6 строк панели. Под карту всегда
        // остаётся хотя бы MIN_MAP_H строк — панель не съедает весь экран.
        let hud_h = HUD_H.min(screen_h.saturating_sub(MIN_MAP_H));
        let hud_top = screen_h - hud_h;
        // Сколько строк отведено под карту (всё, что выше панели).
        let map_area_h = hud_top;

        // --- Камера: если карта не влезает, центрируем вид на игроке ---
        let view_w = map_w.min(screen_w);
        let view_h = map_h.min(map_area_h);
        let p = self.player();
        let cam_x = if map_w > screen_w {
            (p.x as usize).saturating_sub(view_w / 2).min(map_w - view_w)
        } else {
            0
        };
        let cam_y = if map_h > map_area_h {
            (p.y as usize).saturating_sub(view_h / 2).min(map_h - view_h)
        } else {
            0
        };

        let mut buf = ScreenBuffer::new(screen_w, screen_h);
        let full = Rect::new(0, 0, screen_w, screen_h);
        // Цвета берутся из темы игры (директива `theme` в `.rgl`).
        let th = &self.def.theme;
        // Ночной фон всего экрана (закрывает место справа и под картой).
        ui::clear_rect(&mut buf, full, Some(th.night));

        // --- Рельеф (тайлы карты) ---
        for y in cam_y..cam_y.saturating_add(view_h) {
            for x in cam_x..cam_x.saturating_add(view_w) {
                let (cx, cy) = (x as i32, y as i32);
                // Неисследованные клетки остаются пустыми (ночным фоном).
                if !self.explored.contains(&(cx, cy)) {
                    buf.set_styled(x - cam_x, y - cam_y, ' ', None, Some(th.night), false);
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
                buf.set_styled(x - cam_x, y - cam_y, sym, Some(color), Some(th.night), false);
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
            // Сущность рисуется, если попадает в окно камеры.
            let (ex, ey) = (e.x as usize, e.y as usize);
            if ex >= cam_x && ey >= cam_y && ex < cam_x + view_w && ey < cam_y + view_h {
                // Игрока выделяем полужирным.
                buf.set_styled(
                    ex - cam_x,
                    ey - cam_y,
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
            buf.set_styled(x, hud_top, '─', Some(th.stone), Some(th.night), false);
        }

        // Геометрия панели: полосы тянутся на половину ширины (но не уже 6 и
        // не шире 22 колонок), подписи занимают всё остальное место.
        let bar_w = bar_width(screen_w);
        let label_x = (bar_w + 3).min(screen_w.saturating_sub(1));
        let label_w = screen_w.saturating_sub(label_x + 1);

        // Строка 1: полоса здоровья и номер хода.
        let hp_color = if p.hp * 2 <= p.max_hp {
            th.blood
        } else {
            th.moss
        };
        ProgressBar::new(p.hp.max(0), p.max_hp)
            .fg(hp_color)
            .bg(th.night)
            .render(&mut buf, Rect::new(1, hud_top + 1, bar_w, 1));
        Label::new(format!("Ход: {}", self.turn))
            .fg(th.parchment)
            .bg(th.night)
            .render(&mut buf, Rect::new(label_x, hud_top + 1, label_w, 1));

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
            .render(&mut buf, Rect::new(1, hud_top + 2, bar_w, 1));
        Label::new(goal_text)
            .fg(th.stone)
            .bg(th.night)
            .render(&mut buf, Rect::new(label_x, hud_top + 2, label_w, 1));

        // Строки 3–4: две последние записи журнала (старая сверху, свежая снизу).
        let msg2 = if self.log.len() > 1 {
            self.log[self.log.len() - 2].as_str()
        } else {
            ""
        };
        let msg1 = self.log.last().map(|s| s.as_str()).unwrap_or("");
        buf.print_styled(
            1,
            hud_top + 3,
            msg2,
            Some(th.stone),
            Some(th.night),
            false,
        );
        buf.print_styled(
            1,
            hud_top + 4,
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
                .render(&mut buf, Rect::new(0, hud_top + 5, screen_w, 1));
        }

        // Строка 6: подсказки по клавишам. Подсказки `E` и `P` показываем
        // только там, где в игре есть экипируемые и лечебные предметы.
        let mut hints = KeyHints::new().add("↑↓←→", "ход").add(".", "ждать");
        if !self.def.equip.is_empty() {
            hints = hints.add("E", "экип");
        }
        if self.def.entities.iter().any(|e| e.is_item && e.heal > 0) {
            hints = hints.add("P", "зелье");
        }
        hints
            .add("Esc", "пауза")
            .add("M", "звук")
            .colors(th.gold, th.parchment)
            .render(&mut buf, Rect::new(1, hud_top + 6, screen_w.saturating_sub(2), 1));

        buf
    }

    /// Отрисовывает текущее состояние в терминал.
    ///
    /// Размер кадра берётся из терминала; если его узнать не удалось, берётся
    /// запасной ([`fallback_screen_size`](Game::fallback_screen_size)).
    pub fn render(&mut self, term: &mut Terminal) {
        let (w, h) = term.size().unwrap_or_else(|| self.fallback_screen_size());
        let buf = self.build_screen_with(w, h);
        let _ = term.draw(&buf);
    }
}

/// Ширина полос прогресса HUD для экрана заданной ширины.
///
/// Полоса растягивается на половину свободной ширины, но не шире [`MAX_BAR_W`]
/// и не уже [`MIN_BAR_W`] колонок: на узком экране справа остаётся место
/// подписям, на широком — полоса не превращается в полотно.
pub(super) fn bar_width(screen_w: usize) -> usize {
    let half = screen_w.saturating_sub(2) / 2;
    half.clamp(MIN_BAR_W, MAX_BAR_W)
}
