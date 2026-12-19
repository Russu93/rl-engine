//! Поле зрения (Field of View) через алгоритм Брезенхэма (line-of-sight).
//!
//! Идея простая: клетка считается видимой, если от точки наблюдения к ней
//! проходит прямая, не перекрытая непрозрачными тайлами (стенами). Сама
//! целевая клетка при этом может быть непрозрачной — например, стена видна,
//! но всё, что за ней, скрыто.

use crate::map::GameMap;
use crate::tile::TileDef;
use std::collections::HashSet;

/// Возвращает множество клеток, видимых из точки `(cx, cy)` в радиусе
/// `radius`.
///
/// Алгоритм: перебираем все клетки в квадрате радиуса, отбрасываем те, что
/// дальше `radius` по окружности (проверка `dx² + dy² ≤ r²`), и для каждой
/// оставшейся проверяем прямую видимость от источника до клетки.
pub fn compute_visible(
    map: &GameMap,
    tiles: &[TileDef],
    cx: i32,
    cy: i32,
    radius: i32,
) -> HashSet<(i32, i32)> {
    let mut visible = HashSet::new();
    // Радиус в квадрате, чтобы сравнивать без извлечения корня.
    let r2 = radius * radius;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            // Отбрасываем клетки, лежащие вне круга радиуса.
            if dx * dx + dy * dy > r2 {
                continue;
            }
            let tx = cx + dx;
            let ty = cy + dy;
            // Клетки вне карты не видны.
            if !map.in_bounds(tx, ty) {
                continue;
            }
            // Добавляем клетку, только если прямая от источника до неё
            // не перекрыта непрозрачными тайлами.
            if line_of_sight(map, tiles, cx, cy, tx, ty) {
                visible.insert((tx, ty));
            }
        }
    }
    visible
}

/// Проверяет прямую видимость от `(x0, y0)` до `(x1, y1)` алгоритмом Брезенхэма.
///
/// Возвращает `true`, если все строго промежуточные клетки (не источник и не
/// цель) прозрачны. То есть свет проходит от наблюдателя до цели.
fn line_of_sight(
    map: &GameMap,
    tiles: &[TileDef],
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
) -> bool {
    let mut x = x0;
    let mut y = y0;
    // Направления шага по каждой оси.
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    // Накопленная ошибка для решения, когда делать шаг.
    let mut err = dx + dy;
    loop {
        // Дошли до цели — прямая свободна.
        if x == x1 && y == y1 {
            return true;
        }
        // Промежуточная клетка должна быть прозрачной, чтобы видеть дальше.
        if !map.transparent(tiles, x, y) {
            return false;
        }
        let e2 = 2 * err;
        // Шаг по X, если ошибка этого требует.
        if e2 >= dy {
            if x == x1 {
                break;
            }
            err += dy;
            x += sx;
        }
        // Шаг по Y, если ошибка этого требует.
        if e2 <= dx {
            if y == y1 {
                break;
            }
            err += dx;
            y += sy;
        }
    }
    false
}