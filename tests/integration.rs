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