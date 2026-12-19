//! Определения тайлов: символ, цвет и флаги поведения клетки.
//!
//! Тайл (`TileDef`) — это «кирпичик» подземелья: пол, стена, вода и т.п.
//! Он описывает, как клетка выглядит (какой символ и каким цветом рисовать)
//! и как ведёт себя (можно ли по ней ходить, пропускает ли она свет для обзора).

/// Цвет в формате RGB, используемый при отрисовке.
///
/// Хранится как три байта, чтобы его можно было было дёшево копировать
/// и сериализовать в бинарный pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    /// Красный канал (0..=255).
    pub r: u8,
    /// Зелёный канал (0..=255).
    pub g: u8,
    /// Синий канал (0..=255).
    pub b: u8,
}

impl Color {
    /// Создаёт цвет из трёх каналов.
    ///
    /// `const`, чтобы цветовые константы можно было создавать на этапе
    /// компиляции.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }

    /// Затемняет цвет на множитель `factor` (0.0 — чёрный, 1.0 — исходный).
    ///
    /// Используется для отрисовки уже исследованных, но сейчас не видимых
    /// клеток: они показываются приглушёнными, чтобы игрок помнил об уже
    /// пройденных местах, но не видел деталей.
    pub const fn dim(self, factor: f32) -> Color {
        Color {
            r: (self.r as f32 * factor) as u8,
            g: (self.g as f32 * factor) as u8,
            b: (self.b as f32 * factor) as u8,
        }
    }
}

/// Разбирает именованный цвет из `.rgl` в [`Color`].
///
/// Принимает регистронезависимое имя цвета (`"red"`, `"RED"`, `"Dark_Grey"` и
/// т.п.). Возвращает `None`, если имя неизвестно — тогда парсер сообщит об
/// ошибке. Список имён описан в README.
pub fn color_by_name(name: &str) -> Option<Color> {
    Some(match name.to_ascii_lowercase().as_str() {
        "black" => Color::new(0, 0, 0),
        "white" => Color::new(235, 235, 235),
        "red" => Color::new(235, 90, 90),
        "green" => Color::new(95, 215, 95),
        "blue" => Color::new(95, 135, 235),
        "yellow" => Color::new(235, 235, 95),
        "cyan" => Color::new(95, 225, 225),
        "magenta" => Color::new(225, 95, 225),
        "gold" => Color::new(255, 200, 60),
        "orange" => Color::new(240, 150, 60),
        "brown" => Color::new(170, 110, 70),
        "gray" | "grey" => Color::new(150, 150, 150),
        "dark_gray" | "darkgrey" => Color::new(105, 105, 105),
        "light_gray" | "lightgrey" => Color::new(190, 190, 190),
        _ => return None,
    })
}

/// Поверхность клетки: от неё зависит звук шага игрока.
///
/// Тайл хранит поверхность отдельно от проходимости и прозрачности:
/// по воде можно ходить, но звук шага будет «мокрым», а по мху — тихим.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Surface {
    /// Камень, плитка, земля — обычный звук шага (по умолчанию).
    #[default]
    Stone,
    /// Мягкая поверхность (мох, песок, трава) — приглушённый шаг.
    Soft,
    /// Вода, грязь, лава — «мокрый»/чавкающий шаг.
    Wet,
}

impl Surface {
    /// Читаемое имя поверхности (используется в `.rgl` и в pack).
    pub fn name(self) -> &'static str {
        match self {
            Surface::Stone => "stone",
            Surface::Soft => "soft",
            Surface::Wet => "wet",
        }
    }

    /// Разбирает имя поверхности из `.rgl`.
    pub fn by_name(name: &str) -> Option<Surface> {
        Some(match name.to_ascii_lowercase().as_str() {
            "stone" => Surface::Stone,
            "soft" => Surface::Soft,
            "wet" => Surface::Wet,
            _ => return None,
        })
    }
}

/// Тип клетки: как она выглядит и как себя ведёт.
///
/// Все тайлы игры хранятся в плоском массиве `GameDef.tiles`; на карту
/// ссылаются по числовому индексу (id тайла).
#[derive(Clone, Debug)]
pub struct TileDef {
    /// Символ, который рисуется для этой клетки (например, `#` или `.`).
    pub symbol: char,
    /// Цвет символа (foreground).
    pub color: Color,
    /// Можно ли по этой клетке ходить/стоять на ней.
    ///
    /// `false` — сплошная преграда (стена, пропасть).
    pub walkable: bool,
    /// Проходит ли через эту клетка линия обзора (свет).
    ///
    /// `false` — непрозрачная клетка (стена), за ней видно только её саму.
    pub transparent: bool,
    /// Поверхность клетки (камень/мягкая/влажная) — звук шага по ней.
    pub surface: Surface,
    /// Читаемое имя тайла (используется в сообщениях и в парсере `.rgl`).
    pub name: String,
}

impl TileDef {
    /// Создаёт тайл с указанными символом, цветом и именем.
    ///
    /// По умолчанию тайл проходим, прозрачен и с каменной поверхностью.
    /// Флаги можно менять билдерами [`walkable`](TileDef::walkable),
    /// [`transparent`](TileDef::transparent) и
    /// [`surface`](TileDef::surface).
    pub fn new(symbol: char, color: Color, name: &str) -> Self {
        TileDef {
            symbol,
            color,
            walkable: true,
            transparent: true,
            surface: Surface::default(),
            name: name.to_string(),
        }
    }

    /// Билдер: задаёт проходимость клетки. Возвращает изменённую копию.
    pub fn walkable(mut self, v: bool) -> Self {
        self.walkable = v;
        self
    }

    /// Билдер: задаёт прозрачность клетки для обзора. Возвращает копию.
    pub fn transparent(mut self, v: bool) -> Self {
        self.transparent = v;
        self
    }

    /// Билдер: задаёт поверхность клетки (звук шага). Возвращает копию.
    pub fn surface(mut self, v: Surface) -> Self {
        self.surface = v;
        self
    }
}