//! Сетка подземелья: плоский список идентификаторов тайлов.
//!
//! Карта хранится как одномерный `Vec<u16>`, где каждая ячейка — это индекс
//! тайла в массиве `GameDef.tiles`. Индексация строчная (row-major):
//! клетка `(x, y)` лежит по адресу `y * width + x`. Такой layout выбран ради
//! простоты и кэш-локальности.

use crate::tile::TileDef;

/// Прямоугольная сетка тайлов.
#[derive(Clone, Debug)]
pub struct GameMap {
    /// Ширина карты в клетках.
    pub width: usize,
    /// Высота карты в клетках.
    pub height: usize,
    /// Идентификатор тайла для каждой клетки, построчно (row-major).
    ///
    /// Длина равна `width * height`. Значение — индекс в `GameDef.tiles`.
    pub tiles: Vec<u16>,
}

impl GameMap {
    /// Создаёт карту заданного размера, заполняя все клетки тайлом `fill`.
    pub fn new(width: usize, height: usize, fill: u16) -> Self {
        GameMap {
            width,
            height,
            tiles: vec![fill; width * height],
        }
    }

    /// Строит карту из ASCII-строк.
    ///
    /// Каждый символ строки ищется в `tiles` по совпадению символа; если
    /// символ не найден, используется тайл с id 0. Ширина результата —
    /// длина самой длинной строки.
    pub fn from_rows(rows: &[String], tiles: &[TileDef]) -> Self {
        let height = rows.len();
        // Ширина = длина самой длинной строки (в символах, не байтах).
        let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let mut tiles_grid = vec![0u16; width * height];
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if x >= width {
                    break;
                }
                // Ищем тайл с таким же символом; при отсутствии — id 0.
                let id = tiles
                    .iter()
                    .position(|t| t.symbol == ch)
                    .unwrap_or(0) as u16;
                tiles_grid[y * width + x] = id;
            }
        }
        GameMap {
            width,
            height,
            tiles: tiles_grid,
        }
    }

    /// Проверяет, попадает ли клетка `(x, y)` внутрь границ карты.
    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    /// Возвращает id тайла в клетке `(x, y)`.
    ///
    /// Вне границ карты возвращается 0 (чтобы не паниковать на выходных
    /// индексах).
    #[inline]
    pub fn tile_at(&self, x: i32, y: i32) -> u16 {
        if self.in_bounds(x, y) {
            self.tiles[y as usize * self.width + x as usize]
        } else {
            0
        }
    }

    /// Устанавливает тайл `id` в клетке `(x, y)`.
    ///
    /// Запись вне границ карты молча игнорируется.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, id: u16) {
        if self.in_bounds(x, y) {
            self.tiles[y as usize * self.width + x as usize] = id;
        }
    }

    /// Можно ли по клетке `(x, y)` ходить.
    ///
    /// Учитывает флаг `walkable` тайла. Вне границ — `false`.
    pub fn walkable(&self, tiles: &[TileDef], x: i32, y: i32) -> bool {
        if !self.in_bounds(x, y) {
            return false;
        }
        let id = self.tile_at(x, y) as usize;
        tiles.get(id).map(|t| t.walkable).unwrap_or(false)
    }

    /// Прозрачна ли клетка `(x, y)` для линии обзора.
    ///
    /// Учитывает флаг `transparent` тайла. Вне границ — `false`.
    pub fn transparent(&self, tiles: &[TileDef], x: i32, y: i32) -> bool {
        if !self.in_bounds(x, y) {
            return false;
        }
        let id = self.tile_at(x, y) as usize;
        tiles.get(id).map(|t| t.transparent).unwrap_or(false)
    }
}