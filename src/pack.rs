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
//!            attack i16, defense i16, heal i16 (v5), flags u8, name u16 длина + utf8
//! player  u16               id сущности-игрока
//! intro   u16 количество, затем для каждой строки: u16 длина + utf8
//! script  u8 присутствие (0/1); при 1: u32 длина + utf8 исходника Lua (v2)
//! theme   u16 длина + utf8 имя цветовой темы (v3)
//! equip   u16 количество, затем для каждого рецепта (v4):
//!            name u16 длина + utf8, slot u8, tile u16,
//!            atk_bonus i16, def_bonus i16, hp_bonus i16
//! keys    u16 количество, затем для каждого ключа (v6):
//!            name u16 длина + utf8, lock u16 длина + utf8
//! doors   u16 количество, затем для каждой двери (v6):
//!            lock u16 длина + utf8, tile u16, open_tile u16
//! scrolls u16 количество, затем для каждого свитка (v7):
//!            name u16 длина + utf8, effect u8 (0 = heal, 1 = fireball,
//!            2 = teleport), power i16
//! ```
//!
//! Поверхность тайла (камень/мягкая/влажная) упакована в биты 2–3 байта
//! флагов тайла (v3); в v1–v2 она отсутствует и читается как «камень».
//! Рецепты экипировки (v4) в v1–v3 отсутствуют и читаются как пустой список.
//! Лечение предмета (v5) в v1–v4 отсутствует и читается как 0.
//! Ключи и двери (v6) в v1–v5 отсутствуют и читаются как пустые списки.
//! Свитки-заклинания (v7) в v1–v6 отсутствуют и читаются как пустой список.

use crate::doors::{DoorDef, KeyDef};
use crate::entity::{Ai, Entity};
use crate::equipment::{EquipRecipe, EquipSlot};
use crate::game::{GameDef, Victory};
use crate::map::GameMap;
use crate::scroll::ScrollDef;
use crate::tile::{Color, Surface, TileDef};
use crate::ui::Theme;

/// Сигнатура формата: первые 4 байта любого `.rlpack`.
const MAGIC: &[u8; 4] = b"RLPK";
/// Текущая версия формата (увеличивается при несовместимых изменениях).
/// v2 добавляет Lua-скрипт игровой логики в конец контейнера;
/// v3 добавляет цветовую тему и поверхности тайлов;
/// v4 добавляет рецепты экипируемых предметов;
/// v5 добавляет лечение предмета (`heal`) у сущностей;
/// v6 добавляет ключи и запертые двери;
/// v7 добавляет свитки-заклинания.
const VERSION: u16 = 7;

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
        // Лечение предмета (формат v5): сколько HP восстанавливает при
        // употреблении (0 — не лечебный).
        out.extend_from_slice(&(e.heal as i16).to_le_bytes());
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

    // --- Рецепты экипируемых предметов (формат v4) ---
    // Слот кодируется одним байтом (0 = оружие, 1 = броня, 2 = аксессуар).
    out.extend_from_slice(&(def.equip.len() as u16).to_le_bytes());
    for r in &def.equip {
        write_str(&mut out, &r.name);
        out.push(r.slot.index() as u8);
        out.extend_from_slice(&r.tile.to_le_bytes());
        out.extend_from_slice(&(r.atk_bonus as i16).to_le_bytes());
        out.extend_from_slice(&(r.def_bonus as i16).to_le_bytes());
        out.extend_from_slice(&(r.hp_bonus as i16).to_le_bytes());
    }

    // --- Ключи (формат v6) ---
    // Имя предмета-ключа и имя замка, который он открывает.
    out.extend_from_slice(&(def.keys.len() as u16).to_le_bytes());
    for k in &def.keys {
        write_str(&mut out, &k.name);
        write_str(&mut out, &k.lock);
    }

    // --- Запертые двери (формат v6) ---
    // Имя замка и тайлы: закрытый -> открытый.
    out.extend_from_slice(&(def.doors.len() as u16).to_le_bytes());
    for d in &def.doors {
        write_str(&mut out, &d.lock);
        out.extend_from_slice(&d.tile.to_le_bytes());
        out.extend_from_slice(&d.open_tile.to_le_bytes());
    }

    // --- Свитки-заклинания (формат v7) ---
    // Имя предмета и эффект: вид (0 = heal, 1 = fireball, 2 = teleport)
    // плюс сила (HP для heal, радиус для fireball; у teleport — 0).
    out.extend_from_slice(&(def.scrolls.len() as u16).to_le_bytes());
    for s in &def.scrolls {
        write_str(&mut out, &s.name);
        let (kind, power) = match s.effect {
            crate::scroll::ScrollEffect::Heal { power } => (0u8, power),
            crate::scroll::ScrollEffect::Fireball { power } => (1u8, power),
            crate::scroll::ScrollEffect::Teleport => (2u8, 0),
        };
        out.push(kind);
        out.extend_from_slice(&(power as i16).to_le_bytes());
    }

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
    // скриптом), v3 (с темой и поверхностями тайлов), v4 (с экипировкой),
    // v5 (с лечением предметов) и v6 (с ключами и дверями).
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
        // Лечение предмета (v5); в старых паках его не было — 0.
        let heal = if version >= 5 {
            read_i16(buf, &mut pos)? as i32
        } else {
            0
        };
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
            heal,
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

    // --- Рецепты экипируемых предметов (только в формате v4) ---
    // В v1–v3 поля нет — экипируемых предметов в игре не было.
    let equip = if version >= 4 {
        let count = read_u16(buf, &mut pos)? as usize;
        let mut equip = Vec::with_capacity(count);
        for _ in 0..count {
            let name = read_str(buf, &mut pos)?;
            let slot_byte = read_u8(buf, &mut pos)?;
            let slot = match slot_byte {
                0 => EquipSlot::Weapon,
                1 => EquipSlot::Armor,
                2 => EquipSlot::Trinket,
                b => return Err(format!("unknown equip slot {} in pack", b)),
            };
            let tile = read_u16(buf, &mut pos)?;
            let atk_bonus = read_i16(buf, &mut pos)? as i32;
            let def_bonus = read_i16(buf, &mut pos)? as i32;
            let hp_bonus = read_i16(buf, &mut pos)? as i32;
            equip.push(EquipRecipe {
                name,
                tile,
                slot,
                atk_bonus,
                def_bonus,
                hp_bonus,
            });
        }
        equip
    } else {
        Vec::new()
    };

    // --- Ключи и запертые двери (только в формате v6) ---
    // В v1–v5 полей нет — ключей и дверей в игре не было.
    let (keys, doors) = if version >= 6 {
        let key_count = read_u16(buf, &mut pos)? as usize;
        let mut keys = Vec::with_capacity(key_count);
        for _ in 0..key_count {
            let name = read_str(buf, &mut pos)?;
            let lock = read_str(buf, &mut pos)?;
            keys.push(KeyDef { name, lock });
        }
        let door_count = read_u16(buf, &mut pos)? as usize;
        let mut doors = Vec::with_capacity(door_count);
        for _ in 0..door_count {
            let lock = read_str(buf, &mut pos)?;
            let tile = read_u16(buf, &mut pos)?;
            let open_tile = read_u16(buf, &mut pos)?;
            doors.push(DoorDef {
                lock,
                tile,
                open_tile,
            });
        }
        (keys, doors)
    } else {
        (Vec::new(), Vec::new())
    };

    // --- Свитки-заклинания (только в формате v7) ---
    // В v1–v6 поля нет — свитков в игре не было.
    let scrolls = if version >= 7 {
        let count = read_u16(buf, &mut pos)? as usize;
        let mut scrolls = Vec::with_capacity(count);
        for _ in 0..count {
            let name = read_str(buf, &mut pos)?;
            let kind = read_u8(buf, &mut pos)?;
            let power = read_i16(buf, &mut pos)? as i32;
            let effect = match kind {
                0 => crate::scroll::ScrollEffect::Heal { power },
                1 => crate::scroll::ScrollEffect::Fireball { power },
                2 => crate::scroll::ScrollEffect::Teleport,
                b => return Err(format!("unknown scroll effect {} in pack", b)),
            };
            scrolls.push(ScrollDef { name, effect });
        }
        scrolls
    } else {
        Vec::new()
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
        equip,
        keys,
        doors,
        scrolls,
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
    fn equip_roundtrip() {
        // Рецепты экипировки должны пережить бинарный round-trip.
        let mut def = demo_def();
        def.equip = vec![
            EquipRecipe {
                name: "Sword".into(),
                tile: 4,
                slot: EquipSlot::Weapon,
                atk_bonus: 2,
                def_bonus: 0,
                hp_bonus: 0,
            },
            EquipRecipe {
                name: "Mail".into(),
                tile: 4,
                slot: EquipSlot::Armor,
                atk_bonus: 0,
                def_bonus: 1,
                hp_bonus: 5,
            },
        ];
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.equip.len(), 2);
        assert_eq!(back.equip[0].name, "Sword");
        assert_eq!(back.equip[0].slot, EquipSlot::Weapon);
        assert_eq!(back.equip[0].atk_bonus, 2);
        assert_eq!(back.equip[1].slot, EquipSlot::Armor);
        assert_eq!(back.equip[1].def_bonus, 1);
        assert_eq!(back.equip[1].hp_bonus, 5);
        // Игра без экипируемых предметов.
        let back2 = unpack(&pack(&demo_def())).expect("unpack");
        assert!(back2.equip.is_empty());
    }

    #[test]
    fn heal_roundtrip() {
        // Лечение предмета (v5) должно пережить бинарный round-trip.
        let mut def = demo_def();
        def.entities[1].heal = 7; // золото-стек становится «лечебным» для теста
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.entities[1].heal, 7);
        // Остальные сущности — без лечения.
        assert_eq!(back.entities[0].heal, 0);
        assert_eq!(back.entities[2].heal, 0);
    }

    #[test]
    fn keys_and_doors_roundtrip() {
        // Ключи и двери (v6) должны пережить бинарный round-trip.
        let mut def = demo_def();
        def.keys = vec![KeyDef {
            name: "RedKey".into(),
            lock: "red".into(),
        }];
        def.doors = vec![DoorDef {
            lock: "red".into(),
            tile: 1,
            open_tile: 0,
        }];
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.keys.len(), 1);
        assert_eq!(back.keys[0].name, "RedKey");
        assert_eq!(back.keys[0].lock, "red");
        assert_eq!(back.doors.len(), 1);
        assert_eq!(back.doors[0].lock, "red");
        assert_eq!(back.doors[0].tile, 1);
        assert_eq!(back.doors[0].open_tile, 0);
        // Игра без ключей и дверей.
        let back2 = unpack(&pack(&demo_def())).expect("unpack");
        assert!(back2.keys.is_empty());
        assert!(back2.doors.is_empty());
    }

    #[test]
    fn scrolls_roundtrip() {
        // Свитки-заклинания (v7) должны пережить бинарный round-trip.
        let mut def = demo_def();
        def.scrolls = vec![
            ScrollDef {
                name: "HealScroll".into(),
                effect: crate::scroll::ScrollEffect::Heal { power: 5 },
            },
            ScrollDef {
                name: "FireScroll".into(),
                effect: crate::scroll::ScrollEffect::Fireball { power: 2 },
            },
            ScrollDef {
                name: "WarpScroll".into(),
                effect: crate::scroll::ScrollEffect::Teleport,
            },
        ];
        let back = unpack(&pack(&def)).expect("unpack");
        assert_eq!(back.scrolls.len(), 3);
        assert_eq!(back.scrolls[0].name, "HealScroll");
        assert_eq!(back.scrolls[0].effect, crate::scroll::ScrollEffect::Heal { power: 5 });
        assert_eq!(back.scrolls[1].effect, crate::scroll::ScrollEffect::Fireball { power: 2 });
        assert_eq!(back.scrolls[2].effect, crate::scroll::ScrollEffect::Teleport);
        // Игра без свитков.
        let back2 = unpack(&pack(&demo_def())).expect("unpack");
        assert!(back2.scrolls.is_empty());
    }

    /// Пишет строку в буфер для ручной сборки старого пака (u16-длина + utf8).
    fn push_str(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&(s.len() as u16).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }

    /// Собирает минимальный пак старого формата (v1/v2) вручную: без темы (v3),
    /// экипировки (v4) и лечения сущностей (v5). Нужен, чтобы проверить, что
    /// читатель всё ещё понимает старые `.rlpack`.
    fn legacy_pack(version: u16, with_script: bool) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RLPK");
        out.extend_from_slice(&version.to_le_bytes());
        push_str(&mut out, "old");
        // size 3x1, vision 1, victory = collect
        out.extend_from_slice(&3u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1i16.to_le_bytes());
        out.push(0);
        // Два тайла: пол (проходимый, прозрачный) и стена (глухая).
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&('.' as u32).to_le_bytes());
        out.extend_from_slice(&[150, 150, 150, 1 | 2]);
        push_str(&mut out, "floor");
        out.extend_from_slice(&('#' as u32).to_le_bytes());
        out.extend_from_slice(&[100, 100, 100, 0]);
        push_str(&mut out, "wall");
        // Карта 3x1: три клетки пола (id 0).
        for _ in 0..3 {
            out.extend_from_slice(&0u16.to_le_bytes());
        }
        // Одна сущность — игрок. В v1/v2 поля `heal` нет.
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // tile floor
        out.extend_from_slice(&1i16.to_le_bytes()); // x
        out.extend_from_slice(&0i16.to_le_bytes()); // y
        out.extend_from_slice(&10i32.to_le_bytes()); // hp
        out.extend_from_slice(&10i32.to_le_bytes()); // max_hp
        out.extend_from_slice(&3i16.to_le_bytes()); // attack
        out.extend_from_slice(&1i16.to_le_bytes()); // defense
        out.push(1); // flags: player
        push_str(&mut out, "Hero");
        // player_id, пустой стартовый журнал
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        // Скрипт — только в v2.
        if with_script {
            out.push(1);
            let src = "function on_start(world) end";
            out.extend_from_slice(&(src.len() as u32).to_le_bytes());
            out.extend_from_slice(src.as_bytes());
        }
        out
    }

    #[test]
    fn old_packs_without_theme_still_unpack() {
        // v2 (со скриптом, без темы/экипировки/лечения) должен читаться.
        let back = unpack(&legacy_pack(2, true)).expect("v2 pack must still unpack");
        assert_eq!(back.theme, Theme::night());
        assert_eq!(back.tiles[0].surface, Surface::Stone);
        assert!(back.script.is_some());
        assert!(back.equip.is_empty());
        assert_eq!(back.entities[0].heal, 0, "в старом паке лечения нет");
        assert!(back.keys.is_empty(), "в старом паке ключей нет");
        assert!(back.doors.is_empty(), "в старом паке дверей нет");
        // v1 (без скрипта) тоже читается.
        let back1 = unpack(&legacy_pack(1, false)).expect("v1 pack must still unpack");
        assert!(back1.script.is_none());
        assert_eq!(back1.theme, Theme::night());
        assert_eq!(back1.entities[0].heal, 0);
        assert!(back1.keys.is_empty());
        assert!(back1.doors.is_empty());
    }
}