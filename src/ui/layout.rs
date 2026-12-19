//! Компоновка: прямоугольные области [`Rect`], доли [`Size`] и [`Align`].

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
