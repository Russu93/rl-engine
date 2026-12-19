//! [`Menu`] — меню с навигацией, хоткеями и выбором.

use crate::term::{Input, ScreenBuffer};
use crate::tile::Color;
use crate::ui::palette;
use crate::ui::{clear_rect, draw_frame, FrameStyle, Rect};

// ============================================================================
//  Menu — меню выбора
// ============================================================================

/// Пункт меню.
#[derive(Clone, Debug)]
pub struct MenuItem {
    /// Текст пункта.
    pub label: String,
    /// Доступен ли пункт для выбора (неактивные пропускаются навигацией).
    pub enabled: bool,
}

impl MenuItem {
    /// Создаёт активный пункт меню.
    pub fn new(label: impl Into<String>) -> Self {
        MenuItem {
            label: label.into(),
            enabled: true,
        }
    }

    /// Билдер: включает/выключает пункт.
    pub fn enabled(mut self, v: bool) -> Self {
        self.enabled = v;
        self
    }
}

/// Результат обработки ввода меню.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuResult {
    /// Ввод не привёл к выбору (навигация или игнорируемое действие).
    None,
    /// Выбран пункт с указанным индексом.
    Selected(usize),
    /// Пользователь отменил/закрыл меню (`Esc`, `Backspace`, `q`).
    Cancelled,
}

/// Меню выбора с навигацией, прокруткой и горячими клавишами.
///
/// Меню рисуется в заданном [`Rect`] (обычно центрированном на экране через
/// [`render_centered`](Menu::render_centered)). Управление:
///
///   * `↑`/`↓` (или `k`/`j`) — перемещение по пунктам (неактивные пункты
///     пропускаются);
///   * `Enter`/`Space` — выбор текущего пункта;
///   * цифры `1`..`9` — быстрый выбор пункта по номеру;
///   * `Esc`/`q` — отмена.
///
/// ```ignore
/// let mut menu = Menu::new("Пауза").items(["Продолжить", "Выход"]);
/// match menu.handle_input(input) {
///     MenuResult::Selected(0) => { /* ... */ }
///     MenuResult::Selected(_) => break,
///     MenuResult::Cancelled => { /* ... */ }
///     MenuResult::None => {}
/// }
/// ```
#[derive(Clone, Debug)]
pub struct Menu {
    /// Заголовок окна меню (показывается в верхней рамке).
    pub title: String,
    /// Пункты меню.
    pub items: Vec<MenuItem>,
    /// Индекс выбранного пункта.
    pub selected: usize,
    /// Подсказка внизу окна (если `Some`).
    pub hint: Option<String>,
    /// Стиль рамки.
    pub frame: FrameStyle,
    /// Цвет фона окна.
    pub bg: Option<Color>,
    /// Цвет обычного текста.
    pub fg: Option<Color>,
    /// Цвет выбранного пункта.
    pub selected_fg: Option<Color>,
    /// Цвет фона выбранного пункта.
    pub selected_bg: Option<Color>,
    /// Цвет неактивных пунктов.
    pub disabled_fg: Option<Color>,
}

impl Menu {
    /// Создаёт пустое меню с ретро-стилем по умолчанию.
    pub fn new(title: impl Into<String>) -> Self {
        Menu {
            title: title.into(),
            items: Vec::new(),
            selected: 0,
            hint: Some("↑↓ — выбор   Enter — ок   Esc — назад".into()),
            frame: FrameStyle::double(palette::GOLD),
            bg: Some(palette::PANEL_BG),
            fg: Some(palette::PARCHMENT),
            selected_fg: Some(palette::GOLD),
            selected_bg: Some(palette::HIGHLIGHT_BG),
            disabled_fg: Some(palette::STONE),
        }
    }

    /// Билдер: добавляет активный пункт.
    pub fn item(mut self, label: impl Into<String>) -> Self {
        self.items.push(MenuItem::new(label));
        self
    }

    /// Билдер: добавляет неактивный пункт.
    pub fn item_disabled(mut self, label: impl Into<String>) -> Self {
        self.items.push(MenuItem::new(label).enabled(false));
        self
    }

    /// Билдер: добавляет несколько активных пунктов из итератора строк.
    pub fn items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for label in items {
            self.items.push(MenuItem::new(label));
        }
        self
    }

    /// Билдер: задаёт подсказку внизу окна.
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        self.hint = Some(text.into());
        self
    }

    /// Билдер: убирает подсказку внизу окна.
    pub fn without_hint(mut self) -> Self {
        self.hint = None;
        self
    }

    /// Билдер: задаёт индекс выбранного пункта (с ограничением по диапазону).
    pub fn selected(mut self, index: usize) -> Self {
        if !self.items.is_empty() {
            self.selected = index.min(self.items.len() - 1);
        }
        self
    }

    /// Перемещает выбор на следующий активный пункт (с циклическим обходом).
    pub fn next(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        }
        for step in 1..=n {
            let i = (self.selected + step) % n;
            if self.items[i].enabled {
                self.selected = i;
                return;
            }
        }
    }

    /// Перемещает выбор на предыдущий активный пункт (с циклическим обходом).
    pub fn prev(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        }
        for step in 1..=n {
            let i = (self.selected + n - (step % n)) % n;
            if self.items[i].enabled {
                self.selected = i;
                return;
            }
        }
    }

    /// Обрабатывает ввод и возвращает результат взаимодействия с меню.
    ///
    /// Навигация меняет `selected` и возвращает [`MenuResult::None`].
    /// Подтверждение активного пункта возвращает [`MenuResult::Selected`].
    pub fn handle_input(&mut self, input: Input) -> MenuResult {
        match input {
            Input::Up => {
                self.prev();
                MenuResult::None
            }
            Input::Down => {
                self.next();
                MenuResult::None
            }
            Input::Confirm => {
                if let Some(item) = self.items.get(self.selected) {
                    if item.enabled {
                        return MenuResult::Selected(self.selected);
                    }
                }
                MenuResult::None
            }
            Input::Back | Input::Quit => MenuResult::Cancelled,
            Input::Char(c) => {
                // Цифры 1..9 — быстрый выбор пункта по номеру.
                if let Some(d) = c.to_digit(10) {
                    if d >= 1 {
                        let idx = (d as usize) - 1;
                        if idx < self.items.len() && self.items[idx].enabled {
                            self.selected = idx;
                            return MenuResult::Selected(idx);
                        }
                    }
                }
                MenuResult::None
            }
            _ => MenuResult::None,
        }
    }

    /// Минимальный размер окна, чтобы вместить заголовок, пункты и подсказку.
    pub fn desired_size(&self) -> (usize, usize) {
        let title_w = self.title.chars().count() + 6; // "[ ... ]" + запас
        let items_w = self
            .items
            .iter()
            .map(|i| i.label.chars().count() + 4) // "> " + отступ
            .max()
            .unwrap_or(0);
        let hint_w = self
            .hint
            .as_ref()
            .map(|h| h.chars().count() + 2)
            .unwrap_or(0);
        let w = title_w.max(items_w).max(hint_w).max(18);
        // Рамка (2) + пункты + нижний отступ (1) + подсказка (1, если есть).
        let mut h = 2 + self.items.len().max(1) + 1;
        if self.hint.is_some() {
            h += 1;
        }
        (w, h)
    }

    /// Рисует меню в область `rect`.
    pub fn render(&self, buf: &mut ScreenBuffer, rect: Rect) {
        if rect.is_empty() {
            return;
        }
        // Фон окна.
        if let Some(bg) = self.bg {
            clear_rect(buf, rect, Some(bg));
        }
        // Рамка с заголовком.
        draw_frame(buf, rect, Some(&self.title), self.frame);

        let inner = rect.inner(1);
        if inner.is_empty() {
            return;
        }

        // Сколько строк отдаём под подсказку внизу.
        let hint_rows = if self.hint.is_some() && inner.h >= 3 { 1 } else { 0 };
        // Оставляем одну строку нижнего отступа, если есть место.
        let mut items_h = inner.h.saturating_sub(hint_rows + 1);
        if items_h == 0 {
            items_h = inner.h.saturating_sub(hint_rows);
        }
        let items_h = items_h
            .max(1)
            .min(inner.h.saturating_sub(hint_rows).max(1));

        // Прокрутка: выбранный пункт всегда должен быть виден.
        let scroll = if self.selected >= items_h {
            self.selected + 1 - items_h
        } else {
            0
        };

        let fg_default = self.fg;
        let width = inner.w;

        for (row, idx) in (scroll..self.items.len()).take(items_h).enumerate() {
            let y = inner.y + row;
            let item = &self.items[idx];
            let is_sel = idx == self.selected;

            // Фон выделенной строки на всю ширину внутренней области.
            let row_bg = if is_sel { self.selected_bg } else { None };
            if let Some(sbg) = row_bg {
                buf.fill(inner.x, y, width, 1, ' ', self.selected_fg.or(fg_default), Some(sbg), false);
            }

            let (text_fg, bold) = if is_sel {
                (self.selected_fg.or(fg_default), true)
            } else if item.enabled {
                (fg_default, false)
            } else {
                (self.disabled_fg, false)
            };

            // Курсор (`>`), пробел и текст пункта.
            let mut x = inner.x;
            if width > 0 {
                let cursor = if is_sel { '>' } else { ' ' };
                buf.set_styled(x, y, cursor, text_fg, row_bg, bold);
                x += 1;
            }
            if width > 1 {
                buf.set_styled(x, y, ' ', text_fg, row_bg, false);
                x += 1;
            }
            let max_text = width.saturating_sub(2);
            for (i, ch) in item.label.chars().take(max_text).enumerate() {
                buf.set_styled(x + i, y, ch, text_fg, row_bg, bold);
            }
        }

        // Подсказка в самом низу внутренней области.
        if let Some(hint) = &self.hint {
            if hint_rows > 0 {
                let y = inner.bottom() - 1;
                for (i, ch) in hint.chars().take(inner.w).enumerate() {
                    buf.set_styled(inner.x + i, y, ch, self.disabled_fg, self.bg, false);
                }
            }
        }
    }

    /// Центрирует меню в области `area` и рисует его.
    pub fn render_centered(&self, buf: &mut ScreenBuffer, area: Rect) {
        let (w, h) = self.desired_size();
        let r = area.centered(w, h);
        self.render(buf, r);
    }
}
