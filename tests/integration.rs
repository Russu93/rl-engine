//! Сквозной (интеграционный) тест: разбирает пример игры, упаковывает и
//! распаковывает её ресурсы и прогоняет headless-симуляцию скомпилированной
//! игровой логики.
//!
//! Тест проверяет весь конвейер без настоящего терминала: парсинг `.rgl` →
//! бинарный pack → игровой цикл.

use rl_engine::game::Game;
use rl_engine::rlc::parser;
use rl_engine::term::Input;

/// Путь к примеру игры `examples/tiny_dungeon.rgl` относительно корня крейта.
fn example_path() -> String {
    format!("{}/examples/tiny_dungeon.rgl", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn example_game_parses_packs_and_simulates() {
    // Читаем и разбираем пример игры.
    let src = std::fs::read_to_string(example_path()).expect("read example");
    let def = parser::parse(&src).expect("parse example");

    // Базовые проверки разбора.
    assert_eq!(def.name, "Tiny Dungeon");
    assert_eq!((def.width, def.height), (40, 15));
    assert!(!def.entities.is_empty());

    // Ресурсы должны пережить бинарный round-trip без потерь.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.entities.len(), def.entities.len());
    assert_eq!(back.map.tiles, def.map.tiles);

    // Прогоняем игру headless: игрок блуждает, монстры ходят, паники нет.
    let mut game = Game::new(def);
    let dirs = [Input::Up, Input::Down, Input::Left, Input::Right, Input::Wait];
    // Детерминированный псевдослучайный ход (линейный конгруэнтный генератор),
    // чтобы тест был воспроизводимым.
    let mut seed: u32 = 12345;
    for _ in 0..2000 {
        if game.over {
            break; // игра завершилась — дальше делать нечего
        }
        // Простое детерминированное псевдослучайное блуждание.
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let input = dirs[(seed / 7 % dirs.len() as u32) as usize];
        game.step(input);

        // Инварианты должны выполняться каждый ход: игрок в границах карты.
        let p = game.player();
        assert!(p.x >= 0 && p.y >= 0);
        assert!((p.x as usize) < game.def.width);
        assert!((p.y as usize) < game.def.height);
    }
    // Симуляция либо завершилась победой/поражением, либо игрок всё ещё жив
    // и в границах. Проверяем только отсутствие выхода за разумные пределы.
    assert!(game.player().x.abs() < 1000);
}

#[test]
fn collecting_all_gold_wins() {
    // крошечная карта ручной сборки, где герой может свободно собрать всё золото.
    let src = [
        "game \"Win test\"",
        "size 5 3",
        "vision 5",
        "victory collect",
        "tile floor . gray walk see",
        "tile wall  # dark_gray solid opaque",
        "tile hero  @ yellow walk see",
        "tile gold  $ gold walk see",
        "map {",
        "\"#####\"",
        "\"#@$.#\"",
        "\"#####\"",
        "}",
        "entity hero Hero 1 1 hp 10 atk 1 def 0 player",
        "entity gold Gold 3 1 item",
    ]
    .join("\n");

    let def = parser::parse(&src).expect("parse");
    let mut game = Game::new(def);
    // Герой в (1,1), золото в (3,1): два шага вправо, чтобы подобрать.
    game.step(Input::Right);
    game.step(Input::Right);
    assert!(game.over, "game should be over");
    assert!(game.won, "collecting all gold should win");
}

#[test]
fn script_demo_parses_packs_and_runs_lua() {
    // Демо с Lua-скриптом: парсим с базой, чтобы директива `script` нашла .lua.
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let path = base.join("script_demo.rgl");
    let src = std::fs::read_to_string(&path).expect("read script demo");

    let def = parser::parse_with_base(&src, Some(base.as_path())).expect("parse script demo");
    assert!(def.script.is_some(), "script directive should attach Lua source");

    // Round-trip pack/unpack должен сохранить скрипт без потерь.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.script, def.script);

    // Headless-прогон: обработчик on_start должен отработать и писать в журнал.
    let mut game = Game::new(def);
    assert!(
        game.log.iter().any(|m| m.contains("Скрипт активен")),
        "on_start handler should run and log a message"
    );

    // Несколько ходов не должны ломать игру со скриптом.
    for _ in 0..50 {
        if game.over {
            break;
        }
        game.step(Input::Wait);
    }
}

#[test]
fn inventory_demo_collects_into_slots() {
    // Сквозной прогон примера инвентаря: обходим все 12 предметов и проверяем,
    // что они стекнулись в 10 слотов и победа достигнута.
    let path = format!("{}/examples/inventory_demo.rgl", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(&path).expect("read inventory demo");
    let def = parser::parse(&src).expect("parse inventory demo");
    assert_eq!(def.name, "Inventory Demo");

    let mut game = Game::new(def);
    assert!(game.inventory().is_empty());

    // От (3,4): вверх до ряда y=2, вправо до x=20 (собираем верхний ряд),
    // вниз до ряда y=6, влево до x=5 (собираем нижний ряд).
    let mut moves: Vec<Input> = Vec::new();
    moves.extend(std::iter::repeat(Input::Up).take(2));     // (3,4) -> (3,2)
    moves.extend(std::iter::repeat(Input::Right).take(17)); // (3,2) -> (20,2)
    moves.extend(std::iter::repeat(Input::Down).take(4));   // (20,2) -> (20,6)
    moves.extend(std::iter::repeat(Input::Left).take(15));  // (20,6) -> (5,6)
    for dir in moves {
        if game.over {
            break;
        }
        game.step(dir);
    }

    assert!(game.over && game.won, "all items collected -> victory");
    // 12 предметов на карте, но 10 уникальных имён -> ровно 10 слотов.
    assert_eq!(game.inventory().len(), 10, "10 уникальных имён = 10 слотов");
    assert!(game.inventory().is_full());
    // Дубликаты стекнулись в один слот каждый.
    assert_eq!(game.inventory().count_of("Gold"), 2, "Gold x2 stacked");
    assert_eq!(game.inventory().count_of("Potion"), 2, "Potion x2 stacked");
    assert_eq!(game.inventory().count_of("Torch"), 1);
}
#[test]
fn equip_demo_picks_up_and_wears_gear() {
    // Пример экипировки: рецепты доезжают до pack/unpack, а герой может
    // подобрать меч и надеть его — атака растёт.
    let path = format!("{}/examples/equip_demo.rgl", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(&path).expect("read equip demo");
    let def = parser::parse(&src).expect("parse equip demo");
    assert_eq!(def.name, "Equip Demo");
    assert_eq!(def.equip.len(), 4, "Sword, Axe, Mail и Amulet");

    // Round-trip pack/unpack сохраняет рецепты.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.equip.len(), def.equip.len());
    assert_eq!(back.equip[0].name, "Sword");
    assert_eq!(back.equip[0].atk_bonus, 2);

    // В примере есть лечебные зелья: два Potion с heal=5, и это значение
    // переживает pack/unpack.
    let potions: Vec<_> = back.entities.iter().filter(|e| e.name == "Potion").collect();
    assert_eq!(potions.len(), 2, "два зелья в примере");
    assert!(potions.iter().all(|p| p.heal == 5), "у зелий heal=5");

    // Headless-прогон: от (2,2) до меча в (6,2) — четыре шага вправо.
    let mut game = Game::new(def);
    let base_atk = game.player().attack;
    for _ in 0..4 {
        game.step(Input::Right);
    }
    assert!(game.inventory().has("Sword"), "меч должен быть подобран");

    assert!(game.equip_item("Sword"));
    assert_eq!(game.player().attack, base_atk + 2, "меч даёт +2 к атаке");
    assert!(!game.inventory().has("Sword"));
    assert!(game.player().hp > 0, "герой должен остаться жив");
}

#[test]
fn door_demo_opens_locked_doors_with_keys() {
    // Пример ключей и дверей: цепочка из двух замков проходит целиком —
    // RedKey открывает первую дверь, BlueKey за ней вторую.
    let path = format!("{}/examples/door_demo.rgl", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(&path).expect("read door demo");
    let def = parser::parse(&src).expect("parse door demo");
    assert_eq!(def.name, "Door Demo");
    assert_eq!(def.doors.len(), 2, "две двери в примере");
    assert_eq!(def.keys.len(), 2, "два ключа в примере");

    // Round-trip pack/unpack сохраняет двери и ключи.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.doors.len(), 2);
    assert_eq!(back.doors[0].lock, "red");
    assert_eq!(back.keys[0].name, "RedKey");
    assert_eq!(back.keys[0].lock, "red");

    // Маршрут: RedKey (3,5) -> дверь red (8,5) -> BlueKey (12,6) -> дверь
    // blue (19,5). Каждая дверь открывается упором с подходящим ключом.
    let mut game = Game::new(def);
    let closed = game.def.map.tile_at(8, 5); // тайл закрытой двери red
    let open = game.def.tiles.iter().position(|t| t.name == "door_b").unwrap() as u16;

    // (2,3) -> (3,5): подбираем RedKey.
    for dir in [Input::Down, Input::Down, Input::Right] {
        game.step(dir);
    }
    assert!(game.inventory().has("RedKey"), "RedKey должен быть подобран");

    // (3,5) -> (7,5): подходим к первой двери.
    for _ in 0..4 {
        game.step(Input::Right);
    }
    assert_eq!(game.def.map.tile_at(8, 5), closed, "дверь red ещё закрыта");
    game.step(Input::Right); // упор в дверь: RedKey тратится, дверь открывается
    assert_eq!(game.def.map.tile_at(8, 5), open, "дверь red открылась");
    assert!(!game.inventory().has("RedKey"), "ключ потрачен");

    // Входим в (8,5) и идём к BlueKey в (12,6).
    for dir in [
        Input::Right, Input::Right, Input::Right, Input::Right, Input::Right,
        Input::Down,
    ] {
        game.step(dir);
    }
    assert!(game.inventory().has("BlueKey"), "BlueKey должен быть подобран");

    // Возвращаемся в ряд y=5 и открываем вторую дверь (19,5).
    game.step(Input::Up);
    for _ in 0..7 {
        game.step(Input::Right); // 6 шагов до (18,5), 7-й — упор в дверь
    }
    assert_eq!(game.def.map.tile_at(19, 5), open, "дверь blue открылась");
    assert!(!game.inventory().has("BlueKey"), "второй ключ потрачен");

    // Открытые клетки больше не считаются запертыми дверями: проход свободен.
    assert!(game.door_at(8, 5).is_none(), "первая дверь открыта");
    assert!(game.door_at(19, 5).is_none(), "вторая дверь открыта");
    assert!(game.player().hp > 0, "герой должен остаться жив");
}

#[test]
fn inventory_script_demo_uses_lua_inventory_api() {
    // Пример скрипта с рюкзаком: Lua читает инвентарь/экипировку/зелья и
    // действует командами (equip, drink, give, open_door) без ошибок.
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let src = std::fs::read_to_string(base.join("inventory_script_demo.rgl")).expect("read rgl");
    let def = parser::parse_with_base(&src, Some(base.as_path())).expect("parse rgl");
    assert_eq!(def.name, "Inventory Script Demo");
    assert!(def.script.is_some(), "Lua-скрипт должен подключиться");
    assert_eq!(def.doors.len(), 2, "две запертые двери");
    assert_eq!(def.equip.len(), 1, "экипируемый меч");

    let mut game = Game::new(def);
    assert!(
        game.log.iter().any(|m| m.contains("Скрипт активен")),
        "on_start не сработал: {:?}",
        game.log
    );

    // Клавиши скрипта ([i] рюкзак, [o] дверь, [u] снятие оружия) не должны падать.
    for key in ['i', 'o', 'u'] {
        game.on_key(Input::Char(key));
    }

    // Маршрут: 4 шага вниз (золото, зелье, меч) → наверх к ключу → вправо,
    // упор в первую дверь (скрипт не открывает её сам — открываем [o]).
    for _ in 0..4 {
        game.step(Input::Down);
    }
    // (3,6) -> (3,4) -> ключ RedKey в (5,4) -> упор в дверь (7,4).
    for dir in [
        Input::Up, Input::Up, Input::Right, Input::Right, Input::Right,
    ] {
        game.step(dir);
    }
    assert!(game.inventory().has("RedKey"), "ключ должен быть подобран");
    // Скрипт надевает меч командой world.equip — бонус атаки применён.
    assert!(
        game.equipment().is_worn(rl_engine::equipment::EquipSlot::Weapon),
        "скрипт должен надеть меч: {:?}",
        game.log
    );
    assert!(game.player().attack >= 6, "бонус меча должен расти: {:?}", game.log);

    // [o] — скрипт пробует открыть дверь справа: world.open_door тратит ключ.
    game.on_key(Input::Char('o'));
    let door_b = game
        .def
        .tiles
        .iter()
        .position(|t| t.name == "door_b")
        .expect("тайл door_b объявлен");
    assert_eq!(
        game.def.map.tile_at(7, 4) as usize,
        door_b,
        "дверь red должна открыться: {:?}",
        game.log
    );
    assert!(!game.inventory().has("RedKey"), "ключ потрачен на дверь");

    // Проходим в зону B и убиваем скелета: за убийство скрипт выдаёт кость.
    for dir in [
        Input::Right, Input::Right, Input::Right, Input::Right, Input::Down,
    ] {
        game.step(dir);
        if game.over {
            break;
        }
    }
    assert!(
        game.inventory().has("Bone"),
        "world.give должен положить кость в рюкзак: {:?}",
        game.log
    );
    let errors: Vec<&String> = game
        .log
        .iter()
        .filter(|m| m.contains("Ошибка скрипта") || m.contains("Скрипт не загружен"))
        .collect();
    assert!(errors.is_empty(), "ошибки Lua-скрипта: {:?}", errors);
    // Скрипт хотя бы раз сообщал про рюкзак.
    assert!(
        game.log.iter().any(|m| m.contains("Рюкзак")),
        "inv_report не отработал: {:?}",
        game.log
    );
}

#[test]
fn hollow_depths_parses_packs_and_runs_lua_without_errors() {
    // Большая игра-пример: 96x44, пять зон, 50 сущностей и Lua-логика.
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let path = base.join("hollow_depths.rgl");
    let src = std::fs::read_to_string(&path).expect("read hollow_depths.rgl");

    let def = parser::parse_with_base(&src, Some(base.as_path())).expect("parse hollow_depths");
    assert_eq!(def.name, "Hollow Depths");
    assert_eq!((def.width, def.height), (96, 44));
    assert!(def.script.is_some(), "Lua-скрипт должен подключиться");

    // Бинарный round-trip без потерь.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.entities.len(), def.entities.len());
    assert_eq!(back.map.tiles, def.map.tiles);
    assert_eq!(back.script, def.script);

    // Старт партии: обработчик on_start должен отработать и поприветствовать.
    let mut game = Game::new(def);
    assert!(
        game.log.iter().any(|m| m.contains("Полые Глубины принимают вас")),
        "on_start не сработал: {:?}",
        game.log
    );

    // Справка (h) и огненный шар (f) — обработчики on_key не должны падать.
    game.on_key(Input::Char('h'));
    game.on_key(Input::Char('f'));
    assert!(
        game.log.iter().any(|m| m.contains("Справка")),
        "on_key(h) не показал справку"
    );

    // Детерминированный случайный бой: блуждаем по подземелью и жмём
    // клавиши скрипта, пока партия не закончится (или не пройдёт 1500 ходов).
    let dirs = [Input::Up, Input::Down, Input::Left, Input::Right, Input::Wait];
    let mut seed: u32 = 0xC0FFEE;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..1500 {
        if game.over {
            break;
        }
        let r = next() % 20;
        let input = match r {
            0 => Input::Char('f'),
            1 => Input::Char('h'),
            _ => dirs[(next() as usize) % dirs.len()],
        };
        if matches!(input, Input::Char('f') | Input::Char('h')) {
            game.on_key(input);
        } else {
            game.step(input);
        }
    }

    // Ни одно событие Lua не должно завершиться ошибкой.
    let errors: Vec<&String> = game
        .log
        .iter()
        .filter(|m| m.contains("Ошибка скрипта") || m.contains("Скрипт не загружен"))
        .collect();
    assert!(errors.is_empty(), "ошибки Lua-скрипта: {:?}", errors);
}

#[test]
fn anton_legend_parses_packs_and_runs_lua() {
    // Шуточная игра-пример: 60x22, шесть зон, ключ-дверь, экипировка, свитки
    // и Lua-скрипт со всеми 17 событиями.
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let path = base.join("anton_legend.rgl");
    let src = std::fs::read_to_string(&path).expect("read anton_legend.rgl");

    let def = parser::parse_with_base(&src, Some(base.as_path())).expect("parse anton_legend");
    assert_eq!(def.name, "Онтон и волшебный мир дедлайнов");
    assert_eq!((def.width, def.height), (60, 22));
    assert!(def.script.is_some(), "Lua-скрипт должен подключиться");
    // Все возможности движка задействованы.
    assert_eq!(def.scrolls.len(), 4, "нужны свитки всех эффектов");
    assert_eq!(def.keys.len(), 1, "нужен ключ-роутер");
    assert_eq!(def.doors.len(), 1, "нужна запертая дверь");
    assert_eq!(def.equip.len(), 3, "три слота экипировки");
    assert!(def.entities.iter().any(|e| e.heal > 0), "нужны зелья-кофе");
    assert!(def.entities.iter().any(|e| e.name == "Скевоморф"), "нужен босс");
    // Поверхности: камень, трава (мягкая) и вода (влажная).
    assert!(def.tiles.iter().any(|t| t.surface == rl_engine::tile::Surface::Soft));
    assert!(def.tiles.iter().any(|t| t.surface == rl_engine::tile::Surface::Wet));

    // Бинарный round-trip без потерь.
    let bytes = rl_engine::pack::pack(&def);
    let back = rl_engine::pack::unpack(&bytes).expect("unpack");
    assert_eq!(back.entities.len(), def.entities.len());
    assert_eq!(back.map.tiles, def.map.tiles);
    assert_eq!(back.script, def.script);

    // Старт: on_start приветствует, справка (h) и шутка (t) не падают.
    let mut game = Game::new(def);
    assert!(
        game.log.iter().any(|m| m.contains("средневековье")),
        "on_start не сработал: {:?}",
        game.log
    );
    game.on_key(Input::Char('h'));
    game.on_key(Input::Char('t'));
    assert!(
        game.log.iter().any(|m| m.contains("Справка Онтона")),
        "on_key(h) не показал справку"
    );

    // Детерминированный бой: блуждаем и жмём клавиши скрипта до конца партии
    // (или 4000 ходов — с запасом на 10-минутную партию).
    let dirs = [Input::Up, Input::Down, Input::Left, Input::Right, Input::Wait];
    let mut seed: u32 = 0xA0F10C;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..4000 {
        if game.over {
            break;
        }
        let r = next() % 12;
        let input = match r {
            0 => Input::Char('t'),
            1 => Input::Char('i'),
            _ => dirs[(next() as usize) % dirs.len()],
        };
        if matches!(input, Input::Char('t') | Input::Char('i')) {
            game.on_key(input);
        } else {
            game.step(input);
        }
    }

    // Ни одно событие Lua не должно завершиться ошибкой.
    let errors: Vec<&String> = game
        .log
        .iter()
        .filter(|m| m.contains("Ошибка скрипта") || m.contains("Скрипт не загружен"))
        .collect();
    assert!(errors.is_empty(), "ошибки Lua-скрипта: {:?}", errors);
}

#[test]
fn example_maps_have_no_entity_symbols() {
    // Регрессия: символы тайлов сущностей не должны лежать в `map { ... }`.
    // Иначе после гибели врага или подбора предмета на карте остаётся
    // «неубираемый значок» — тайл сущности рисуется поверх пола.
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut checked = 0usize;
    for entry in std::fs::read_dir(base).expect("read examples") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rgl") {
            continue;
        }
        let src = std::fs::read_to_string(&path).expect("read rgl");
        // Тайл -> символ.
        let mut tile_sym: Vec<(String, char)> = Vec::new();
        for line in src.lines() {
            let mut it = line.split_whitespace();
            if it.next() == Some("tile") {
                if let (Some(name), Some(sym)) = (it.next(), it.next()) {
                    if let Some(c) = sym.chars().next() {
                        tile_sym.push((name.to_string(), c));
                    }
                }
            }
        }
        // Символы тайлов, используемых сущностями (двери-тайлы не считаем:
        // они legitimately стоят на карте).
        let mut entity_syms: Vec<char> = Vec::new();
        for line in src.lines() {
            let mut it = line.split_whitespace();
            if it.next() == Some("entity") {
                if let Some(tile) = it.next() {
                    if !tile.starts_with("door") {
                        if let Some((_, sym)) = tile_sym.iter().find(|(n, _)| n == tile) {
                            entity_syms.push(*sym);
                        }
                    }
                }
            }
        }
        // Строки карты.
        let in_map = src.contains("map {");
        if !in_map || entity_syms.is_empty() {
            continue;
        }
        checked += 1;
        let map_src: String = src
            .lines()
            .skip_while(|l| !l.starts_with("map {"))
            .skip(1)
            .take_while(|l| !l.starts_with('}'))
            .map(|l| l.trim().trim_matches('"').to_string())
            .collect();
        for sym in &entity_syms {
            assert!(
                !map_src.contains(*sym),
                "{}: символ тайла сущности '{}' остался на карте",
                path.display(),
                sym
            );
        }
    }
    assert!(checked >= 4, "проверено слишком мало примеров: {}", checked);
}
