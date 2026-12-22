//! Парсер языка описания игр `.rgl` (roguelike game).
//!
//! `.rgl` — это простой построчный формат: каждая директива начинается с
//! ключевого слова (`game`, `size`, `tile`, `map`, `entity` и т.д.). Строки,
//! начинающиеся с `#`, считаются комментариями.
//!
//! Пример:
//! ```text
//! game "Tiny Dungeon"
//! size 40 15
//! vision 6
//! victory collect
//!
//! tile floor   .  gray       walk see
//! tile wall    #  dark_gray  solid opaque
//! tile hero    @  yellow     walk see
//! tile goblin  g  red        walk see
//! tile gold    $  gold       walk see
//!
//! map {
//! "########################################"
//! "#....................................#"
//! "#..@...................g.............#"
//! "#....................$...............#"
//! "########################################"
//! }
//!
//! entity hero   Hero    3 2  hp 12 atk 3 def 1 player
//! entity goblin Goblin 24 2  hp 4  atk 2 def 0 hostile
//! entity gold   Gold   21 3  item
//! ```

use crate::doors::{DoorDef, KeyDef};
use crate::entity::{Ai, Entity};
use crate::equipment::{EquipRecipe, EquipSlot};
use crate::game::{GameDef, Victory};
use crate::map::GameMap;
use crate::scroll::ScrollDef;
use crate::tile::{color_by_name, Surface, TileDef};
use crate::ui::Theme;
use std::path::Path;

/// Разбирает исходник `.rgl` в структуру [`GameDef`].
///
/// Возвращает ошибку с человекочитаемым сообщением, если синтаксис нарушен или
/// не хватает обязательных директив (`size`, `map`, хотя бы один `player`).
///
/// Директива `script` без базового каталога вернёт ошибку: используйте
/// [`parse_with_base`] (её вызывает `rlc`).
pub fn parse(source: &str) -> Result<GameDef, String> {
    parse_with_base(source, None)
}

/// Разбирает `.rgl` с указанием базового каталога для файловых директив.
///
/// [`base`](Option) — каталог, относительно которого разрешается путь в
/// директиве `script "file.lua"`. Абсолютные пути используются как есть.
pub fn parse_with_base(source: &str, base: Option<&Path>) -> Result<GameDef, String> {
    let lines: Vec<&str> = source.lines().collect();

    // Накапливаем данные по мере разбора строк.
    let mut name = String::from("Untitled");
    let mut width: Option<usize> = None;
    let mut height: Option<usize> = None;
    let mut vision: i32 = 6; // радиус обзора по умолчанию
    let mut victory = Victory::CollectAllItems; // условие победы по умолчанию
    let mut tiles: Vec<TileDef> = Vec::new();
    let mut map_rows: Option<Vec<String>> = None;
    let mut entities: Vec<Entity> = Vec::new();
    let mut equip: Vec<EquipRecipe> = Vec::new();
    let mut keys: Vec<KeyDef> = Vec::new();
    let mut doors: Vec<DoorDef> = Vec::new();
    let mut scrolls: Vec<ScrollDef> = Vec::new();
    let mut player_id: Option<u32> = None;
    let mut intro: Vec<String> = Vec::new();
    // Скрипты могут быть несколькими (модульность): файлы склеиваются в один
    // исходник в порядке объявления, с комментариями-заголовками файлов.
    let mut scripts: Vec<(String, String)> = Vec::new();
    let mut theme = Theme::default();

    let mut i = 0usize;
    while i < lines.len() {
        let raw = lines[i];
        let line = raw.trim();
        i += 1;
        // Пропускаем пустые строки и комментарии.
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Разбиваем строку на токены (учитывая кавычки).
        let tokens = tokenize(line);
        if tokens.is_empty() {
            continue;
        }
        // Первая токена — ключевое слово директивы.
        match tokens[0].as_str() {
            "game" => {
                if tokens.len() < 2 {
                    return Err("expected: game \"<name>\"".into());
                }
                name = tokens[1].clone();
            }
            "size" => {
                if tokens.len() < 3 {
                    return Err("expected: size <width> <height>".into());
                }
                width = tokens[1].parse().ok();
                height = tokens[2].parse().ok();
                if width.is_none() || height.is_none() {
                    return Err("size: width/height must be integers".into());
                }
            }
            "vision" => {
                if tokens.len() < 2 {
                    return Err("expected: vision <radius>".into());
                }
                vision = tokens[1]
                    .parse()
                    .map_err(|_| "vision: radius must be an integer")?;
            }
            "victory" => {
                // Условие победы: collect (собрать предметы) или kill (убить врагов).
                victory = match tokens.get(1).map(|s| s.as_str()) {
                    Some("collect") => Victory::CollectAllItems,
                    Some("kill") => Victory::KillAllHostiles,
                    _ => return Err("victory: expected 'collect' or 'kill'".into()),
                };
            }
            "msg" => {
                // msg "текст" — строка стартового журнала. Остальные токены
                // склеиваем через пробел, чтобы текст мог содержать пробелы.
                if tokens.len() >= 2 {
                    intro.push(tokens[1..].join(" "));
                }
            }
            "script" => {
                // script "file.lua" — путь к Lua-файлу с игровой логикой.
                // Директив может быть несколько (модульность): файлы читаются
                // и склеиваются в порядке объявления. Путь разрешается
                // относительно базового каталога; абсолютные — как есть.
                if tokens.len() < 2 {
                    return Err("expected: script \"<file.lua>\"".into());
                }
                let path = Path::new(&tokens[1]);
                let full = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    match base {
                        Some(b) => b.join(path),
                        None => {
                            return Err(
                                "script: относительный путь требует базового каталога (используйте rlc)"
                                    .into(),
                            )
                        }
                    }
                };
                let src = std::fs::read_to_string(&full)
                    .map_err(|e| format!("cannot read script '{}': {}", tokens[1], e))?;
                scripts.push((tokens[1].clone(), src));
            }
            "theme" => {
                // theme <имя> — цветовая тема интерфейса (night/day/inferno).
                if tokens.len() < 2 {
                    return Err("expected: theme <night|day|inferno>".into());
                }
                theme = Theme::by_name(&tokens[1]).ok_or_else(|| {
                    format!(
                        "theme: unknown theme '{}', expected one of: {}",
                        tokens[1],
                        Theme::NAMES.join(", ")
                    )
                })?;
            }
            "tile" => {
                // Описание типа клетки.
                let t = parse_tile(&tokens)?;
                tiles.push(t);
            }
            "map" => {
                // Блочная форма: `map {` ... `}`, где каждая строка карты —
                // в двойных кавычках. Читаем до закрывающей `}`.
                let mut rows = Vec::new();
                loop {
                    if i >= lines.len() {
                        return Err("unterminated map block".into());
                    }
                    let l = lines[i].trim();
                    i += 1;
                    if l == "}" {
                        break; // конец блока карты
                    }
                    // Пропускаем пустые строки и комментарии внутри блока.
                    if l.is_empty() || l.starts_with('#') {
                        continue;
                    }
                    // Снимаем обрамляющие кавычки, если они есть.
                    let row = strip_quotes(l);
                    rows.push(row);
                }
                map_rows = Some(rows);
            }
            "entity" => {
                // Сущность на карте. id присваивается по порядку (1-based).
                let (e, is_player, recipe, key, scroll) =
                    parse_entity(&tokens, entities.len() as u32 + 1, &tiles)?;
                // Запоминаем id игрока (должен быть ровно один).
                if is_player {
                    player_id = Some(e.id);
                }
                // Экипируемый предмет заводит рецепт (по имени предмета).
                if let Some(r) = recipe {
                    equip.push(r);
                }
                // Предмет-ключ заводит описание ключа (замок -> имя предмета).
                if let Some(k) = key {
                    keys.push(k);
                }
                // Свиток заводит описание свитка (эффект -> имя предмета).
                if let Some(s) = scroll {
                    scrolls.push(s);
                }
                entities.push(e);
            }
            "door" => {
                // door <замок> <тайл> <открытый-тайл> — запертая дверь.
                // Тайлы должны быть уже объявлены выше в файле.
                if tokens.len() < 4 {
                    return Err("door: expected: door <lock> <tile> <open-tile>".into());
                }
                let lock = tokens[1].clone();
                if lock.is_empty() {
                    return Err("door: lock name must not be empty".into());
                }
                let tile = resolve_tile(&tokens[2], &tiles)
                    .ok_or_else(|| format!("door: unknown tile '{}'", tokens[2]))?;
                let open_tile = resolve_tile(&tokens[3], &tiles)
                    .ok_or_else(|| format!("door: unknown open tile '{}'", tokens[3]))?;
                doors.push(DoorDef {
                    lock,
                    tile,
                    open_tile,
                });
            }
            other => {
                return Err(format!("unknown directive '{}'", other));
            }
        }
    }

    // --- Финальные проверки обязательных полей ---
    let width = width.ok_or("missing 'size' directive")?;
    let height = height.ok_or("missing 'size' directive")?;
    let map_rows = map_rows.ok_or("missing 'map' block")?;
    if tiles.is_empty() {
        return Err("no tiles defined".into());
    }
    let player_id = player_id.ok_or("no entity marked 'player'")?;

    // Двери: закрытый тайл должен быть непроходимым, открытый — проходимым;
    // один тайл не может быть дверью с двумя разными замками.
    for (i, d) in doors.iter().enumerate() {
        if d.tile == d.open_tile {
            return Err("door: tile and open-tile must differ".into());
        }
        let closed = &tiles[d.tile as usize];
        let open = &tiles[d.open_tile as usize];
        if closed.walkable {
            return Err(format!("door: tile '{}' must be solid", closed.name));
        }
        if !open.walkable {
            return Err(format!("door: open tile '{}' must be walkable", open.name));
        }
        if doors[..i].iter().any(|o| o.tile == d.tile) {
            return Err(format!("door: tile '{}' is already a door", closed.name));
        }
    }

    // Строим карту из ASCII-строк и приводим её к объявленному размеру.
    let map = GameMap::from_rows(&map_rows, &tiles);
    let map = normalize_map(map, width, height, &tiles);

    // Склеиваем скрипты в один исходник (модульность: несколько .lua-файлов).
    let script = if scripts.is_empty() {
        None
    } else {
        let mut joined = String::new();
        for (path, src) in &scripts {
            joined.push_str(&format!("-- [file: {}]\n{}\n", path, src));
        }
        Some(joined)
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

/// Разбирает директиву `tile <id> <символ> <цвет> [walk|solid] [see|opaque] [soft|wet|stone]`.
fn parse_tile(tokens: &[String]) -> Result<TileDef, String> {
    if tokens.len() < 5 {
        return Err("tile: expected: tile <id> <symbol> <color> [walk|solid] [see|opaque] [soft|wet|stone]".into());
    }
    let id = tokens[1].clone();
    // Символ — первый символ токена (ожидаем один печатный символ).
    let symbol = tokens[2]
        .chars()
        .next()
        .ok_or("tile: empty symbol")?;
    // Цвет разбираем по имени; неизвестное имя — ошибка.
    let color = color_by_name(&tokens[3])
        .ok_or_else(|| format!("tile: unknown color '{}'", tokens[3]))?;
    // Флаги поведения. По умолчанию тайл проходим, прозрачен и каменный.
    let mut walkable = true;
    let mut transparent = true;
    let mut surface = Surface::default();
    for t in &tokens[4..] {
        match t.as_str() {
            "walk" => walkable = true,
            "solid" => walkable = false,
            "see" => transparent = true,
            "opaque" => transparent = false,
            // Поверхность (звук шага): камень по умолчанию.
            "soft" => surface = Surface::Soft,
            "wet" => surface = Surface::Wet,
            "stone" => surface = Surface::Stone,
            other => return Err(format!("tile: unknown flag '{}'", other)),
        }
    }
    Ok(TileDef {
        symbol,
        color,
        walkable,
        transparent,
        surface,
        name: id,
    })
}

/// Определяет индекс тайла по строке: сначала как число, потом как имя.
///
/// Возвращает `None`, если тайл с таким именем/индексом не найден.
fn resolve_tile(s: &str, tiles: &[TileDef]) -> Option<u16> {
    // Сначала пробуем разобрать как числовой индекс.
    if let Ok(n) = s.parse::<usize>() {
        if n < tiles.len() {
            return Some(n as u16);
        }
    }
    // Затем ищем по имени тайла.
    tiles
        .iter()
        .position(|t| t.name == s)
        .map(|i| i as u16)
}

/// Разбирает директиву `entity <тайл> <имя> <x> <y> [флаги...]`.
///
/// Возвращает сущность, признак «это игрок» (чтобы вызывающий код запомнил
/// `player_id`), рецепт экипировки (`equip slot <слот>`) и описание ключа
/// (`key <замок>`), если они заданы.
///
/// У экипируемого предмета флаги `atk`/`def`/`hp` — это **бонусы** рецепта, а не
/// характеристики сущности: у предмета-экипируемого на карте атака/защита не
/// нужны (он не атакует), поэтому сущности ставятся нулевые.
fn parse_entity(
    tokens: &[String],
    id: u32,
    tiles: &[TileDef],
) -> Result<(Entity, bool, Option<EquipRecipe>, Option<KeyDef>, Option<ScrollDef>), String> {
    if tokens.len() < 5 {
        return Err(
            "entity: expected: entity <tile_id|tile_name> <name> <x> <y> [hp N] [atk N] [def N] [player] [item] [hostile] [heal N] [key <lock>] [scroll <heal|fireball|teleport> [N]] [equip slot <weapon|armor|trinket>]"
                .into(),
        );
    }
    // Тайл можно указать именем или числовым индексом.
    let tile_id = resolve_tile(&tokens[1], tiles)
        .ok_or_else(|| format!("entity: unknown tile '{}'", tokens[1]))?;
    let name = tokens[2].clone();
    let x: i32 = tokens[3]
        .parse()
        .map_err(|_| "entity: x must be an integer")?;
    let y: i32 = tokens[4]
        .parse()
        .map_err(|_| "entity: y must be an integer")?;

    // Числовые значения собираем в отдельные переменные: для экипируемого
    // предмета `atk`/`def`/`hp` станут бонусами рецепта, для остальных —
    // характеристиками сущности. Решаем в конце, зная флаг `equip`.
    let mut hp_val: Option<i32> = None;
    let mut max_hp_val: Option<i32> = None;
    let mut atk_val: i32 = 0;
    let mut def_val: i32 = 0;
    let mut is_player = false;
    let mut is_item = false;
    let mut heal_val: Option<i32> = None;
    let mut key_lock: Option<String> = None;
    // Свиток: имя эффекта и необязательный параметр (сила: HP или радиус).
    let mut scroll_name: Option<String> = None;
    let mut scroll_power: Option<i32> = None;
    let mut ai = Ai::Static;
    let mut is_equip = false;
    let mut equip_slot: Option<EquipSlot> = None;

    // Разбираем именованные флаги после координат.
    let mut k = 5;
    while k < tokens.len() {
        match tokens[k].as_str() {
            "hp" => {
                hp_val = Some(
                    tokens
                        .get(k + 1)
                        .and_then(|v| v.parse().ok())
                        .ok_or("entity: hp needs a value")?,
                );
                k += 2;
            }
            "max_hp" => {
                max_hp_val = Some(
                    tokens
                        .get(k + 1)
                        .and_then(|v| v.parse().ok())
                        .ok_or("entity: max_hp needs a value")?,
                );
                k += 2;
            }
            "atk" | "attack" => {
                atk_val = tokens
                    .get(k + 1)
                    .and_then(|v| v.parse().ok())
                    .ok_or("entity: atk needs a value")?;
                k += 2;
            }
            "def" | "defense" => {
                def_val = tokens
                    .get(k + 1)
                    .and_then(|v| v.parse().ok())
                    .ok_or("entity: def needs a value")?;
                k += 2;
            }
            "player" => {
                is_player = true;
                k += 1;
            }
            "item" => {
                is_item = true;
                k += 1;
            }
            "hostile" => {
                ai = Ai::Hostile;
                k += 1;
            }
            "heal" => {
                let v: i32 = tokens
                    .get(k + 1)
                    .and_then(|v| v.parse().ok())
                    .ok_or("entity: heal needs a value")?;
                if v < 0 {
                    return Err("entity: heal must not be negative".into());
                }
                heal_val = Some(v);
                k += 2;
            }
            "key" => {
                let lock = tokens
                    .get(k + 1)
                    .ok_or("entity: key needs a lock name")?
                    .clone();
                if lock.is_empty() {
                    return Err("entity: key lock must not be empty".into());
                }
                key_lock = Some(lock);
                k += 2;
            }
            "scroll" => {
                // scroll <heal|fireball|teleport> [N] — эффект свитка.
                // N обязателен для heal (сколько HP) и fireball (радиус).
                let effect = tokens
                    .get(k + 1)
                    .ok_or("entity: scroll needs an effect (heal|fireball|teleport)")?
                    .clone();
                // Параметр ищем только если следующий токен — неотрицательное
                // число (иначе это следующий флаг, например `item`).
                let power: Option<i32> = tokens
                    .get(k + 2)
                    .and_then(|v| v.parse().ok())
                    .filter(|v: &i32| *v >= 0);
                crate::scroll::ScrollEffect::by_name(&effect, power).ok_or_else(|| {
                    if matches!(effect.as_str(), "heal" | "fireball") {
                        format!(
                            "entity: scroll '{}' needs a power value (e.g. scroll {} 5)",
                            effect, effect
                        )
                    } else {
                        format!(
                            "entity: unknown scroll effect '{}'; available: heal, fireball, teleport",
                            effect
                        )
                    }
                })?;
                scroll_name = Some(effect);
                scroll_power = power;
                // Сдвигаемся на имя эффекта + параметр (если он был).
                k += if power.is_some() { 3 } else { 2 };
            }
            "equip" => {
                is_equip = true;
                k += 1;
            }
            "slot" => {
                let slot_name = tokens
                    .get(k + 1)
                    .ok_or("entity: slot needs a value (weapon|armor|trinket)")?;
                equip_slot = Some(
                    EquipSlot::by_name(slot_name)
                        .ok_or_else(|| format!("entity: unknown slot '{}'", slot_name))?,
                );
                k += 2;
            }
            other => return Err(format!("entity: unknown flag '{}'", other)),
        }
    }

    // Экипируемый предмет: нужен и флаг `equip`, и указанный слот.
    let recipe = if is_equip {
        let slot = equip_slot
            .ok_or("entity: equip requires 'slot <weapon|armor|trinket>'")?;
        Some(EquipRecipe {
            name: name.clone(),
            tile: tile_id,
            slot,
            atk_bonus: atk_val,
            def_bonus: def_val,
            hp_bonus: hp_val.unwrap_or(0),
        })
    } else {
        if equip_slot.is_some() {
            return Err("entity: 'slot' requires the 'equip' flag".into());
        }
        None
    };

    // `heal` имеет смысл только у подбираемых предметов (зелий).
    if heal_val.is_some() && !is_item {
        return Err("entity: 'heal' requires the 'item' flag".into());
    }
    let heal = heal_val.unwrap_or(0);

    // Ключ — тоже только подбираемый предмет.
    if key_lock.is_some() && !is_item {
        return Err("entity: 'key' requires the 'item' flag".into());
    }
    let key_def = key_lock.map(|lock| KeyDef {
        name: name.clone(),
        lock,
    });

    // Свиток — одноразовый подбираемый предмет с эффектом.
    if scroll_name.is_some() && !is_item {
        return Err("entity: 'scroll' requires the 'item' flag".into());
    }
    let scroll_def = scroll_name.map(|effect_name| ScrollDef {
        name: name.clone(),
        effect: crate::scroll::ScrollEffect::by_name(&effect_name, scroll_power)
            .expect("scroll effect validated during flag parsing"),
    });

    // Характеристики сущности: у экипируемого предмета атаки/защиты нет.
    let (hp, max_hp, attack, defense) = if recipe.is_some() {
        (1, 1, 0, 0)
    } else {
        let hp = hp_val.unwrap_or(1);
        let max_hp = max_hp_val.unwrap_or(hp);
        (hp, max_hp, atk_val, def_val)
    };

    let e = Entity {
        id,
        tile: tile_id,
        x,
        y,
        hp,
        max_hp,
        attack,
        defense,
        name,
        is_player,
        is_item,
        heal,
        ai,
    };
    Ok((e, is_player, recipe, key_def, scroll_def))
}

/// Разбивает строку на токены по пробелам, уважая двойные кавычки.
///
/// Кавычки нужны для значений с пробелами (например, `game "My Game"`).
/// Сами кавычки в токены не попадают.
fn tokenize(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false; // находимся ли внутри кавычек
    let mut has_token = false; // накоплен ли текущий токен
    for ch in line.chars() {
        match ch {
            // Кавычка переключает режим «в кавычках / вне кавычек».
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            // Пробел вне кавычек завершает текущий токен.
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    tokens.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            // Обычный символ — добавляем к текущему токену.
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        tokens.push(cur);
    }
    tokens
}

/// Снимает обрамляющие двойные кавычки со строки, если они есть.
fn strip_quotes(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// Приводит карту к объявленным `width`/`height`, добирая недостающие клетки
/// первым проходимым тайлом (пол).
///
/// Это нужно, чтобы строки карты могли быть короче объявленной ширины, а
/// сетка всё равно соответствовала директиве `size`.
fn normalize_map(map: GameMap, width: usize, height: usize, tiles: &[TileDef]) -> GameMap {
    // Тайл-заполнитель: первый проходимый (обычно пол), иначе тайл 0.
    let fill = tiles
        .iter()
        .position(|t| t.walkable)
        .unwrap_or(0) as u16;
    let mut out = GameMap::new(width, height, fill);
    // Копируем исходные клетки в пределах их размеров.
    for y in 0..height.min(map.height) {
        for x in 0..width.min(map.width) {
            out.set(x as i32, y as i32, map.tile_at(x as i32, y as i32));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_game() {
        // Собираем минимальный .rgl из строк (чтобы избежать проблем с
        // raw-строками, содержащими кавычки и решётки).
        let src = [
            "game \"Test\"",
            "size 5 4",
            "vision 4",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile goblin g red walk see",
            "tile gold  $ gold walk see",
            "map {",
            "\"#####\"",
            "\"#@.($\"",
            "\"#..g#\"",
            "\"#####\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity gold Gold 3 1 item",
        ]
        .join("\n");
        let def = parse(&src).expect("parse");
        // Проверяем, что все поля разобраны корректно.
        assert_eq!(def.name, "Test");
        assert_eq!(def.width, 5);
        assert_eq!(def.height, 4);
        assert_eq!(def.tiles.len(), 5);
        assert_eq!(def.entities.len(), 2);
        assert_eq!(def.player_id, 1);
    }

    /// Минимальный .rgl для тестов директивы `script` (без сущностей-монстров).
    fn script_test_src() -> String {
        [
            "game \"Script test\"",
            "size 3 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "map {",
            "\"###\"",
            "\"#.#\"",
            "\"###\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 1 def 0 player",
            "script \"game.lua\"",
        ]
        .join("\n")
    }

    #[test]
    fn script_directive_without_base_fails() {
        // Без базового каталога относительный путь к скрипту не разрешить.
        let err = parse(&script_test_src()).expect_err("script без базы должен падать");
        assert!(err.contains("базового каталога"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn script_directive_reads_file() {
        // Временный каталог: game.lua + game.rgl.
        let dir = std::env::temp_dir().join("rl_parser_script_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("game.lua"), "function on_start(world) world.say('hi') end")
            .unwrap();

        let def = parse_with_base(&script_test_src(), Some(dir.as_path())).expect("parse");
        let src = def.script.expect("скрипт должен быть загружен");
        assert!(src.contains("on_start"), "содержимое скрипта потеряно: {}", src);

        // Модульность: несколько директив script склеиваются в один исходник.
        std::fs::write(dir.join("extra.lua"), "function on_turn(world) end")
            .unwrap();
        let doubled = script_test_src() + "\nscript \"extra.lua\"";
        let def2 = parse_with_base(&doubled, Some(dir.as_path()))
            .expect("две директивы script — модульность");
        let src2 = def2.script.expect("оба скрипта загружены");
        assert!(src2.contains("[file: game.lua]"), "нет заголовка game.lua");
        assert!(src2.contains("[file: extra.lua]"), "нет заголовка extra.lua");
        assert!(src2.contains("on_start") && src2.contains("on_turn"));
        // Порядок объявления сохраняется: game.lua раньше extra.lua.
        let pos_a = src2.find("on_start").unwrap();
        let pos_b = src2.find("on_turn").unwrap();
        assert!(pos_a < pos_b, "порядок скриптов нарушен");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_directive_parses() {
        // Директива theme задаёт цветовую тему; неизвестная — ошибка.
        let src = [
            "game \"Theme test\"",
            "size 3 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "map {",
            "\"###\"",
            "\"#.#\"",
            "\"###\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 1 def 0 player",
            "theme day",
        ]
        .join("\n");
        let def = parse(&src).expect("parse");
        assert_eq!(def.theme.name, "day");
        assert_eq!(def.theme, crate::ui::Theme::day());

        let bad = src.replace("theme day", "theme rainbow");
        let err = parse(&bad).expect_err("неизвестная тема — ошибка");
        assert!(err.contains("unknown theme"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn tile_surface_flags_parse() {
        // Флаги поверхностей: soft/wet/stone; по умолчанию — камень.
        let src = [
            "game \"Surface test\"",
            "size 3 3",
            "tile floor . gray walk see",
            "tile moss  , green walk see soft",
            "tile water ~ blue walk see wet",
            "tile wall  # dark_gray solid opaque stone",
            "tile hero  @ yellow walk see",
            "map {",
            "\"###\"",
            "\"#.#\"",
            "\"###\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 1 def 0 player",
        ]
        .join("\n");
        let def = parse(&src).expect("parse");
        assert_eq!(def.tiles[0].surface, Surface::Stone);
        assert_eq!(def.tiles[1].surface, Surface::Soft);
        assert_eq!(def.tiles[2].surface, Surface::Wet);
        assert_eq!(def.tiles[3].surface, Surface::Stone);

        let bad = src.replace("see soft", "see squishy");
        let err = parse(&bad).expect_err("неизвестный флаг — ошибка");
        assert!(err.contains("unknown flag"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn equip_entity_creates_recipe() {
        // Экипируемый предмет: флаг `equip` + слот + бонусы.
        let src = [
            "game \"Equip test\"",
            "size 5 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile sword / gray walk see",
            "map {",
            "\"#####\"",
            "\"#@.($\"",
            "\"#####\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity sword Sword 2 1 item equip slot weapon atk 2",
        ]
        .join("\n");
        let def = parse(&src).expect("parse");
        // Рецепт завёлся: имя, слот, бонус атаки.
        assert_eq!(def.equip.len(), 1);
        let r = &def.equip[0];
        assert_eq!(r.name, "Sword");
        assert_eq!(r.slot, crate::equipment::EquipSlot::Weapon);
        assert_eq!(r.atk_bonus, 2);
        assert_eq!(r.def_bonus, 0);
        // Сущность-предмет на карте: экипируемый, но без атаки/защиты.
        let sword = def.entities.iter().find(|e| e.name == "Sword").unwrap();
        assert!(sword.is_item);
        assert_eq!(sword.attack, 0);
        assert_eq!(sword.defense, 0);
    }

    #[test]
    fn equip_slot_and_flag_validation() {
        let base: Vec<String> = vec![
            "game \"Equip test\"".into(),
            "size 5 3".into(),
            "tile floor . gray walk see".into(),
            "tile wall  # dark_gray solid opaque".into(),
            "tile hero  @ yellow walk see".into(),
            "tile sword / gray walk see".into(),
            "map {".into(),
            "\"#####\"".into(),
            "\"#@.($\"".into(),
            "\"#####\"".into(),
            "}".into(),
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player".into(),
        ];
        // `equip` без `slot` — ошибка.
        let mut no_slot = base.clone();
        no_slot.push("entity sword Sword 2 1 item equip".into());
        let err = parse(&no_slot.join("\n")).expect_err("equip без slot должен падать");
        assert!(err.contains("slot"), "непонятная ошибка: {}", err);

        // `slot` без `equip` — ошибка.
        let mut no_equip = base.clone();
        no_equip.push("entity sword Sword 2 1 item slot weapon".into());
        let err = parse(&no_equip.join("\n")).expect_err("slot без equip должен падать");
        assert!(err.contains("equip"), "непонятная ошибка: {}", err);

        // Неизвестный слот — ошибка.
        let mut bad_slot = base;
        bad_slot.push("entity sword Sword 2 1 item equip slot shield".into());
        let err = parse(&bad_slot.join("\n")).expect_err("неизвестный слот должен падать");
        assert!(err.contains("unknown slot"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn heal_flag_sets_item_heal() {
        // Лечебный предмет: `item heal N` — значение лечения на сущности.
        let src = [
            "game \"Heal test\"",
            "size 5 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile potion ! magenta walk see",
            "map {",
            "\"#####\"",
            "\"#@.(!$\"",
            "\"#####\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity potion Potion 2 1 item heal 5",
        ]
        .join("\n");
        let def = parse(&src).expect("parse");
        let potion = def.entities.iter().find(|e| e.name == "Potion").unwrap();
        assert!(potion.is_item);
        assert_eq!(potion.heal, 5);
        // Обычный предмет без флага heal — 0.
        assert_eq!(def.entities.iter().find(|e| e.is_player).unwrap().heal, 0);
    }

    #[test]
    fn heal_requires_item_and_is_non_negative() {
        let base = [
            "game \"Heal test\"",
            "size 5 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile goblin g red walk see",
            "map {",
            "\"#####\"",
            "\"#@.(!$\"",
            "\"#####\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
        ];
        // `heal` без `item` — ошибка.
        let mut no_item: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        no_item.push("entity goblin Goblin 2 1 heal 5".into());
        let err = parse(&no_item.join("\n")).expect_err("heal без item должен падать");
        assert!(err.contains("item"), "непонятная ошибка: {}", err);

        // Отрицательное лечение — ошибка.
        let mut negative: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        negative.push("entity goblin Goblin 2 1 item heal -3".into());
        let err = parse(&negative.join("\n")).expect_err("heal < 0 должен падать");
        assert!(err.contains("negative"), "непонятная ошибка: {}", err);
    }

    /// Карта с запертой дверью: `#@k+..` — ключ в (2,1), дверь в (3,1).
    fn door_test_src() -> String {
        [
            "game \"Door test\"",
            "size 7 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile door  + brown solid opaque",
            "tile open  / light_gray walk see",
            "tile key   k gold walk see",
            "map {",
            "\"#######\"",
            "\"#@k+..#\"",
            "\"#######\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity key RedKey 2 1 item key red",
            "door red door open",
        ]
        .join("\n")
    }

    #[test]
    fn door_directive_and_key_flag_parse() {
        // Директива `door` и флаг `key` заводят описания в GameDef.
        let def = parse(&door_test_src()).expect("parse");
        assert_eq!(def.doors.len(), 1);
        assert_eq!(def.doors[0].lock, "red");
        assert_eq!(def.doors[0].tile, 3, "тайл закрытой двери");
        assert_eq!(def.doors[0].open_tile, 4, "тайл открытой двери");
        assert_eq!(def.keys.len(), 1);
        assert_eq!(def.keys[0].name, "RedKey");
        assert_eq!(def.keys[0].lock, "red");
        // Ключ — подбираемый предмет.
        let key = def.entities.iter().find(|e| e.name == "RedKey").unwrap();
        assert!(key.is_item);
        // Игра без дверей и ключей.
        let plain = door_test_src()
            .replace("entity key RedKey 2 1 item key red\n", "")
            .replace("door red door open", "");
        let def2 = parse(&plain).expect("parse без ключей");
        assert!(def2.keys.is_empty());
        assert!(def2.doors.is_empty());
    }

    #[test]
    fn door_validation() {
        let base = door_test_src();
        // Закрытая дверь должна быть непроходимой.
        let bad = base.replace("tile door  + brown solid opaque", "tile door  + brown walk opaque");
        let err = parse(&bad).expect_err("проходимая дверь должна падать");
        assert!(err.contains("must be solid"), "непонятная ошибка: {}", err);
        // Открытая дверь должна быть проходимой.
        let bad = base.replace("tile open  / light_gray walk see", "tile open  / light_gray solid see");
        let err = parse(&bad).expect_err("непроходимая открытая дверь должна падать");
        assert!(err.contains("must be walkable"), "непонятная ошибка: {}", err);
        // Тайлы двери должны различаться (закрытая = открытая).
        let bad = base.replace("door red door open", "door red 3 3");
        let err = parse(&bad).expect_err("одинаковые тайлы двери должны падать");
        assert!(err.contains("must differ"), "непонятная ошибка: {}", err);
        // Один тайл — только одна дверь.
        let bad = base.replace("door red door open", "door red door open\ndoor blue door open");
        let err = parse(&bad).expect_err("двойное объявление двери должно падать");
        assert!(err.contains("already a door"), "непонятная ошибка: {}", err);
        // Неизвестный тайл.
        let bad = base.replace("door red door open", "door red door chest");
        let err = parse(&bad).expect_err("неизвестный тайл должен падать");
        assert!(err.contains("unknown"), "непонятная ошибка: {}", err);
        // Недостаточно аргументов.
        let bad = base.replace("door red door open", "door red door");
        let err = parse(&bad).expect_err("дверь без открытого тайла должна падать");
        assert!(err.contains("door:"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn key_requires_item_flag() {
        // `key` — только у подбираемого предмета.
        let src = [
            "game \"Key test\"",
            "size 5 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile goblin g red walk see",
            "map {",
            "\"#####\"",
            "\"#@.g#\"",
            "\"#####\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity goblin Goblin 2 1 key red",
        ]
        .join("\n");
        let err = parse(&src).expect_err("key без item должен падать");
        assert!(err.contains("item"), "непонятная ошибка: {}", err);

        // `key` без имени замка.
        let src2 = src.replace("entity goblin Goblin 2 1 key red", "entity goblin Goblin 2 1 item key");
        let err = parse(&src2).expect_err("key без замка должен падать");
        assert!(err.contains("lock"), "непонятная ошибка: {}", err);
    }

    /// Минимальный `.rgl` со свитками всех трёх эффектов.
    fn scroll_test_src() -> String {
        [
            "game \"Scroll test\"",
            "size 7 3",
            "tile floor . gray walk see",
            "tile wall  # dark_gray solid opaque",
            "tile hero  @ yellow walk see",
            "tile goblin g red walk see",
            "tile scroll s cyan walk see",
            "map {",
            "\"#######\"",
            "\"#@..g.s\"",
            "\"#######\"",
            "}",
            "entity hero Hero 1 1 hp 10 atk 3 def 1 player",
            "entity goblin Goblin 4 1 hp 4 atk 2 def 0 hostile",
            "entity scroll HealScroll 6 1 item scroll heal 5",
            "entity scroll FireScroll 6 2 item scroll fireball 2",
            "entity scroll WarpScroll 6 2 item scroll teleport",
        ]
        .join("\n")
    }

    #[test]
    fn scroll_flag_parses_effects() {
        // Флаг `scroll` заводят описания свитков в GameDef.
        let def = parse(&scroll_test_src()).expect("parse");
        assert_eq!(def.scrolls.len(), 3);
        assert_eq!(def.scrolls[0].name, "HealScroll");
        assert_eq!(def.scrolls[0].effect, crate::scroll::ScrollEffect::Heal { power: 5 });
        assert_eq!(def.scrolls[1].name, "FireScroll");
        assert_eq!(def.scrolls[1].effect, crate::scroll::ScrollEffect::Fireball { power: 2 });
        assert_eq!(def.scrolls[2].name, "WarpScroll");
        assert_eq!(def.scrolls[2].effect, crate::scroll::ScrollEffect::Teleport);
        // Свитки — подбираемые предметы.
        for e in def.entities.iter().filter(|e| e.name.ends_with("Scroll")) {
            assert!(e.is_item, "{} должен быть предметом", e.name);
        }
        // Игра без свитков.
        let plain = scroll_test_src()
            .replace("entity scroll HealScroll 6 1 item scroll heal 5\n", "")
            .replace("entity scroll FireScroll 6 2 item scroll fireball 2\n", "")
            .replace("entity scroll WarpScroll 6 2 item scroll teleport", "");
        let def2 = parse(&plain).expect("parse без свитков");
        assert!(def2.scrolls.is_empty());
    }

    #[test]
    fn scroll_validation() {
        let base = scroll_test_src();
        // `scroll` — только у подбираемого предмета.
        let bad = base.replace(
            "entity scroll HealScroll 6 1 item scroll heal 5",
            "entity goblin Goblin 6 1 scroll heal 5",
        );
        let err = parse(&bad).expect_err("scroll без item должен падать");
        assert!(err.contains("item"), "непонятная ошибка: {}", err);
        // Неизвестный эффект.
        let bad = base.replace("scroll heal 5", "scroll lightning 5");
        let err = parse(&bad).expect_err("неизвестный эффект должен падать");
        assert!(err.contains("unknown scroll effect"), "непонятная ошибка: {}", err);
        // heal/fireball без параметра силы.
        let bad = base.replace("scroll heal 5", "scroll heal");
        let err = parse(&bad).expect_err("heal без силы должен падать");
        assert!(err.contains("power"), "непонятная ошибка: {}", err);
        let bad = base.replace("scroll fireball 2", "scroll fireball");
        let err = parse(&bad).expect_err("fireball без силы должен падать");
        assert!(err.contains("power"), "непонятная ошибка: {}", err);
        // Отрицательная сила — не параметр эффекта (а следующий флаг/конец).
        let bad = base.replace("scroll heal 5", "scroll heal -5");
        let err = parse(&bad).expect_err("отрицательная сила должна падать");
        assert!(err.contains("power"), "непонятная ошибка: {}", err);
    }
}