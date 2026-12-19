//! [`KeyHints`] — строка подсказок по клавишам.

use crate::term::ScreenBuffer;
use crate::tile::Color;
use crate::ui::palette;

use crate::ui::Rect;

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
    /// Цвет клавиш (по умолчанию — [`palette::GOLD`]).
    pub key_fg: Option<Color>,
    /// Цвет действий (по умолчанию — [`palette::PARCHMENT`]).
    pub text_fg: Option<Color>,
}

impl KeyHints {
    /// Создаёт пустой набор подсказок.
    pub fn new() -> Self {
        KeyHints {
            pairs: Vec::new(),
            key_fg: None,
            text_fg: None,
        }
    }

    /// Билдер: добавляет подсказку «клавиша — действие».
    pub fn add(mut self, key: impl Into<String>, action: impl Into<String>) -> Self {
        self.pairs.push((key.into(), action.into()));
        self
    }

    /// Билдер: задаёт цвета (клавиши, действия) — для цветовых тем.
    pub fn colors(mut self, key: Color, text: Color) -> Self {
        self.key_fg = Some(key);
        self.text_fg = Some(text);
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
                buf.set_styled(x, rect.y, ch, Some(self.key_fg.unwrap_or(palette::GOLD)), None, true);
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
                buf.set_styled(x, rect.y, ch, Some(self.text_fg.unwrap_or(palette::PARCHMENT)), None, false);
                x += 1;
            }
        }
    }
}
