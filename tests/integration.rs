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
