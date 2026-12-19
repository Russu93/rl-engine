//! Рамки и заливка: [`FrameStyle`], [`draw_frame`], [`fill_rect`], [`clear_rect`].

use crate::term::ScreenBuffer;
use crate::tile::Color;
use crate::ui::Rect;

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
