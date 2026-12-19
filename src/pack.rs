//! Бинарный контейнер ресурсов `.rlpack`.
//!
//! `.rlpack` — это компактное двоичное представление [`GameDef`], которое
//! вшивается в скомпилированную игру через `include_bytes!`. Формат содержит
//! только данные (без кода), поэтому его легко сериализовать и быстро
//! десериализовать.
//!
//! Раскладка (все целые числа — little-endian):
//! ```text
//! magic   "RLPK"            4 байта (сигнатура формата)
//! version u16               версия формата
//! name    u16 длина + utf8  название игры
//! width   u16               ширина карты
//! height  u16               высота карты
//! vision  i16               радиус обзора
//! victory u8                условие победы (0 = собрать предметы, 1 = убить врагов)
//! tiles   u16 количество, затем для каждого тайла:
//!            symbol u32, r u8, g u8, b u8, flags u8, name u16 длина + utf8
//! map     height*width значений u16 (id тайлов, построчно)
//! entities u16 количество, затем для каждой сущности:
//!            tile u16, x i16, y i16, hp i32, max_hp i32,
//!            attack i16, defense i16, flags u8, name u16 длина + utf8
//! player  u16               id сущности-игрока
//! intro   u16 количество, затем для каждой строки: u16 длина + utf8
//! script  u8 присутствие (0/1); при 1: u32 длина + utf8 исходника Lua (v2)
//! theme   u16 длина + utf8 имя цветовой темы (v3)
//! ```
//!
//! Поверхность тайла (камень/мягкая/влажная) упакована в биты 2–3 байта
//! флагов тайла (v3); в v1–v2 она отсутствует и читается как «камень».

use crate::entity::{Ai, Entity};
use crate::game::{GameDef, Victory};
use crate::map::GameMap;
use crate::tile::{Color, Surface, TileDef};
use crate::ui::Theme;

/// Сигнатура формата: первые 4 байта любого `.rlpack`.
const MAGIC: &[u8; 4] = b"RLPK";
/// Текущая версия формата (увеличивается при несовместимых изменениях).
/// v2 добавляет Lua-скрипт игровой логики в конец контейнера;
/// v3 добавляет цветовую тему и поверхности тайлов.
const VERSION: u16 = 3;

/// Записывает строку в выходной буфер: длина (u16) + UTF-8 байты.
fn write_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    out.extend_from_slice(&(b.len() as u16).to_le_bytes());
    out.extend_from_slice(b);
}

/// Читает строку из буфера, продвигая позицию `pos`.
///
/// Формат: сначала u16-длина, затем `len` байт UTF-8. Проверяет, что строка
/// не выходит за границы буфера.
fn read_str(buf: &[u8], pos: &mut usize) -> Result<String, String> {
    if *pos + 2 > buf.len() {
        return Err("unexpected end of pack".into());
    }
    let len = u16::from_le_bytes([buf[*pos], buf[*pos + 1]]) as usize;
    *pos += 2;
    if *pos + len > buf.len() {
        return Err("string overruns pack".into());
    }
    let s = std::str::from_utf8(&buf[*pos..*pos + len])
        .map_err(|_| "invalid utf8 in pack")?
        .to_string();
    *pos += len;
    Ok(s)
}

/// Сериализует [`GameDef`] в байты `.rlpack`.
pub fn pack(def: &GameDef) -> Vec<u8> {
    let mut out = Vec::new();
    // --- Заголовок ---
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    write_str(&mut out, &def.name);
    out.extend_from_slice(&(def.width as u16).to_le_bytes());
    out.extend_from_slice(&(def.height as u16).to_le_bytes());
    out.extend_from_slice(&(def.vision_radius as i16).to_le_bytes());
    // Условие победы кодируется одним байтом.
    out.push(match def.victory {
        Victory::CollectAllItems => 0,
        Victory::KillAllHostiles => 1,
    });

    // --- Тайлы ---
    out.extend_from_slice(&(def.tiles.len() as u16).to_le_bytes());
    for t in &def.tiles {
        // Символ храним как u32 (code point Unicode).
        out.extend_from_slice(&(t.symbol as u32).to_le_bytes());
        out.push(t.color.r);
        out.push(t.color.g);
        out.push(t.color.b);
        // Флаги поведения упаковываем в один байт: бит 0 = walkable, бит 1 = transparent,
        // биты 2–3 = поверхность (0 = камень, 1 = мягкая, 2 = влажная).
        let mut flags = 0u8;
        if t.walkable {
            flags |= 1;
        }
        if t.transparent {
            flags |= 2;
        }
        flags |= match t.surface {
            Surface::Stone => 0,
            Surface::Soft => 1,
            Surface::Wet => 2,
        } << 2;
        out.push(flags);
        write_str(&mut out, &t.name);
    }

    // --- Карта ---
    // Пишем id тайлов построчно (row-major), без отдельного заголовка:
    // количество восстанавливается из width * height.
    for &id in &def.map.tiles {
        out.extend_from_slice(&id.to_le_bytes());
    }

    // --- Сущности ---
    out.extend_from_slice(&(def.entities.len() as u16).to_le_bytes());
    for e in &def.entities {
        out.extend_from_slice(&e.tile.to_le_bytes());
        out.extend_from_slice(&(e.x as i16).to_le_bytes());
        out.extend_from_slice(&(e.y as i16).to_le_bytes());
        out.extend_from_slice(&e.hp.to_le_bytes());
        out.extend_from_slice(&e.max_hp.to_le_bytes());
        out.extend_from_slice(&(e.attack as i16).to_le_bytes());
        out.extend_from_slice(&(e.defense as i16).to_le_bytes());
        // Флаги сущности: бит 0 = player, бит 1 = item, бит 2 = hostile.
        let mut flags = 0u8;
        if e.is_player {
            flags |= 1;
        }
        if e.is_item {
            flags |= 2;
        }
        if e.ai == Ai::Hostile {
            flags |= 4;
        }
        out.push(flags);
        write_str(&mut out, &e.name);
    }

    // --- Игрок ---
    out.extend_from_slice(&(def.player_id as u16).to_le_bytes());

    // --- Стартовый журнал ---
    out.extend_from_slice(&(def.intro.len() as u16).to_le_bytes());
    for line in &def.intro {
        write_str(&mut out, line);
    }

    // --- Lua-скрипт игровой логики (формат v2) ---
    // Присутствие скрипта кодируется одним байтом; затем длина (u32) и
    // UTF-8 исходника. Пустой скрипт не пишем (экономия байт).
    match &def.script {
        Some(src) => {
            out.push(1);
            let b = src.as_bytes();
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(b);
        }
        None => out.push(0),
    }

    // --- Цветовая тема (формат v3) ---
    // Имя темы строкой; для ночной темы по умолчанию пишем пустое имя —
    // читатель трактует пустое имя как «night».
    write_str(&mut out, def.theme.name);

    out
}

/// Десериализует байты `.rlpack` обратно в [`GameDef`].
///
/// Проверяет сигнатуру и версию формата; при повреждённых данных возвращает
/// человекочитаемую ошибку.
pub fn unpack(buf: &[u8]) -> Result<GameDef, String> {
    let mut pos = 0usize;
    // Проверяем сигнатуру формата.
    if buf.len() < 4 || &buf[0..4] != MAGIC {
        return Err("not an .rlpack file (bad magic)".into());
    }
    pos += 4;
    // Проверяем версию формата: поддерживаются v1 (без скрипта), v2 (со
    // скриптом) и v3 (с темой и поверхностями тайлов).
    let version = read_u16(buf, &mut pos)?;
    if version < 1 || version > VERSION {
        return Err(format!("unsupported pack version {}", version));
    }
    let name = read_str(buf, &mut pos)?;
    let width = read_u16(buf, &mut pos)? as usize;
    let height = read_u16(buf, &mut pos)? as usize;
    let vision = read_i16(buf, &mut pos)? as i32;
    let victory_byte = read_u8(buf, &mut pos)?;
    let victory = match victory_byte {
        0 => Victory::CollectAllItems,
        1 => Victory::KillAllHostiles,
        b => return Err(format!("unknown victory condition {}", b)),
    };

    // --- Тайлы ---
    let tile_count = read_u16(buf, &mut pos)? as usize;
    let mut tiles = Vec::with_capacity(tile_count);
    for _ in 0..tile_count {
        let sym = read_u32(buf, &mut pos)?;
        // Превращаем code point в символ; при ошибке — '?'.
        let ch = char::from_u32(sym).unwrap_or('?');
        let r = read_u8(buf, &mut pos)?;
        let g = read_u8(buf, &mut pos)?;
        let b = read_u8(buf, &mut pos)?;
        let flags = read_u8(buf, &mut pos)?;
        let tname = read_str(buf, &mut pos)?;
        // Поверхность: биты 2–3 флагов (v3); в старых паках — камень.
        let surface = match (flags >> 2) & 0b11 {
            0 => Surface::Stone,
            1 => Surface::Soft,
            _ => Surface::Wet,
        };
        tiles.push(TileDef {
            symbol: ch,
            color: Color::new(r, g, b),
            walkable: flags & 1 != 0,
            transparent: flags & 2 != 0,
            surface,
            name: tname,
        });
    }

    // --- Карта ---
    // Количество клеток = width * height; читаем по одному u16 на клетку.
    let mut map_tiles = vec![0u16; width * height];
    for cell in map_tiles.iter_mut() {
        *cell = read_u16(buf, &mut pos)?;
    }
    let map = GameMap {
        width,
        height,
        tiles: map_tiles,
    };

    // --- Сущности ---
    let ent_count = read_u16(buf, &mut pos)? as usize;
    let mut entities = Vec::with_capacity(ent_count);
    for _ in 0..ent_count {
        let tile = read_u16(buf, &mut pos)?;
        let x = read_i16(buf, &mut pos)? as i32;
        let y = read_i16(buf, &mut pos)? as i32;
        let hp = read_i32(buf, &mut pos)?;
        let max_hp = read_i32(buf, &mut pos)?;
        let attack = read_i16(buf, &mut pos)? as i32;
        let defense = read_i16(buf, &mut pos)? as i32;
        let flags = read_u8(buf, &mut pos)?;
        let ename = read_str(buf, &mut pos)?;
        entities.push(Entity {
            // id присваивается по порядку (1-based), как при парсинге .rgl.
            id: (entities.len() as u32) + 1,
            tile,
            x,
            y,
            hp,
            max_hp,
            attack,
            defense,
            name: ename,
            is_player: flags & 1 != 0,
            is_item: flags & 2 != 0,
            ai: if flags & 4 != 0 { Ai::Hostile } else { Ai::Static },
        });
    }

    let player_id = read_u16(buf, &mut pos)? as u32;

    // --- Стартовый журнал ---
    let intro_count = read_u16(buf, &mut pos)? as usize;
    let mut intro = Vec::with_capacity(intro_count);
    for _ in 0..intro_count {
        intro.push(read_str(buf, &mut pos)?);
    }

    // --- Lua-скрипт (только в формате v2; в v1 его не было) ---
    let script = if version >= 2 {
        let present = read_u8(buf, &mut pos)?;
        if present == 0 {
            None
        } else {
            let len = read_u32(buf, &mut pos)? as usize;
            if pos + len > buf.len() {
                return Err("script overruns pack".into());
            }
            let src = std::str::from_utf8(&buf[pos..pos + len])
                .map_err(|_| "invalid utf8 in pack script")?
                .to_string();
            // За скриптом может идти тема (v3) — двигать pos обязательно.
            pos += len;
            Some(src)
        }
    } else {
        None
    };

    // --- Цветовая тема (только в формате v3; в v1–v2 её не было) ---
    // Пустое имя и отсутствие поля означают ночную тему по умолчанию.
    let theme = if version >= 3 {
        let name = read_str(buf, &mut pos)?;
        match Theme::by_name(&name) {
            Some(t) => t,
            None if name.is_empty() => Theme::night(),
            None => return Err(format!("unknown theme '{}' in pack", name)),
        }
    } else {
        Theme::night()
    };

    Ok(GameDef {
        name,
        width,
        height,
        vision_radius: vision,
        tiles,
        map,
        entities,
        player_id,
        victory,
        intro,
        script,
        theme,
    })
}

// --- Вспомогательные функции чтения примитивов -------------------------------
//
// Все они проверяют, что нужное количество байт есть в буфере, и продвигают
// позицию `pos`.

/// Читает один байт (u8).
fn read_u8(buf: &[u8], pos: &mut usize) -> Result<u8, String> {
    if *pos + 1 > buf.len() {
        return Err("unexpected end of pack".into());
    }
    let v = buf[*pos];
    *pos += 1;
    Ok(v)
}

/// Читает два байта как u16 (little-endian).
fn read_u16(buf: &[u8], pos: &mut usize) -> Result<u16, String> {
    if *pos + 2 > buf.len() {
        return Err("unexpected end of pack".into());
    }
    let v = u16::from_le_bytes([buf[*pos], buf[*pos + 1]]);
    *pos += 2;
    Ok(v)
}

/// Читает два байта как i16 (little-endian).
fn read_i16(buf: &[u8], pos: &mut usize) -> Result<i16, String> {
    Ok(read_u16(buf, pos)? as i16)
}

/// Читает четыре байта как u32 (little-endian).
fn read_u32(buf: &[u8], pos: &mut usize) -> Result<u32, String> {
    if *pos + 4 > buf.len() {
        return Err("unexpected end of pack".into());
    }
    let v = u32::from_le_bytes([buf[*pos], buf[*pos + 1], buf[*pos + 2], buf[*pos + 3]]);
    *pos += 4;
    Ok(v)
}

/// Читает четыре байта как i32 (little-endian).
fn read_i32(buf: &[u8], pos: &mut usize) -> Result<i32, String> {
    Ok(read_u32(buf, pos)? as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::demo_def;

    #[test]
    fn roundtrip() {
        // Сериализуем демо-игру и десериализуем обратно.
        let def = demo_def();
        let bytes = pack(&def);
        let back = unpack(&bytes).expect("unpack");
        // Все ключевые поля должны совпасть после round-trip.
        assert_eq!(back.name, def.name);
        assert_eq!(back.width, def.width);
        assert_eq!(back.height, def.height);
        assert_eq!(back.tiles.len(), def.tiles.len());
        assert_eq!(back.entities.len(), def.entities.len());
        assert_eq!(back.map.tiles, def.map.tiles);
        assert_eq!(back.player_id, def.player_id);
        assert_eq!(back.victory, def.victory);
    }

    #[test]
    fn script_roundtrip() {
        // Lua-скрипт должен пережить бинарный round-trip.
        let mut def = demo_def();
        def.script = Some("function on_start(world) world.say('привет') end".into());
        let bytes = pack(&def);
        let back = unpack(&bytes).expect("unpack");
        assert_eq!(back.script, def.script);
        // Игра без скрипта тоже корректно упаковывается и распаковывается.
        let def2 = demo_def();
        let back2 = unpack(&pack(&def2)).expect("unpack");
        assert_eq!(back2.script, None);
    }

    #[test]
    fn theme_roundtrip() {
        // Тема должна пережить бинарный round-trip.
        let mut def = demo_def();
        def.theme = Theme::day();
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.theme, Theme::day());
        // Инферно тоже.
        def.theme = Theme::inferno();
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.theme, Theme::inferno());
        // По умолчанию — ночь.
        let back = unpack(&pack(&demo_def())).expect("unpack");
        assert_eq!(back.theme, Theme::night());
    }

    #[test]
    fn surface_roundtrip() {
        // Поверхности тайлов должны пережить round-trip.
        let mut def = demo_def();
        def.tiles[0].surface = Surface::Soft;
        def.tiles[1].surface = Surface::Wet;
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.tiles[0].surface, Surface::Soft);
        assert_eq!(back.tiles[1].surface, Surface::Wet);
        // Остальные тайлы — камень.
        assert_eq!(back.tiles[2].surface, Surface::Stone);
    }

    #[test]
    fn old_packs_without_theme_still_unpack() {
        // пак v2 (до темы): убираем хвост с темой — должен читаться как ночь.
        let mut def = demo_def();
        def.script = Some("function on_start(world) end".into());
        let bytes = pack(&def);
        // Тема пишется в конце как u16-длина + utf8 имя (у «night» это 7 байт).
        let tail = 2 + def.theme.name.len();
        let trimmed = &bytes[..bytes.len() - tail];
        // Понижаем версию до 2 (байты 4..6).
        let mut v2 = trimmed.to_vec();
        v2[4..6].copy_from_slice(&2u16.to_le_bytes());
        let back = unpack(&v2).expect("v2 pack must still unpack");
        assert_eq!(back.theme, Theme::night());
        assert_eq!(back.tiles[0].surface, Surface::Stone);
        assert!(back.script.is_some());
    }
}