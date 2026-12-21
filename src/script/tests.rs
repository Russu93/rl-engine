//! Тесты скриптового ядра: загрузка, события, команды, песочница.

use super::types::{Command, EventArgs, WorldSnapshot};
use super::vm::{sfx_from_name, BLOCKED_GLOBALS, Script};
use crate::entity::{Ai, Entity};
use crate::equipment::{EquipRecipe, EquipSlot, Equipment};
use crate::inventory::Inventory;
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
        // Инвентарь и экипировка нужны для таблиц `world.inventory` и
        // `world.equipment`; большинству тестов достаточно пустых. Утечка
        // мала и живёт до конца процесса теста.
        let inv: &'static Inventory = Box::leak(Box::new(Inventory::new(10)));
        let eq: &'static Equipment = Box::leak(Box::new(Equipment::new()));
        snapshot_with(player, ents, inv, eq)
    }

    /// Снимок мира с переданными инвентарём и экипировкой.
    fn snapshot_with<'a>(
        player: &'a Entity,
        ents: &'a [Entity],
        inv: &'a Inventory,
        eq: &'a Equipment,
    ) -> WorldSnapshot<'a> {
        WorldSnapshot {
            turn: 0,
            width: 3,
            height: 3,
            player,
            entities: ents,
            items_left: 0,
            hostiles_left: 0,
            inventory: inv,
            equipment: eq,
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
        assert_eq!(sfx_from_name("door"), Some(Sfx::Door));
    }

    /// Скрипт, который проверяет таблицы инвентаря/экипировки и зелий.
    const INVENTORY_CHECK: &str = r#"
        function on_start(world)
            if type(world.has) ~= 'function' then error('нет world.has') end
            if type(world.count) ~= 'function' then error('нет world.count') end
            if type(world.take) ~= 'function' then error('нет world.take') end
            if type(world.give) ~= 'function' then error('нет world.give') end
            if type(world.equip) ~= 'function' then error('нет world.equip') end
            if type(world.unequip) ~= 'function' then error('нет world.unequip') end
            if type(world.drink) ~= 'function' then error('нет world.drink') end
            if type(world.open_door) ~= 'function' then error('нет world.open_door') end
            -- инвентарь: два стека, вместимость 10
            if world.inventory.capacity ~= 10 then error('плохая вместимость') end
            if world.inventory.used ~= 2 then error('плохо занято: ' .. world.inventory.used) end
            if world.inventory.free ~= 8 then error('плохо свободно') end
            if world.inventory.full then error('пустой инвентарь не должен быть полным') end
            if #world.inventory.items ~= 2 then error('плохо стеков') end
            if world.inventory.items[1].name ~= 'Gold' then error('плохой первый стек') end
            if world.inventory.items[1].count ~= 3 then error('плохой размер стека') end
            if world.inventory.items[2].tile ~= 'floor' then error('плохой тайл стека') end
            -- чтение: has/count
            if not world.has('Gold') then error('Gold должен быть в инвентаре') end
            if world.has('Elixir') then error('Elixir не должен быть в инвентаре') end
            if world.count('Gold') ~= 3 then error('count Gold должен быть 3') end
            if world.count('Elixir') ~= 0 then error('count Elixir должен быть 0') end
            -- экипировка: надет меч
            if world.equipment.weapon == nil then error('меч не надет') end
            if world.equipment.weapon.name ~= 'Sword' then error('плохой меч') end
            if world.equipment.weapon.atk_bonus ~= 2 then error('плохой бонус атаки') end
            if world.equipment.armor ~= nil then error('пустой слот брони не nil') end
            if world.equipment.atk_bonus ~= 2 then error('плохой суммарный бонус') end
            -- зелья: только лечебные стеки
            if #world.potions ~= 1 then error('один лечебный стек: ' .. #world.potions) end
            if world.potions[1].name ~= 'Potion' then error('плохое зелье') end
            if world.potions[1].heal ~= 5 then error('плохое лечение') end
            if world.potions[1].count ~= 2 then error('плохое количество зелий') end
            -- у сущности есть поле heal
            if world.player.heal ~= 0 then error('у игрока не должно быть лечения') end
        end
    "#;

    /// Инвентарь: Gold x3 и Potion x2 (лечебный), надет меч Sword (+2 атк).
    fn inventory_fixture() -> (Inventory, Equipment) {
        let mut inv = Inventory::new(10);
        inv.add("Gold", 4, 3);
        inv.add("Potion", 0, 2); // тайл 0 = floor в тестовой карте
        let mut eq = Equipment::new();
        eq.equip(EquipRecipe {
            name: "Sword".into(),
            tile: 3,
            slot: EquipSlot::Weapon,
            atk_bonus: 2,
            def_bonus: 0,
            hp_bonus: 0,
        });
        (inv, eq)
    }

    #[test]
    fn world_exposes_inventory_equipment_and_potions() {
        let (map, tiles) = test_map();
        let s = Script::new(INVENTORY_CHECK, &map, &tiles).expect("load");
        let p = dummy_player();
        // Предмет-зелье на карте: по нему `world.potions` берёт значение heal.
        let potion = Entity {
            id: 2,
            tile: 0,
            x: 1,
            y: 2,
            hp: 1,
            max_hp: 1,
            attack: 0,
            defense: 0,
            name: "Potion".into(),
            is_player: false,
            is_item: true,
            heal: 5,
            ai: Ai::Static,
        };
        let ents = vec![p.clone(), potion];
        let (inv, eq) = inventory_fixture();
        s.fire("on_start", &snapshot_with(&p, &ents, &inv, &eq), &EventArgs::None)
            .expect("таблицы инвентаря и экипировки");
    }

    #[test]
    fn inventory_commands_are_captured() {
        // Изменяющие вызовы складываются в очередь команд.
        let (map, tiles) = test_map();
        let s = Script::new(
            r#"
            function on_start(world)
                world.take('Gold', 1)
                world.give('Elixir', 2)
                world.equip('Sword')
                world.unequip('weapon')
                world.drink('Potion')
                world.open_door(3, 4)
            end
            "#,
            &map,
            &tiles,
        )
        .expect("load");
        let p = dummy_player();
        let ents = vec![p.clone()];
        let (inv, eq) = inventory_fixture();
        s.fire("on_start", &snapshot_with(&p, &ents, &inv, &eq), &EventArgs::None)
            .expect("handler");
        let cmds = s.take_commands();
        assert_eq!(cmds.len(), 6, "ожидалось 6 команд: {:?}", cmds);
        assert!(matches!(&cmds[0], Command::TakeItem { name, count: 1 } if name == "Gold"));
        assert!(matches!(&cmds[1], Command::GiveItem { name, count: 2 } if name == "Elixir"));
        assert!(matches!(&cmds[2], Command::Equip(n) if n == "Sword"));
        assert!(matches!(&cmds[3], Command::Unequip(s) if s == "weapon"));
        assert!(matches!(&cmds[4], Command::Drink(n) if n == "Potion"));
        assert!(matches!(&cmds[5], Command::OpenDoor { x: 3, y: 4 }));
    }
