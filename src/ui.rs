//! Инструменты для создания интерфейсов (UI) текстового рогалика.
//!
//! Модуль предоставляет строительные блоки для ретро-RPG интерфейсов,
//! которые рисуются в [`ScreenBuffer`]:
//!
//!   * [`Rect`] и [`Size`] — прямоугольные области и **компоновка**
//!     (деление экрана по вертикали/горизонтали, отступы, центрирование);
//!   * [`FrameStyle`] и [`draw_frame`] — рамки с заголовком (одинарные и
//!     двойные линии);
//!   * [`Label`] — текстовые **лейблы** с выравниванием, цветом и фоном;
//!   * [`Menu`] — **меню** с навигацией, прокруткой, хоткеями и результатом
//!     выбора;
//!   * [`Dialog`] — модальное окно с текстом и кнопками;
//!   * [`ProgressBar`] — полоса прогресса (здоровье, опыт, золото);
//!   * [`KeyHints`] — строка подсказок по клавишам;
//!   * [`palette`] — ретро-RPG палитра цветов по умолчанию.
//!
//! Все виджеты не зависят от терминала и рисуют в переданный [`ScreenBuffer`],
//! поэтому их легко тестировать headless и компоновать между собой.

use crate::term::{Input, ScreenBuffer};
use crate::tile::Color;

/// Ретро-RPG палитра, используемая UI-виджетами по умолчанию.
pub mod palette {
    use crate::tile::Color;

    /// Золото — заголовки, курсоры, акценты.
    pub const GOLD: Color = Color::new(255, 200, 60);
    /// Пергамент — основной текст.
    pub const PARCHMENT: Color = Color::new(230, 220, 180);
    /// Камень — неактивные элементы и подсказки.
    pub const STONE: Color = Color::new(140, 140, 150);
    /// Кровь — опасность, поражение.
    pub const BLOOD: Color = Color::new(210, 70, 70);
    /// Мох — здоровье, успех.
    pub const MOSS: Color = Color::new(110, 190, 110);
    /// Мана — магия, информация.
    pub const MANA: Color = Color::new(100, 150, 230);
    /// Ночь — фон всего экрана.
    pub const NIGHT: Color = Color::new(10, 10, 22);
    /// Фон панелей и меню.
    pub const PANEL_BG: Color = Color::new(24, 22, 44);
    /// Фон выделенного пункта меню.
    pub const HIGHLIGHT_BG: Color = Color::new(64, 52, 120);
}

// ============================================================================
//  Компоновка: Rect, Size
// ============================================================================

/// Прямоугольная область экрана в символах.
///
/// Координаты `(x, y)` — левый верхний угол, `w`/`h` — ширина и высота.
/// Используется для компоновки: виджеты получают свой `Rect` и рисуют только
/// внутри него.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Левый столбец области.
    pub x: usize,
    /// Верхняя строка области.
    pub y: usize,
    /// Ширина области в символах.
    pub w: usize,
    /// Высота области в строках.
    pub h: usize,
}

impl Rect {
    /// Создаёт прямоугольник.
    pub const fn new(x: usize, y: usize, w: usize, h: usize) -> Self {
        Rect { x, y, w, h }
    }

    /// Координата сразу за правым краем (`x + w`).
    pub const fn right(&self) -> usize {
        self.x + self.w
    }

    /// Координата сразу за нижним краем (`y + h`).
    pub const fn bottom(&self) -> usize {
        self.y + self.h
    }

    /// Пуста ли область (нулевая ширина или высота).
    pub const fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    /// Внутренняя область с отступами `pad` со всех сторон.
    ///
    /// Если область меньше `2 * pad`, результат будет пустым (ширина/высота 0).
    pub fn inner(&self, pad: usize) -> Rect {
        let dx = pad.min(self.w);
        let dy = pad.min(self.h);
        Rect {
            x: self.x + dx,
            y: self.y + dy,
            w: self.w.saturating_sub(dx * 2),
            h: self.h.saturating_sub(dy * 2),
        }
    }

    /// Центрирует прямоугольник размера `w x h` внутри `self`.
    ///
    /// Если запрошенный размер больше области — он обрезается по области.
    pub fn centered(&self, w: usize, h: usize) -> Rect {
        let w = w.min(self.w);
        let h = h.min(self.h);
        Rect {
            x: self.x + (self.w - w) / 2,
            y: self.y + (self.h - h) / 2,
            w,
            h,
        }
    }

    /// Проверяет, попадает ли точка `(x, y)` в область.
    pub fn contains(&self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// Делит область по вертикали (сверху вниз) согласно размерам `sizes`.
    ///
    /// Пример: `[Size::Fixed(1), Size::Fill, Size::Fixed(3)]` — строка
    /// заголовка, всё оставшееся место и три строки футера.
    pub fn split_v(&self, sizes: &[Size]) -> Vec<Rect> {
        let heights = split_sizes(self.h, sizes);
        let mut y = self.y;
        let mut out = Vec::with_capacity(sizes.len());
        for h in heights {
            out.push(Rect {
                x: self.x,
                y,
                w: self.w,
                h,
            });
            y += h;
        }
        out
    }

    /// Делит область по горизонтали (слева направо) согласно размерам `sizes`.
    pub fn split_h(&self, sizes: &[Size]) -> Vec<Rect> {
        let widths = split_sizes(self.w, sizes);
        let mut x = self.x;
        let mut out = Vec::with_capacity(sizes.len());
        for w in widths {
            out.push(Rect {
                x,
                y: self.y,
                w,
                h: self.h,
            });
            x += w;
        }
        out
    }
}

/// Размер доли в компоновке (`split_v` / `split_h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// Фиксированный размер в символах/строках.
    Fixed(usize),
    /// Забрать всё оставшееся место (делится поровну между всеми `Fill`).
    Fill,
    /// Процент от общего размера области (0..=100).
    Percent(u16),
}

/// Вычисляет размеры долей для `total` согласно `sizes`.
///
/// Сначала выделяются `Fixed` и `Percent` (если сумма превышает `total`,
/// доли урезаются по остатку), затем оставшееся место делится между `Fill`.
fn split_sizes(total: usize, sizes: &[Size]) -> Vec<usize> {
    let mut out = vec![0usize; sizes.len()];
    let mut used = 0usize;

    // Первый проход: фиксированные и процентные доли.
    for (i, s) in sizes.iter().enumerate() {
        let want = match *s {
            Size::Fixed(n) => n,
            Size::Percent(p) => total.saturating_mul(p.min(100) as usize) / 100,
            Size::Fill => 0,
        };
        let take = want.min(total.saturating_sub(used));
        out[i] = take;
        used += take;
    }

    // Второй проход: остаток делим между Fill поровну (последний получает
    // остаток от деления, чтобы сумма точно совпала с total).
    let fill_count = sizes.iter().filter(|s| matches!(s, Size::Fill)).count();
    if fill_count > 0 {
        let remaining = total.saturating_sub(used);
        let base = remaining / fill_count;
        let mut extra = remaining % fill_count;
        for (i, s) in sizes.iter().enumerate() {
            if matches!(s, Size::Fill) {
                out[i] = base + if extra > 0 { extra -= 1; 1 } else { 0 };
            }
        }
    }

    out
}

/// Выравнивание текста по горизонтали внутри области.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// По левому краю.
    Left,
    /// По центру.
    Center,
    /// По правому краю.
    Right,
}

// ============================================================================
//  Рамки и заливка
// ============================================================================

/// Стиль рамки (одинарные или двойные линии + цвета).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameStyle {
    /// Цвет линий и заголовка.
    pub fg: Option<Color>,
    /// Цвет фона клеток рамки (обычно `None`).
    pub bg: Option<Color>,
    /// Делать ли линии и заголовок полужирными.
    pub bold: bool,
    /// Использовать двойные линии (`╔═╗║╚╝`) вместо одинарных (`┌─┐│└┘`).
    pub double: bool,
}

impl FrameStyle {
    /// Одинарная рамка заданного цвета.
    pub const fn single(fg: Color) -> Self {
        FrameStyle {
            fg: Some(fg),
            bg: None,
            bold: false,
            double: false,
        }
    }

    /// Двойная рамка (полужирная) — «королевский» стиль для меню.
    pub const fn double(fg: Color) -> Self {
        FrameStyle {
            fg: Some(fg),
            bg: None,
            bold: true,
            double: true,
        }
    }

    /// Билдер: задаёт цвет фона клеток рамки.
    pub const fn with_bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Билдер: включает/выключает полужирное начертание.
    pub const fn bold(mut self, v: bool) -> Self {
        self.bold = v;
        self
    }
}

/// Рисует рамку по границе `rect` с необязательным заголовком в верхней линии.
///
/// Заголовок оформляется как `[ Заголовок ]` и центрируется по верхней
/// стороне. Если область слишком мала, рамка/заголовок просто не рисуются.
pub fn draw_frame(buf: &mut ScreenBuffer, rect: Rect, title: Option<&str>, style: FrameStyle) {
    if rect.w < 2 || rect.h < 2 {
        return;
    }
    let (tl, tr, bl, br, h, v) = if style.double {
        ('╔', '╗', '╚', '╝', '═', '║')
    } else {
        ('┌', '┐', '└', '┘', '─', '│')
    };
    let fg = style.fg;
    let bg = style.bg;
    let bold = style.bold;

    // Углы.
    buf.set_styled(rect.x, rect.y, tl, fg, bg, bold);
    buf.set_styled(rect.right() - 1, rect.y, tr, fg, bg, bold);
    buf.set_styled(rect.x, rect.bottom() - 1, bl, fg, bg, bold);
    buf.set_styled(rect.right() - 1, rect.bottom() - 1, br, fg, bg, bold);

    // Горизонтальные линии (верх и низ).
    for x in (rect.x + 1)..(rect.right() - 1) {
        buf.set_styled(x, rect.y, h, fg, bg, bold);
        buf.set_styled(x, rect.bottom() - 1, h, fg, bg, bold);
    }
    // Вертикальные линии (бока).
    for y in (rect.y + 1)..(rect.bottom() - 1) {
        buf.set_styled(rect.x, y, v, fg, bg, bold);
        buf.set_styled(rect.right() - 1, y, v, fg, bg, bold);
    }

    // Заголовок поверх верхней линии: `[ Заголовок ]` по центру.
    if let Some(title) = title {
        if rect.w >= 6 && !title.is_empty() {
            // Оставляем по углу с каждой стороны; текст должен влезть в
            // `rect.w - 2` клеток.
            let max_title = rect.w.saturating_sub(6);
            let trimmed: String = title.chars().take(max_title).collect();
            let text = format!("[ {} ]", trimmed);
            let tlen = text.chars().count();
            if tlen <= rect.w - 2 {
                let tx = rect.x + 1 + (rect.w - 2 - tlen) / 2;
                for (i, ch) in text.chars().enumerate() {
                    buf.set_styled(tx + i, rect.y, ch, fg, bg, bold);
                }
            }
        }
    }
}

/// Заливает область `rect` символом `ch` с заданными цветами.
pub fn fill_rect(
    buf: &mut ScreenBuffer,
    rect: Rect,
    ch: char,
    fg: Option<Color>,
    bg: Option<Color>,
    bold: bool,
) {
    buf.fill(rect.x, rect.y, rect.w, rect.h, ch, fg, bg, bold);
}

/// Очищает область `rect`: заполняет её пробелами с заданным фоном.
pub fn clear_rect(buf: &mut ScreenBuffer, rect: Rect, bg: Option<Color>) {
    fill_rect(buf, rect, ' ', None, bg, false);
}

// ============================================================================
//  Label — текстовый лейбл
// ============================================================================

/// Текстовый лейбл с выравниванием, цветом и фоном.
///
/// Рисуется в заданный [`Rect`]; текст автоматически обрезается по ширине
/// области, чтобы не вылезти за её пределы.
///
/// ```ignore
/// let title = Label::new("Золото: 3/6")
///     .fg(palette::GOLD)
///     .bold()
///     .align(Align::Center);
/// title.render(&mut buf, rect);
/// ```
#[derive(Clone, Debug)]
pub struct Label {
    /// Текст лейбла.
    pub text: String,
    /// Цвет текста.
    pub fg: Option<Color>,
    /// Цвет фона.
    pub bg: Option<Color>,
    /// Полужирное начертание.
    pub bold: bool,
    /// Выравнивание по горизонтали.
    pub align: Align,
}

impl Label {
    /// Создаёт лейбл с текстом (по умолчанию — левое выравнивание).
    pub fn new(text: impl Into<String>) -> Self {
        Label {
            text: text.into(),
            fg: None,
            bg: None,
            bold: false,
            align: Align::Left,
        }
    }

    /// Билдер: задаёт цвет текста.
    pub fn fg(mut self, c: Color) -> Self {
        self.fg = Some(c);
        self
    }

    /// Билдер: задаёт цвет фона.
    pub fn bg(mut self, c: Color) -> Self {
        self.bg = Some(c);
        self
    }

    /// Билдер: делает текст полужирным.
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Билдер: задаёт выравнивание.
    pub fn align(mut self, a: Align) -> Self {
        self.align = a;
        self
    }

    /// Рисует лейбл в область `rect` (одна строка — верхняя строка области).
    pub fn render(&self, buf: &mut ScreenBuffer, rect: Rect) {
        if rect.w == 0 || rect.h == 0 {
            return;
        }
        let len = self.text.chars().count();
        let x = match self.align {
            Align::Left => rect.x,
            Align::Center => rect.x + rect.w.saturating_sub(len) / 2,
            Align::Right => rect.x + rect.w.saturating_sub(len),
        };
        // Обрезаем текст по ширине области и по правому краю буфера.
        let max = rect.w.min(buf.width.saturating_sub(x));
        for (i, ch) in self.text.chars().take(max).enumerate() {
            buf.set_styled(x + i, rect.y, ch, self.fg, self.bg, self.bold);
        }
    }
}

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

        // Текст.
        for (i, line) in self.lines.iter().enumerate() {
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
    pub fn render_centered(&self, buf: &mut ScreenBuffer, area: Rect) {
        let (w, h) = self.desired_size();
        let r = area.centered(w, h);
        self.render(buf, r);
    }
}

// ============================================================================
//  ProgressBar — полоса прогресса
// ============================================================================

/// Полоса прогресса в стиле ретро-RPG: `[██████░░░░] 6/10`.
///
/// Используется для здоровья, опыта, прогресса сбора золота и т.п.
#[derive(Clone, Debug)]
pub struct ProgressBar {
    /// Текущее значение.
    pub value: i32,
    /// Максимальное значение (0 трактуется как 1, чтобы не делить на ноль).
    pub max: i32,
    /// Цвет заполненной части.
    pub fg: Color,
    /// Цвет пустой части.
    pub empty_fg: Color,
    /// Цвет фона полосы.
    pub bg: Option<Color>,
    /// Показывать ли числовое значение справа (` 6/10`).
    pub show_numbers: bool,
}

impl ProgressBar {
    /// Создаёт полосу прогресса с цветами по умолчанию (мох / камень).
    pub fn new(value: i32, max: i32) -> Self {
        ProgressBar {
            value,
            max,
            fg: palette::MOSS,
            empty_fg: palette::STONE,
            bg: None,
            show_numbers: true,
        }
    }

    /// Билдер: задаёт цвет заполнения.
    pub fn fg(mut self, c: Color) -> Self {
        self.fg = c;
        self
    }

    /// Билдер: задаёт цвет пустой части.
    pub fn empty_fg(mut self, c: Color) -> Self {
        self.empty_fg = c;
        self
    }

    /// Билдер: задаёт цвет фона.
    pub fn bg(mut self, c: Color) -> Self {
        self.bg = Some(c);
        self
    }

    /// Билдер: включает/выключает показ чисел.
    pub fn show_numbers(mut self, v: bool) -> Self {
        self.show_numbers = v;
        self
    }

    /// Рисует полосу прогресса в верхней строке области `rect`.
    pub fn render(&self, buf: &mut ScreenBuffer, rect: Rect) {
        if rect.w < 3 || rect.h == 0 {
            return;
        }
        let max = self.max.max(1);
        let value = self.value.clamp(0, max);

        // Числа справа, если включены и на них хватает места.
        let num = if self.show_numbers {
            format!(" {}/{}", value, max)
        } else {
            String::new()
        };
        let num_w = num.chars().count();
        let bar_w = if rect.w > num_w + 3 {
            rect.w - num_w
        } else {
            rect.w
        };
        if bar_w < 3 {
            return;
        }

        let inner_w = bar_w - 2;
        let filled = ((value as f32 / max as f32) * inner_w as f32).round() as usize;
        let filled = filled.min(inner_w);

        // Скобки.
        buf.set_styled(rect.x, rect.y, '[', Some(self.fg), self.bg, true);
        // Заполненная и пустая части.
        for i in 0..inner_w {
            let (ch, fg) = if i < filled {
                ('█', self.fg)
            } else {
                ('░', self.empty_fg)
            };
            buf.set_styled(rect.x + 1 + i, rect.y, ch, Some(fg), self.bg, false);
        }
        buf.set_styled(rect.x + bar_w - 1, rect.y, ']', Some(self.fg), self.bg, true);

        // Числовое значение.
        if self.show_numbers && !num.is_empty() {
            let nx = rect.x + bar_w;
            for (i, ch) in num.chars().enumerate() {
                buf.set_styled(nx + i, rect.y, ch, Some(palette::PARCHMENT), self.bg, false);
            }
        }
    }
}

// ============================================================================
//  KeyHints — подсказки по клавишам
// ============================================================================

/// Строка подсказок по управлению: `[↑↓] выбор  [Enter] ок  [Esc] назад`.
///
/// Удобно вешать внизу экрана или окна.
#[derive(Clone, Debug, Default)]
pub struct KeyHints {
    /// Пары «клавиша → действие».
    pub pairs: Vec<(String, String)>,
}

impl KeyHints {
    /// Создаёт пустой набор подсказок.
    pub fn new() -> Self {
        KeyHints { pairs: Vec::new() }
    }

    /// Билдер: добавляет подсказку «клавиша — действие».
    pub fn add(mut self, key: impl Into<String>, action: impl Into<String>) -> Self {
        self.pairs.push((key.into(), action.into()));
        self
    }

    /// Рисует подсказки в верхней строке области `rect`.
    ///
    /// Клавиши выделяются золотым полужирным, действия — цветом пергамента.
    pub fn render(&self, buf: &mut ScreenBuffer, rect: Rect) {
        if rect.is_empty() {
            return;
        }
        let end = rect.right().min(buf.width);
        let mut x = rect.x;

        for (i, (key, action)) in self.pairs.iter().enumerate() {
            // Разделитель между подсказками.
            if i > 0 {
                for _ in 0..2 {
                    if x >= end {
                        return;
                    }
                    buf.set_styled(x, rect.y, ' ', None, None, false);
                    x += 1;
                }
            }
            // Клавиша в скобках: `[Enter]`.
            for ch in format!("[{}]", key).chars() {
                if x >= end {
                    return;
                }
                buf.set_styled(x, rect.y, ch, Some(palette::GOLD), None, true);
                x += 1;
            }
            // Пробел после клавиши.
            if x >= end {
                return;
            }
            buf.set_styled(x, rect.y, ' ', None, None, false);
            x += 1;
            // Действие.
            for ch in action.chars() {
                if x >= end {
                    return;
                }
                buf.set_styled(x, rect.y, ch, Some(palette::PARCHMENT), None, false);
                x += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_fill_and_fixed() {
        let r = Rect::new(0, 0, 10, 10);
        let parts = r.split_v(&[Size::Fixed(2), Size::Fill, Size::Fixed(3)]);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], Rect::new(0, 0, 10, 2));
        assert_eq!(parts[1], Rect::new(0, 2, 10, 5));
        assert_eq!(parts[2], Rect::new(0, 7, 10, 3));
    }

    #[test]
    fn split_horizontal_percent() {
        let r = Rect::new(0, 0, 10, 4);
        let parts = r.split_h(&[Size::Percent(50), Size::Fill]);
        assert_eq!(parts[0].w, 5);
        assert_eq!(parts[1].w, 5);
    }

    #[test]
    fn centered_rect() {
        let area = Rect::new(0, 0, 20, 10);
        let c = area.centered(10, 4);
        assert_eq!(c, Rect::new(5, 3, 10, 4));
    }

    #[test]
    fn frame_draws_corners_and_title() {
        let mut buf = ScreenBuffer::new(12, 5);
        let r = Rect::new(0, 0, 12, 5);
        draw_frame(&mut buf, r, Some("Меню"), FrameStyle::double(palette::GOLD));
        assert_eq!(buf.cell(0, 0).ch, '╔');
        assert_eq!(buf.cell(11, 0).ch, '╗');
        assert_eq!(buf.cell(0, 4).ch, '╚');
        assert_eq!(buf.cell(11, 4).ch, '╝');
        let top: String = (0..12).map(|x| buf.cell(x, 0).ch).collect();
        assert!(top.contains("Меню"), "title missing: {}", top);
    }

    #[test]
    fn menu_navigation_skips_disabled() {
        let mut menu = Menu::new("Тест")
            .item("Первый")
            .item_disabled("Второй")
            .item("Третий");
        assert_eq!(menu.selected, 0);
        assert_eq!(menu.handle_input(Input::Down), MenuResult::None);
        assert_eq!(menu.selected, 2);
        assert_eq!(menu.handle_input(Input::Confirm), MenuResult::Selected(2));
    }

    #[test]
    fn menu_digit_hotkey() {
        let mut menu = Menu::new("Тест").item("A").item("B").item("C");
        assert_eq!(menu.handle_input(Input::Char('2')), MenuResult::Selected(1));
    }

    #[test]
    fn menu_cancel() {
        let mut menu = Menu::new("Тест").item("A");
        assert_eq!(menu.handle_input(Input::Back), MenuResult::Cancelled);
    }

    #[test]
    fn label_centers_text() {
        let mut buf = ScreenBuffer::new(9, 1);
        Label::new("abc")
            .align(Align::Center)
            .render(&mut buf, Rect::new(0, 0, 9, 1));
        assert_eq!(buf.cell(3, 0).ch, 'a');
        assert_eq!(buf.cell(5, 0).ch, 'c');
    }

    #[test]
    fn progress_bar_fills() {
        let mut buf = ScreenBuffer::new(14, 1);
        ProgressBar::new(5, 10).render(&mut buf, Rect::new(0, 0, 14, 1));
        let line: String = (0..14).map(|x| buf.cell(x, 0).ch).collect();
        assert!(line.contains('█'), "no filled part: {}", line);
        assert!(line.contains('░'), "no empty part: {}", line);
        assert!(line.contains("5/10"), "no numbers: {}", line);
    }

    #[test]
    fn dialog_buttons() {
        let mut d = Dialog::new("Вопрос")
            .line("Что делать?")
            .button("Да")
            .button("Нет");
        assert_eq!(d.handle_input(Input::Right), DialogResult::None);
        assert_eq!(d.handle_input(Input::Confirm), DialogResult::Button(1));
    }

    #[test]
    fn menu_renders_with_frame() {
        let mut buf = ScreenBuffer::new(24, 9);
        let menu = Menu::new("Пауза").items(["Продолжить", "Выход"]);
        menu.render_centered(&mut buf, Rect::new(0, 0, 24, 9));
        // Должны появиться символы рамки и выбранный пункт с курсором.
        let all: String = (0..24 * 9).map(|i| buf.cell(i % 24, i / 24).ch).collect();
        assert!(all.contains('╔'), "no frame in:\n{}", all);
        assert!(all.contains("Продолжить"), "no item in:\n{}", all);
    }
}