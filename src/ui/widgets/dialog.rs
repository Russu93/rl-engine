//! [`Dialog`] — модальное окно с текстом, кнопками и
//! прокруткой длинных списков.

use crate::term::{Input, ScreenBuffer};
use crate::tile::Color;
use crate::ui::palette;
use crate::ui::{clear_rect, draw_frame, FrameStyle, Rect};

// ============================================================================
//  Dialog — модальное окно с текстом и кнопками
// ============================================================================

/// Результат обработки ввода диалога.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogResult {
    /// Ввод не привёл к решению.
    None,
    /// Нажата кнопка с указанным индексом.
    Button(usize),
    /// Диалог отменён (`Esc`, `Backspace`, `q`).
    Cancelled,
}

/// Модальное окно: заголовок, несколько строк текста и кнопки.
///
/// Управление: `←`/`→` (или `↑`/`↓`) переключают кнопки, `Enter`/`Space`
/// подтверждают выбранную, цифры `1`..`9` нажимают кнопку сразу, `Esc`/`q`
/// отменяют диалог.
#[derive(Clone, Debug)]
pub struct Dialog {
    /// Заголовок окна.
    pub title: String,
    /// Строки текста.
    pub lines: Vec<String>,
    /// Подписи кнопок.
    pub buttons: Vec<String>,
    /// Индекс выбранной кнопки.
    pub selected: usize,
    /// Смещение прокрутки текста (строк от начала), если текст не влезает.
    pub scroll: usize,
    /// Стиль рамки.
    pub frame: FrameStyle,
    /// Цвет фона окна.
    pub bg: Option<Color>,
    /// Цвет текста.
    pub fg: Option<Color>,
    /// Цвет обычных кнопок.
    pub button_fg: Option<Color>,
    /// Цвет выбранной кнопки.
    pub selected_fg: Option<Color>,
    /// Цвет фона выбранной кнопки.
    pub selected_bg: Option<Color>,
}

impl Dialog {
    /// Создаёт пустой диалог с ретро-стилем по умолчанию.
    pub fn new(title: impl Into<String>) -> Self {
        Dialog {
            title: title.into(),
            lines: Vec::new(),
            buttons: Vec::new(),
            selected: 0,
            scroll: 0,
            frame: FrameStyle::double(palette::GOLD),
            bg: Some(palette::PANEL_BG),
            fg: Some(palette::PARCHMENT),
            button_fg: Some(palette::STONE),
            selected_fg: Some(palette::GOLD),
            selected_bg: Some(palette::HIGHLIGHT_BG),
        }
    }

    /// Билдер: добавляет строку текста.
    pub fn line(mut self, text: impl Into<String>) -> Self {
        self.lines.push(text.into());
        self
    }

    /// Билдер: добавляет кнопку.
    pub fn button(mut self, text: impl Into<String>) -> Self {
        self.buttons.push(text.into());
        self
    }

    /// Создаёт простое информационное окно с одной кнопкой `OK`.
    pub fn message(title: impl Into<String>, lines: &[&str]) -> Self {
        let mut d = Dialog::new(title).button("OK");
        for l in lines {
            d.lines.push((*l).to_string());
        }
        d
    }

    /// Перемещает выбор на следующую кнопку (с циклическим обходом).
    pub fn next_button(&mut self) {
        if self.buttons.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.buttons.len();
    }

    /// Перемещает выбор на предыдущую кнопку (с циклическим обходом).
    pub fn prev_button(&mut self) {
        if self.buttons.is_empty() {
            return;
        }
        let n = self.buttons.len();
        self.selected = (self.selected + n - 1) % n;
    }

    /// Сколько строк текста влезает в окно высотой `view` строк
    /// (заголовок, кнопки и рамки вычитаются вызывающим кодом).
    ///
    /// Возвращает максимальное смещение прокрутки: `0`, если текст влезает
    /// целиком.
    pub fn max_scroll(&self, view: usize) -> usize {
        self.lines.len().saturating_sub(view)
    }

    /// Прокручивает текст на `delta` строк (в пределах `0..=max_scroll(view)`).
    ///
    /// Отрицательное `delta` — вверх, положительное — вниз.
    pub fn scroll_by(&mut self, delta: i32, view: usize) {
        let max = self.max_scroll(view) as i32;
        let cur = (self.scroll.min(max as usize)) as i32;
        self.scroll = (cur + delta).clamp(0, max) as usize;
    }

    /// Обрабатывает ввод и возвращает результат взаимодействия с диалогом.
    pub fn handle_input(&mut self, input: Input) -> DialogResult {
        match input {
            Input::Left | Input::Up => {
                self.prev_button();
                DialogResult::None
            }
            Input::Right | Input::Down => {
                self.next_button();
                DialogResult::None
            }
            Input::Confirm => {
                if self.buttons.is_empty() {
                    DialogResult::None
                } else {
                    DialogResult::Button(self.selected.min(self.buttons.len() - 1))
                }
            }
            Input::Back | Input::Quit => DialogResult::Cancelled,
            Input::Char(c) => {
                // Цифры 1..9 — мгновенное нажатие кнопки.
                if let Some(d) = c.to_digit(10) {
                    if d >= 1 {
                        let idx = (d as usize) - 1;
                        if idx < self.buttons.len() {
                            self.selected = idx;
                            return DialogResult::Button(idx);
                        }
                    }
                }
                DialogResult::None
            }
            _ => DialogResult::None,
        }
    }

    /// Минимальный размер окна под заголовок, текст и кнопки.
    pub fn desired_size(&self) -> (usize, usize) {
        let title_w = self.title.chars().count() + 6;
        let lines_w = self
            .lines
            .iter()
            .map(|l| l.chars().count() + 4)
            .max()
            .unwrap_or(0);
        let buttons_w: usize = self
            .buttons
            .iter()
            .map(|b| b.chars().count() + 4) // "[ ... ]"
            .sum::<usize>()
            + self.buttons.len().saturating_sub(1) * 2
            + 4;
        let w = title_w.max(lines_w).max(buttons_w).max(20);
        let h = (self.lines.len() + 4).max(5);
        (w, h)
    }

    /// Рисует диалог в область `rect`.
    pub fn render(&self, buf: &mut ScreenBuffer, rect: Rect) {
        if rect.is_empty() {
            return;
        }
        if let Some(bg) = self.bg {
            clear_rect(buf, rect, Some(bg));
        }
        draw_frame(buf, rect, Some(&self.title), self.frame);

        let inner = rect.inner(1);
        if inner.is_empty() {
            return;
        }

        // Строка кнопок — последняя строка внутренней области.
        let buttons_y = inner.bottom().saturating_sub(1);

        // Текст (с прокруткой: показываем окно строк, начиная с `scroll`).
        let view = buttons_y.saturating_sub(inner.y);
        let scroll = self.scroll.min(self.max_scroll(view));
        for (i, line) in self.lines.iter().skip(scroll).enumerate() {
            let y = inner.y + i;
            if y >= buttons_y {
                break; // не наезжаем на кнопки
            }
            let x = inner.x + 1;
            let max = inner.w.saturating_sub(2);
            for (j, ch) in line.chars().take(max).enumerate() {
                buf.set_styled(x + j, y, ch, self.fg, self.bg, false);
            }
        }

        // Кнопки: `[ Текст ]`, выбранная подсвечена фоном.
        if !self.buttons.is_empty() && inner.h >= 2 {
            let rendered: Vec<String> = self
                .buttons
                .iter()
                .map(|b| format!("[ {} ]", b))
                .collect();
            let total_w: usize = rendered.iter().map(|s| s.chars().count()).sum::<usize>()
                + self.buttons.len().saturating_sub(1) * 2;
            let mut x = inner.x + inner.w.saturating_sub(total_w) / 2;
            for (i, text) in rendered.iter().enumerate() {
                let is_sel = i == self.selected;
                let (fg, bg, bold) = if is_sel {
                    (
                        self.selected_fg.or(self.fg),
                        self.selected_bg.or(self.bg),
                        true,
                    )
                } else {
                    (self.button_fg, self.bg, false)
                };
                for ch in text.chars() {
                    if x >= inner.right() {
                        break;
                    }
                    buf.set_styled(x, buttons_y, ch, fg, bg, bold);
                    x += 1;
                }
                // Разделитель между кнопками.
                if i + 1 < rendered.len() {
                    for _ in 0..2 {
                        if x < inner.right() {
                            buf.set_styled(x, buttons_y, ' ', None, self.bg, false);
                            x += 1;
                        }
                    }
                }
            }
        }
    }

    /// Центрирует диалог в области `area` и рисует его.
    ///
    /// Если диалог не влезает в область, его размеры ужимаются до области:
    /// лишний текст прокручивается ([`scroll`](Dialog::scroll)), а кнопки
    /// остаются на экране.
    pub fn render_centered(&self, buf: &mut ScreenBuffer, area: Rect) {
        let (w, h) = self.desired_size();
        let w = w.min(area.w.max(20));
        let h = h.min(area.h.max(5));
        let r = area.centered(w, h);
        self.render(buf, r);
    }
}
