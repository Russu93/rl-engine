//! Цветовая тема интерфейса: палитра по умолчанию и пресеты тем.
//!
//! [`palette`] — ретро-RPG цвета, которые виджеты используют по умолчанию.
//! [`Theme`] — именованный набор цветов (ночь/день/инферно), задаётся
//! директивой `theme` в `.rgl` и окрашивает экран игры, меню и диалоги.

use crate::tile::Color;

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

/// Цветовая тема интерфейса: палитра экрана игры, меню и диалогов.
///
/// Задаётся директивой `theme <имя>` в `.rgl`. Встроенные пресеты:
/// `night` (по умолчанию, совпадает с [`palette`]), `day` (светлый
/// пергамент) и `inferno` (тёмно-багровая).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Имя темы (используется в `.rgl` и в `.rlpack`).
    pub name: &'static str,
    /// Фон всего экрана.
    pub night: Color,
    /// Фон панелей и окон.
    pub panel_bg: Color,
    /// Фон выделенного пункта меню.
    pub highlight_bg: Color,
    /// Золото — заголовки, курсоры, акценты.
    pub gold: Color,
    /// Пергамент — основной текст.
    pub parchment: Color,
    /// Камень — неактивные элементы и подсказки.
    pub stone: Color,
    /// Кровь — опасность, поражение.
    pub blood: Color,
    /// Мох — здоровье, успех.
    pub moss: Color,
    /// Мана — магия, информация.
    pub mana: Color,
}

impl Theme {
    /// Имена всех встроенных тем (в порядке пресетов).
    pub const NAMES: [&'static str; 3] = ["night", "day", "inferno"];

    /// Ночная тема (по умолчанию) — цвета [`palette`].
    pub const fn night() -> Theme {
        Theme {
            name: "night",
            night: palette::NIGHT,
            panel_bg: palette::PANEL_BG,
            highlight_bg: palette::HIGHLIGHT_BG,
            gold: palette::GOLD,
            parchment: palette::PARCHMENT,
            stone: palette::STONE,
            blood: palette::BLOOD,
            moss: palette::MOSS,
            mana: palette::MANA,
        }
    }

    /// Дневная тема — светлый пергаментный фон, тёмные «чернила».
    pub const fn day() -> Theme {
        Theme {
            name: "day",
            night: Color::new(232, 224, 196),
            panel_bg: Color::new(214, 204, 170),
            highlight_bg: Color::new(176, 156, 108),
            gold: Color::new(150, 104, 16),
            parchment: Color::new(48, 40, 32),
            stone: Color::new(112, 104, 92),
            blood: Color::new(168, 36, 36),
            moss: Color::new(48, 118, 48),
            mana: Color::new(44, 84, 160),
        }
    }

    /// Тема «Инферно» — тёмно-багровый фон, огненные акценты.
    pub const fn inferno() -> Theme {
        Theme {
            name: "inferno",
            night: Color::new(20, 8, 8),
            panel_bg: Color::new(44, 18, 16),
            highlight_bg: Color::new(120, 44, 28),
            gold: Color::new(255, 150, 60),
            parchment: Color::new(236, 204, 172),
            stone: Color::new(156, 116, 104),
            blood: Color::new(240, 76, 52),
            moss: Color::new(158, 164, 92),
            mana: Color::new(206, 124, 92),
        }
    }

    /// Ищет тему по имени (регистронезависимо). `None` — тема не найдена.
    pub fn by_name(name: &str) -> Option<Theme> {
        match name.to_ascii_lowercase().as_str() {
            "night" => Some(Theme::night()),
            "day" => Some(Theme::day()),
            "inferno" => Some(Theme::inferno()),
            _ => None,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::night()
    }
}
