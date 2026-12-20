//! Тесты скриптового ядра: загрузка, события, команды, песочница.

use super::types::{Command, EventArgs, WorldSnapshot};
use super::vm::{sfx_from_name, BLOCKED_GLOBALS, Script};
use crate::entity::{Ai, Entity};
use crate::map::GameMap;
use crate::sound::Sfx;
use crate::tile::{Color, TileDef};


    /// Тестовая карта 3x3 с рамкой из стен и полом внутри.
    fn test_map() -> (GameMap, Vec<TileDef>) {
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall")
                .walkable(false)
                .transparent(false),
        ];
        let rows = vec![
            "###".to_string(),
            "#.#".to_string(),
            "###".to_string(),
        ];
        (GameMap::from_rows(&rows, &tiles), tiles)
    }

    /// Тестовый «игрок» для снимков состояния.
    fn dummy_player() -> Entity {
        Entity {
            id: 1,
            tile: 0,
            x: 1,
            y: 1,
            hp: 10,
            max_hp: 10,
            attack: 3,
            defense: 1,
            name: "Hero".into(),
            is_player: true,
            is_item: false,
            heal: 0,
            ai: Ai::Static,
        }
    }

    fn snapshot<'a>(player: &'a Entity, ents: &'a [Entity]) -> WorldSnapshot<'a> {
        WorldSnapshot {
            turn: 0,
            width: 3,
            height: 3,
            player,
            entities: ents,
            items_left: 0,
            hostiles_left: 0,
        }
    }

    #[test]
    fn top_level_code_runs_on_load() {
        let (map, tiles) = test_map();
        let s = Script::new("counter = 41 + 1", &map, &tiles).expect("load");
        let v: i32 = s.lua.globals().get("counter").expect("global");
        assert_eq!(v, 42);
    }

    #[test]
    fn syntax_error_is_reported() {
        let (map, tiles) = test_map();
        let err = Script::new("function (", &map, &tiles).expect_err("must fail");
        assert!(err.contains("Lua"), "непонятная ошибка: {}", err);
    }

    #[test]
    fn missing_handler_is_noop() {
        let (map, tiles) = test_map();
        let s = Script::new("", &map, &tiles).expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect("no handler must not fail");
        assert!(s.take_commands().is_empty());
    }

    #[test]
    fn fire_captures_say_and_sfx_commands() {
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_pickup(world, item, x, y)
                world.say("поднято " .. item .. " в " .. x .. "," .. y)
                world.sfx("pickup")
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire(
            "on_pickup",
            &snapshot(&p, &ents),
            &EventArgs::Pickup { item: "Gold".into(), x: 1, y: 2 },
        )
        .expect("handler");
        let cmds = s.take_commands();
        assert_eq!(cmds.len(), 2, "ожидались say и sfx: {:?}", cmds);
        assert!(matches!(&cmds[0], Command::Say(m) if m == "поднято Gold в 1,2"));
        assert!(matches!(&cmds[1], Command::Sfx(Sfx::Pickup)));
        // После take_commands очередь пуста.
        assert!(s.take_commands().is_empty());
    }

    #[test]
    fn handler_error_is_caught() {
        let (map, tiles) = test_map();
        let s = Script::new("function on_start(world) error('boom') end", &map, &tiles)
            .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        let err = s
            .fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect_err("обработчик обязан выдать ошибку");
        assert!(err.contains("boom"), "ошибка потерялась: {}", err);
    }

    #[test]
    fn infinite_loop_is_interrupted() {
        let (map, tiles) = test_map();
        let s = Script::new(
            "function on_start(world) while true do end end",
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        let err = s
            .fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect_err("бесконечный цикл должен быть прерван");
        assert!(err.contains("инструкций"), "ошибка не про лимит: {}", err);
    }

    #[test]
    fn world_table_exposes_api_and_state() {
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_start(world)
                if type(world.say) ~= 'function' then error('нет world.say') end
                if type(world.tile) ~= 'function' then error('нет world.tile') end
                if type(world.spawn) ~= 'function' then error('нет world.spawn') end
                if world.turn ~= 0 then error('плохой turn') end
                if #world.entities ~= 1 then error('плохой список сущностей') end
                if world.player.name ~= 'Hero' then error('плохой игрок') end
                if world.tile(1, 1) ~= 'floor' then error('плохой тайл') end
                if world.tile(9, 9) ~= nil then error('тайл вне карты не nil') end
                if world.walkable(0, 0) then error('стена должна быть непросходимой') end
                if not world.walkable(1, 1) then error('пол должен быть проходимым') end
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect("проверка API world");
    }

    #[test]
    fn spawn_command_is_captured() {
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_start(world)
                world.spawn({ tile = 'goblin', x = 1, y = 1, hp = 5, hostile = true })
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect("handler");
        let cmds = s.take_commands();
        assert_eq!(cmds.len(), 1);
        match &cmds[0] {
            Command::Spawn(spec) => {
                assert_eq!(spec.tile, "goblin");
                assert_eq!((spec.x, spec.y), (1, 1));
                assert_eq!(spec.hp, 5);
                assert!(spec.hostile);
                // Имя по умолчанию — имя тайла.
                assert_eq!(spec.name, "goblin");
            }
            other => panic!("ожидался Spawn, получено: {:?}", other),
        }
    }

    #[test]
    fn unknown_sfx_name_is_error() {
        let (map, tiles) = test_map();
        let s = Script::new(
            "function on_start(world) world.sfx('что-то-не-то') end",
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        let err = s
            .fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect_err("неизвестный звук — ошибка");
        assert!(err.contains("звук"), "непонятная ошибка: {}", err);
        assert!(sfx_from_name("nope").is_none());
    }

    #[test]
    fn sandbox_blocks_dangerous_globals() {
        // Песочница: io/os/debug и загрузчики кода недоступны скрипту.
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_start(world)
                if io ~= nil or os ~= nil or debug ~= nil then
                    error('дыра в песочнице: io/os/debug')
                end
                if require ~= nil or load ~= nil or loadstring ~= nil or dofile ~= nil then
                    error('дыра в песочнице: загрузчик кода')
                end
                -- а обычный API и базовые функции на месте
                if type(world.say) ~= 'function' then error('нет world.say') end
                if type(print) ~= 'function' then error('print пропал') end
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire("on_start", &snapshot(&p, &ents), &EventArgs::None)
            .expect("песочница не должна мешать рабочему API");
        // И из Rust: заблокированные имена — nil.
        let g = s.lua.globals();
        for name in BLOCKED_GLOBALS {
            let v: mlua::Value = g.get(name).expect("чтение глобала");
            assert!(v.is_nil(), "глобал '{}' не заблокирован", name);
        }
    }

    #[test]
    fn enter_tile_event_carries_tile_name() {
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_enter_tile(world, tile, x, y)
                world.say("вошли на " .. tile .. " в " .. x .. "," .. y)
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        s.fire(
            "on_enter_tile",
            &snapshot(&p, &ents),
            &EventArgs::EnterTile { tile: "floor".into(), x: 1, y: 1 },
        )
        .expect("handler");
        let cmds = s.take_commands();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(&cmds[0], Command::Say(m) if m == "вошли на floor в 1,1"));
    }

    #[test]
    fn new_sfx_names_are_known() {
        assert_eq!(sfx_from_name("step_soft"), Some(Sfx::StepSoft));
        assert_eq!(sfx_from_name("step_wet"), Some(Sfx::StepWet));
        assert_eq!(sfx_from_name("wait"), Some(Sfx::Wait));
        assert_eq!(sfx_from_name("spell"), Some(Sfx::Spell));
    }
