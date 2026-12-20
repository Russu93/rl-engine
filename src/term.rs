//! Рендер в терминал и обработка ввода.
//!
//! Слой разделён на две части:
//!
//!   * **Рендер** написан вручную через ANSI-escape-коды (truecolor RGB для
//!     символа и фона). Это даёт полный контроль над цветами и делает
//!     отрисовку тестируемой без настоящего терминала (функция
//!     [`buffer_to_ansi`](crate::term::buffer_to_ansi)).
//!
//!   * **Ввод** использует крейт `crossterm`: он переводит терминал в raw-режим
//!     и читает нажатия клавиш.

use crate::tile::Color;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size as crossterm_size};
use std::fmt::Write as _;
use std::io::{stdout, Write};

/// Высокоуровневое игровое действие, декодированное из нажатия клавиши.
///
/// Игровой цикл и UI-виджеты работают именно с этими действиями, а не с
/// конкретными клавишами — так проще добавлять новые раскладки и схемы
/// управления.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Движение вверх / предыдущий пункт.
    Up,
    /// Движение вниз / следующий пункт.
    Down,
    /// Движение влево / предыдущая кнопка.
    Left,
    /// Движение вправо / следующая кнопка.
    Right,
    /// Пропустить ход (передать ход монстрам).
    Wait,
    /// Выйти из игры (клавиша `q` или `Ctrl-C`).
    Quit,
    /// Подтвердить выбор (`Enter` или пробел).
    Confirm,
    /// Назад / отмена (`Esc` или `Backspace`).
    Back,
    /// Терминал изменил размер: нужно перерисовать кадр под новую геометрию.
    ///
    /// Ход при этом не тратится — действие чисто служебное.
    Resize,
    /// Любой другой печатный символ (для хоткеев и буквенных команд).
    Char(char),
}

/// Одна отрисованная клетка экрана.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Символ в этой клетке.
    pub ch: char,
    /// Цвет символа; `None` — использовать цвет по умолчанию.
    pub fg: Option<Color>,
    /// Цвет фона клетки; `None` — прозрачный (фон терминала).
    pub bg: Option<Color>,
    /// Выделять ли символ полужирным.
    pub bold: bool,
}

impl Cell {
    /// Пустая клетка: пробел без цвета и начертания.
    pub const fn empty() -> Cell {
        Cell {
            ch: ' ',
            fg: None,
            bg: None,
            bold: false,
        }
    }
}

/// Символьная сетка, которая рисуется в терминал.
///
/// Это двойная буферизация: игра сначала заполняет буфер, потом он целиком
/// сериализуется в ANSI-строку и отправляется в терминал одним куском.
pub struct ScreenBuffer {
    /// Ширина буфера в символах.
    pub width: usize,
    /// Высота буфера в строках.
    pub height: usize,
    /// Ячейки, хранятся построчно (row-major), длина `width * height`.
    cells: Vec<Cell>,
}

impl ScreenBuffer {
    /// Создаёт пустой буфер заданного размера.
    pub fn new(width: usize, height: usize) -> Self {
        ScreenBuffer {
            width,
            height,
            cells: vec![Cell::empty(); width * height],
        }
    }

    /// Полностью очищает буфер (все клетки становятся пустыми).
    pub fn clear(&mut self) {
        for c in self.cells.iter_mut() {
            *c = Cell::empty();
        }
    }

    /// Ставит символ `ch` в клетку `(x, y)` с цветом символа и начертанием.
    ///
    /// Фон клетки сбрасывается (становится прозрачным). Запись вне границ
    /// буфера молча игнорируется.
    #[inline]
    pub fn set(&mut self, x: usize, y: usize, ch: char, fg: Option<Color>, bold: bool) {
        self.set_styled(x, y, ch, fg, None, bold);
    }

    /// Ставит символ `ch` в клетку `(x, y)` с цветом символа, цветом фона и
    /// начертанием.
    ///
    /// Запись вне границ буфера молча игнорируется.
    #[inline]
    pub fn set_styled(
        &mut self,
        x: usize,
        y: usize,
        ch: char,
        fg: Option<Color>,
        bg: Option<Color>,
        bold: bool,
    ) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = Cell { ch, fg, bg, bold };
        }
    }

    /// Печатает строку `s`, начиная с клетки `(x, y)`, обрезая по границам.
    ///
    /// Фон клеток сбрасывается.
    pub fn print(&mut self, x: usize, y: usize, s: &str, fg: Option<Color>, bold: bool) {
        self.print_styled(x, y, s, fg, None, bold);
    }

    /// Печатает строку `s` с цветом фона, начиная с клетки `(x, y)`.
    pub fn print_styled(
        &mut self,
        x: usize,
        y: usize,
        s: &str,
        fg: Option<Color>,
        bg: Option<Color>,
        bold: bool,
    ) {
        for (i, ch) in s.chars().enumerate() {
            self.set_styled(x + i, y, ch, fg, bg, bold);
        }
    }

    /// Заливает прямоугольную область `(x, y, w, h)` символом `ch`.
    ///
    /// Область автоматически обрезается по границам буфера.
    pub fn fill(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        ch: char,
        fg: Option<Color>,
        bg: Option<Color>,
        bold: bool,
    ) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        for yy in y..y_end {
            for xx in x..x_end {
                self.set_styled(xx, yy, ch, fg, bg, bold);
            }
        }
    }

    /// Копирует содержимое другого буфера `src` в позицию `(x, y)`.
    ///
    /// Используется, чтобы наложить игровой кадр на общий экран приложения и
    /// затем рисовать поверх него меню. Выход за границы обрезается.
    pub fn blit(&mut self, src: &ScreenBuffer, x: usize, y: usize) {
        for sy in 0..src.height {
            for sx in 0..src.width {
                let dx = x + sx;
                let dy = y + sy;
                if dx < self.width && dy < self.height {
                    self.cells[dy * self.width + dx] = src.cells[sy * src.width + sx];
                }
            }
        }
    }

    /// Читает клетку `(x, y)`. Паника, если координаты вне границ.
    pub fn cell(&self, x: usize, y: usize) -> Cell {
        self.cells[y * self.width + x]
    }
}

/// Сериализует буфер экрана в ANSI-escape-последовательности.
///
/// Функция экспортируется наружу, чтобы её можно было юнит-тестировать без
/// настоящего терминала: достаточно проверить наличие нужных escape-кодов
/// в возвращённой строке.
pub fn buffer_to_ansi(buf: &ScreenBuffer) -> String {
    // Оценка ёмкости: ~6 байт на клетку + запас.
    let mut s = String::with_capacity(buf.width * buf.height * 6 + 16);
    s.push_str("\x1b[H"); // вернуть курсор в левый верхний угол
    for y in 0..buf.height {
        if y > 0 {
            s.push_str("\r\n"); // перевод строки с возвратом каретки
        }
        // Запоминаем текущее состояние, чтобы не дублировать escape-коды.
        let mut cur_fg: Option<Color> = Some(Color::new(255, 255, 255));
        let mut cur_bg: Option<Color> = None;
        let mut cur_bold = false;
        for x in 0..buf.width {
            let c = buf.cell(x, y);
            // Меняем цвет символа только если он отличается от текущего.
            if c.fg != cur_fg {
                match c.fg {
                    Some(col) => {
                        // Truecolor: ESC[38;2;<r>;<g>;<b>m
                        let _ = write!(s, "\x1b[38;2;{};{};{}m", col.r, col.g, col.b);
                    }
                    // Сброс только цвета символа (не трогаем фон).
                    None => s.push_str("\x1b[39m"),
                }
                cur_fg = c.fg;
            }
            // Меняем цвет фона только если он отличается от текущего.
            if c.bg != cur_bg {
                match c.bg {
                    Some(col) => {
                        // Truecolor-фон: ESC[48;2;<r>;<g>;<b>m
                        let _ = write!(s, "\x1b[48;2;{};{};{}m", col.r, col.g, col.b);
                    }
                    // Сброс фона на фон терминала по умолчанию.
                    None => s.push_str("\x1b[49m"),
                }
                cur_bg = c.bg;
            }
            // Меняем начертание только при изменении.
            if c.bold != cur_bold {
                s.push_str(if c.bold { "\x1b[1m" } else { "\x1b[22m" });
                cur_bold = c.bold;
            }
            s.push(c.ch);
        }
    }
    s.push_str("\x1b[0m"); // сброс всех атрибутов в конце
    s
}

/// Владеет raw-режимом терминала на время игры.
///
/// При создании ещё не захватывает терминал — это делает [`enter`](Terminal::enter).
/// При уничтожении ([`Drop`](Drop::drop)) автоматически восстанавливает
/// исходное состояние, даже если игра завершилась паникой.
pub struct Terminal {
    /// Захвачен ли уже терминал (защита от двойного входа).
    entered: bool,
    /// Размер `(cols, rows)` последнего нарисованного кадра.
    ///
    /// Нужен, чтобы при изменении размера окна затереть символы, оставшиеся
    /// от предыдущего кадра.
    last_size: Option<(usize, usize)>,
}

impl Terminal {
    /// Создаёт «пустой» терминал (ещё не захватывает TTY).
    pub fn new() -> Self {
        Terminal {
            entered: false,
            last_size: None,
        }
    }

    /// Текущий размер терминала в символах `(cols, rows)`.
    ///
    /// Возвращает `None`, если размер неизвестен (stdout не TTY) — вызывающий
    /// код подставляет свой запасной размер.
    pub fn size(&self) -> Option<(usize, usize)> {
        terminal_size()
    }

    /// Переводит терминал в raw-режим и переключается на альтернативный экран.
    ///
    /// Raw-режим нужен, чтобы crossterm читал одиночные нажатия клавиш без
    /// ожидания Enter. Альтернативный экран (`?1049h`) прячет содержимое
    /// основного экрана, чтобы после выхода из игры оно не пропало.
    pub fn enter(&mut self) -> std::io::Result<()> {
        if self.entered {
            return Ok(());
        }
        enable_raw_mode()?;
        let mut out = stdout();
        // Альтернативный экран + спрятать курсор + очистить экран.
        out.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J")?;
        out.flush()?;
        self.entered = true;
        Ok(())
    }

    /// Восстанавливает обычный режим терминала и возвращается на основной экран.
    ///
    /// Безопасно вызывать многократно и при уже восстановленном состоянии.
    pub fn leave(&mut self) {
        if !self.entered {
            return;
        }
        let _ = disable_raw_mode();
        let mut out = stdout();
        // Показать курсор + выйти с альтернативного экрана + очистить.
        let _ = out.write_all(b"\x1b[?25h\x1b[?1049l\x1b[2J");
        let _ = out.flush();
        self.entered = false;
    }

    /// Отрисовывает буфер экрана в терминал.
    ///
    /// Если размер кадра изменился по сравнению с предыдущим (окно
    /// перерисовали), экран сначала полностью очищается — иначе от старого,
    /// более широкого кадра остаются «хвосты» символов.
    pub fn draw(&mut self, buf: &ScreenBuffer) -> std::io::Result<()> {
        let size = (buf.width, buf.height);
        let mut out = stdout();
        if self.last_size != Some(size) {
            // Смена геометрии: затираем экран целиком, чтобы не осталось
            // символов от прежнего кадра.
            out.write_all(b"\x1b[2J")?;
            self.last_size = Some(size);
        }
        out.write_all(buffer_to_ansi(buf).as_bytes())?;
        out.flush()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // Гарантируем восстановление терминала при любом исходе.
        self.leave();
    }
}

/// Размер терминала в символах: `(cols, rows)`.
///
/// Возвращает `None`, если размер неизвестен — например, когда stdout не
/// является TTY (запуск из пайпа или тесты). Вызывающий код должен подставить
/// свой запасной размер.
pub fn terminal_size() -> Option<(usize, usize)> {
    crossterm_size()
        .ok()
        .map(|(cols, rows)| (cols as usize, rows as usize))
        .filter(|(cols, rows)| *cols > 0 && *rows > 0)
}

/// Блокирующе читает нажатие клавиши и декодирует его в [`Input`].
///
/// Цикл повторяется, пока не будет получено значимое действие. Изменение
/// размера окна возвращается как [`Input::Resize`], чтобы игровой цикл
/// перерисовал кадр под новую геометрию; клавиши, не сопоставленные с
/// действием, игнорируются.
pub fn read_key() -> Input {
    loop {
        match event::read() {
            Ok(Event::Key(k)) => {
                if let Some(input) = decode_key(&k) {
                    return input;
                }
            }
            // Изменение размера окна — сигнал перерисовать кадр.
            Ok(Event::Resize(_, _)) => return Input::Resize,
            Err(_) => return Input::Quit, // ошибка ввода = выход
            _ => {}
        }
    }
}

/// Декодирует нажатие клавиши в игровое действие.
///
/// Возвращает `None`, если клавиша не сопоставлена ни с одним действием
/// (тогда она просто игнорируется).
fn decode_key(k: &KeyEvent) -> Option<Input> {
    // Ctrl+C всегда завершает игру, независимо от остального маппинга.
    if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
        return Some(Input::Quit);
    }
    match k.code {
        // Стрелки или vim-раскладка hjkl.
        KeyCode::Up | KeyCode::Char('k') => Some(Input::Up),
        KeyCode::Down | KeyCode::Char('j') => Some(Input::Down),
        KeyCode::Left | KeyCode::Char('h') => Some(Input::Left),
        KeyCode::Right | KeyCode::Char('l') => Some(Input::Right),
        // Точка или цифра 5 — пропуск хода.
        KeyCode::Char('.') | KeyCode::Char('5') => Some(Input::Wait),
        // Выход по q.
        KeyCode::Char('q') => Some(Input::Quit),
        // Esc или Backspace — «назад» (в игре трактуется как пауза/выход).
        KeyCode::Esc | KeyCode::Backspace => Some(Input::Back),
        // Enter или пробел — подтверждение выбора.
        KeyCode::Enter | KeyCode::Char(' ') => Some(Input::Confirm),
        // Любой другой печатный символ — для хоткеев и буквенных команд.
        KeyCode::Char(c) => Some(Input::Char(c)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_truecolor() {
        // Собираем мини-буфер: окрашенный жирный символ и обычный пробел.
        let mut buf = ScreenBuffer::new(2, 1);
        buf.set(0, 0, '@', Some(Color::new(10, 20, 30)), true);
        buf.set(1, 0, '.', None, false);
        let ansi = buffer_to_ansi(&buf);
        // Проверяем, что truecolor-код цвета и bold-атрибут присутствуют.
        assert!(ansi.contains("\x1b[38;2;10;20;30m"), "missing fg color");
        assert!(ansi.contains("\x1b[1m"), "missing bold");
        assert!(ansi.contains('@') && ansi.contains('.'));
    }

    #[test]
    fn renders_background_color() {
        // Клетка с фоном должна давать truecolor-код фона (48;2;...).
        let mut buf = ScreenBuffer::new(1, 1);
        buf.set_styled(0, 0, ' ', None, Some(Color::new(1, 2, 3)), false);
        let ansi = buffer_to_ansi(&buf);
        assert!(ansi.contains("\x1b[48;2;1;2;3m"), "missing bg color");
    }

    #[test]
    fn blit_copies_cells() {
        // Копируем маленький буфер в большой и проверяем содержимое.
        let mut src = ScreenBuffer::new(2, 1);
        src.set(0, 0, 'A', Some(Color::new(1, 2, 3)), false);
        src.set(1, 0, 'B', None, false);
        let mut dst = ScreenBuffer::new(4, 2);
        dst.blit(&src, 1, 1);
        assert_eq!(dst.cell(1, 1).ch, 'A');
        assert_eq!(dst.cell(2, 1).ch, 'B');
        assert_eq!(dst.cell(0, 0).ch, ' ');
    }

    #[test]
    fn fill_paints_area() {
        // Заливка должна красить только заданную область.
        let mut buf = ScreenBuffer::new(3, 2);
        buf.fill(1, 0, 2, 1, '#', Some(Color::new(9, 9, 9)), None, false);
        assert_eq!(buf.cell(0, 0).ch, ' ');
        assert_eq!(buf.cell(1, 0).ch, '#');
        assert_eq!(buf.cell(2, 0).ch, '#');
        assert_eq!(buf.cell(1, 1).ch, ' ');
    }
}