//! [`Label`] — текстовая метка с выравниванием и цветами.

use crate::term::ScreenBuffer;
use crate::tile::Color;
use crate::ui::{Align, Rect};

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
