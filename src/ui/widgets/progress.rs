//! [`ProgressBar`] — полоса прогресса ретро-RPG.

use crate::term::ScreenBuffer;
use crate::tile::Color;
use crate::ui::palette;

use crate::ui::Rect;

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
