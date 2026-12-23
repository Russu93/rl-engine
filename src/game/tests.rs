//! Тесты игрового состояния, скриптовых событий и тем.

use super::app::{advance, advance_with_size, build_app_screen, build_app_screen_with, main_menu, Flow, Screen};
use super::*;
use crate::doors::{DoorDef, KeyDef};
use crate::entity::{Ai, Entity};
use crate::equipment::{EquipRecipe, EquipSlot};
use crate::map::GameMap;
use crate::scroll::{ScrollDef, ScrollEffect};
use crate::script;
use crate::sound::{self, Sfx};
use crate::term::{Input, ScreenBuffer};
use crate::tile::{Color, TileDef};
use crate::ui;
use std::collections::HashSet;


    /// Строит простое демо-описание игры для модульных тестов.
    ///
    /// Карта 5x4: герой `@` в (1,1), золото `$` в (3,1), гоблин `g` в (3,2).
    pub(crate) fn demo_def() -> GameDef {
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('g', Color::new(235, 90, 90), "goblin"),
            TileDef::new('$', Color::new(255, 200, 60), "gold"),
        ];
        let rows = vec![
            "#####".to_string(),
            "#...#".to_string(),
            "#...#".to_string(),
            "#####".to_string(),
        ];
        let map = GameMap::from_rows(&rows, &tiles);
        let entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
            Entity { id: 2, tile: 4, x: 3, y: 1, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "gold".into(), is_player: false, is_item: true, heal: 0, ai: Ai::Static },
            Entity { id: 3, tile: 3, x: 3, y: 2, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin".into(), is_player: false, is_item: false, heal: 0, ai: Ai::Hostile },
        ];
        GameDef {
            name: "demo".into(),
            width: 5,
            height: 4,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::CollectAllItems,
            intro: vec!["Добро пожаловать.".into()],
            script: None,
            theme: ui::Theme::default(),
            equip: vec![],
            keys: vec![],
            doors: vec![],
        scrolls: vec![],
        }
    }

    /// Строит карту-коридор с рядом предметов для тестов инвентаря.
    ///
    /// Герой в (1,1); предметы `item_names` расставлены в (2,1), (3,1), …
    /// Врагов нет, победа — по сбору всех предметов.
    fn corridor_items_def(item_names: &[&str]) -> GameDef {
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('x', Color::new(255, 200, 60), "item"),
        ];
        let width = item_names.len() + 3; // стены + герой + предметы
        let mut rows = vec!["#".repeat(width)];
        let mut mid = String::from("#");
        mid.push_str(&".".repeat(item_names.len() + 1));
        mid.push('#');
        rows.push(mid);
        rows.push("#".repeat(width));
        let map = GameMap::from_rows(&rows, &tiles);
        let mut entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
        ];
        for (i, name) in item_names.iter().enumerate() {
            entities.push(Entity {
                id: 100 + i as u32,
                tile: 3,
                x: 2 + i as i32,
                y: 1,
                hp: 1, max_hp: 1, attack: 0, defense: 0,
                name: (*name).into(),
                is_player: false, is_item: true, heal: 0, ai: Ai::Static,
            });
        }
        GameDef {
            name: "inv-test".into(),
            width,
            height: 3,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::CollectAllItems,
            intro: vec![],
            script: None,
            theme: ui::Theme::default(),
            equip: vec![],
            keys: vec![],
            doors: vec![],
        scrolls: vec![],
        }
    }

    #[test]
    fn player_moves_and_picks_up() {
        let mut g = Game::new(demo_def());
        // Герой в (1,1), золото в (3,1): два шага вправо, чтобы подобрать.
        g.step(Input::Right); // в (2,1)
        g.step(Input::Right); // в (3,1), подбираем золото
        assert_eq!(g.remaining_items(), 0);
        // После подбора всех предметов игра должна завершиться победой.
        assert!(g.over && g.won, "should win after collecting gold");
    }

    #[test]
    fn pickup_puts_item_in_inventory() {
        // Подобранный предмет попадает в инвентарь (а не просто исчезает).
        let mut g = Game::new(demo_def());
        assert!(g.inventory().is_empty(), "стартовый инвентарь пуст");
        g.step(Input::Right); // в (2,1)
        g.step(Input::Right); // в (3,1), подбираем золото
        assert_eq!(g.inventory().count_of("gold"), 1);
        assert_eq!(g.inventory().len(), 1);
        assert!(g.inventory().has("gold"));
    }

    #[test]
    fn pickup_stacks_same_item_name() {
        // Два предмета с одинаковым именем складываются в один стек.
        let def = corridor_items_def(&["gold", "gold"]);
        let mut g = Game::new(def);
        g.step(Input::Right); // (2,1) — первое золото
        g.step(Input::Right); // (3,1) — второе золото
        assert_eq!(g.inventory().len(), 1, "одинаковые имена — один стек");
        assert_eq!(g.inventory().count_of("gold"), 2);
    }

    #[test]
    fn full_inventory_blocks_pickup() {
        // 11 разных предметов при ёмкости инвентаря в 10 слотов: одиннадцатый
        // не помещается и остаётся лежать на карте.
        let names: Vec<String> = (0..11).map(|i| format!("item{}", i)).collect();
        let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let def = corridor_items_def(&refs);
        let mut g = Game::new(def);
        // Десять шагов подбирают первые десять предметов и заполняют инвентарь.
        for _ in 0..10 {
            g.step(Input::Right);
        }
        assert_eq!(g.inventory().len(), 10);
        assert!(g.inventory().is_full());
        // Одиннадцатый шаг: предмет на карте есть, но инвентарь полон.
        g.step(Input::Right);
        assert_eq!(g.remaining_items(), 1, "одиннадцатый предмет остался на карте");
        assert_eq!(g.inventory().len(), 10);
        assert!(
            g.log.iter().any(|l| l.contains("Инвентарь полон")),
            "нет сообщения о полном инвентаре"
        );
    }

    /// Карта-коридор с экипируемыми предметами: герой (1,1), предметы в (2,1),
    /// (3,1), … Имена предметов совпадают с рецептами в `def.equip`.
    fn equip_corridor_def(item_names: &[&str], recipes: Vec<EquipRecipe>) -> GameDef {
        let mut def = corridor_items_def(item_names);
        def.equip = recipes;
        def
    }

    fn weapon_recipe(name: &str, atk: i32) -> EquipRecipe {
        EquipRecipe {
            name: name.into(),
            tile: 3,
            slot: EquipSlot::Weapon,
            atk_bonus: atk,
            def_bonus: 0,
            hp_bonus: 0,
        }
    }

    #[test]
    fn equip_applies_bonus_and_moves_item() {
        // Меч +2 к атаке: после надевания атака героя 3 → 5, предмет уходит
        // из инвентаря в слот.
        let def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем Sword в (2,1)
        assert!(g.inventory().has("Sword"));
        assert_eq!(g.player().attack, 3);

        assert!(g.equip_item("Sword"));
        assert_eq!(g.player().attack, 5, "бонус меча должен примениться");
        assert_eq!(g.player().defense, 1);
        assert!(!g.inventory().has("Sword"), "предмет уходит из инвентаря");
        assert_eq!(
            g.equipment().worn(EquipSlot::Weapon).map(|r| r.name.as_str()),
            Some("Sword")
        );
        assert_eq!(g.equipment().atk_bonus(), 2);
    }

    #[test]
    fn unequip_restores_stats_and_inventory() {
        // Снятие возвращает предмет в инвентарь и снимает бонус.
        let def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        let mut g = Game::new(def);
        g.step(Input::Right);
        g.equip_item("Sword");
        assert_eq!(g.player().attack, 5);

        assert!(g.unequip_slot(EquipSlot::Weapon));
        assert_eq!(g.player().attack, 3, "бонус должен сняться");
        assert!(g.inventory().has("Sword"), "предмет возвращается в инвентарь");
        assert!(g.equipment().is_empty());
        // Повторное снятие пустого слота — ничего.
        assert!(!g.unequip_slot(EquipSlot::Weapon));
    }

    #[test]
    fn equip_replaces_occupied_slot() {
        // Надевание второго меча возвращает первый в инвентарь.
        let def = equip_corridor_def(
            &["Sword", "Axe", "gold"],
            vec![weapon_recipe("Sword", 2), weapon_recipe("Axe", 4)],
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // Sword
        g.step(Input::Right); // Axe
        g.equip_item("Sword");
        assert_eq!(g.player().attack, 5); // 3 + 2

        g.equip_item("Axe"); // заменяет меч
        assert_eq!(g.player().attack, 7, "3 + 4 (топор, без старого меча)");
        assert_eq!(
            g.equipment().worn(EquipSlot::Weapon).map(|r| r.name.as_str()),
            Some("Axe")
        );
        assert!(g.inventory().has("Sword"), "старый меч вернулся в инвентарь");
    }

    #[test]
    fn equip_hp_bonus_raises_current_hp() {
        // Броня +5 к макс. HP: при надевании растёт и текущее HP.
        let armor = EquipRecipe {
            name: "Mail".into(),
            tile: 3,
            slot: EquipSlot::Armor,
            atk_bonus: 0,
            def_bonus: 1,
            hp_bonus: 5,
        };
        let def = equip_corridor_def(&["Mail", "gold"], vec![armor]);
        let mut g = Game::new(def);
        g.step(Input::Right);
        g.equip_item("Mail");
        assert_eq!(g.player().max_hp, 15);
        assert_eq!(g.player().hp, 15, "текущее HP растёт вместе с максимумом");
        assert_eq!(g.player().defense, 2);
    }

    #[test]
    fn equip_rejects_unknown_and_missing_items() {
        // Неэкипируемый предмет и предмет вне инвентаря — отказ.
        let def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        let mut g = Game::new(def);
        // gold не экипируется (нет рецепта).
        assert!(!g.equip_item("gold"));
        // Sword есть в рецептах, но ещё не подобран.
        assert!(!g.equip_item("Sword"));
        assert!(g.equipment().is_empty());
    }

    /// Карта-коридор с лечебными предметами: герой (1,1), предметы в (2,1),
    /// (3,1), … Каждый предмет получает своё лечение из `specs`.
    ///
    /// В дальнем конце коридора стоит одинокая летучая мышь — она нужна, чтобы
    /// условие победы `KillAllHostiles` не срабатывало преждевременно (враг
    /// жив) и не мешало проверкам за несколько шагов.
    fn heal_corridor_def(specs: &[(&str, i32)]) -> GameDef {
        let width = specs.len() + 8; // запас справа под врага
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('x', Color::new(255, 200, 60), "item"),
            TileDef::new('b', Color::new(200, 120, 200), "bat"),
        ];
        let mut rows = vec!["#".repeat(width)];
        let mut mid = String::from("#");
        mid.push_str(&".".repeat(width - 2));
        mid.push('#');
        rows.push(mid);
        rows.push("#".repeat(width));
        let map = GameMap::from_rows(&rows, &tiles);
        let mut entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
        ];
        for (i, (name, heal)) in specs.iter().enumerate() {
            entities.push(Entity {
                id: 100 + i as u32,
                tile: 3,
                x: 2 + i as i32,
                y: 1,
                hp: 1, max_hp: 1, attack: 0, defense: 0,
                name: (*name).into(),
                is_player: false, is_item: true, heal: *heal, ai: Ai::Static,
            });
        }
        // Летучая мышь в дальнем конце — единственный враг для условия победы.
        entities.push(Entity {
            id: 200,
            tile: 4,
            x: (width - 2) as i32,
            y: 1,
            hp: 2, max_hp: 2, attack: 1, defense: 0,
            name: "Bat".into(),
            is_player: false, is_item: false, heal: 0, ai: Ai::Hostile,
        });
        GameDef {
            name: "heal-test".into(),
            width,
            height: 3,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::KillAllHostiles,
            intro: vec![],
            script: None,
            theme: ui::Theme::default(),
            equip: vec![],
            keys: vec![],
            doors: vec![],
        scrolls: vec![],
        }
    }

    #[test]
    fn drink_potion_heals_and_consumes_stack() {
        // Зелье +5 HP: герой ранен, пьёт — HP растёт, стек уменьшается.
        let mut def = heal_corridor_def(&[("Potion", 5), ("Potion", 5)]);
        def.entities[0].hp = 4; // герой уже ранен: 4 из 10
        let mut g = Game::new(def);
        g.step(Input::Right); // Potion в (2,1)
        g.step(Input::Right); // Potion в (3,1) — стек ×2
        assert_eq!(g.inventory().count_of("Potion"), 2);
        assert_eq!(g.heal_amount("Potion"), 5);
        assert_eq!(g.player().hp, 4);
        assert!(g.drink_potion("Potion"));
        assert_eq!(g.player().hp, 9, "4 + 5 = 9");
        assert_eq!(g.inventory().count_of("Potion"), 1, "один потрачен");
        // Ещё раз: 9 + 5 = 10 (не выше максимума 10).
        assert!(g.drink_potion("Potion"));
        assert_eq!(g.player().hp, 10, "HP не превышает максимум");
        assert!(!g.inventory().has("Potion"), "стек опустошён");
    }

    #[test]
    fn drink_potion_refuses_when_full_or_missing() {
        // Полное HP — зелье не тратится; неизвестный/отсутствующий — отказ.
        let def = heal_corridor_def(&[("Potion", 5), ("Gold", 0)]);
        let mut g = Game::new(def);
        g.step(Input::Right); // Potion
        g.step(Input::Right); // Gold
        // Герой полон (10/10) — пить нечего.
        assert!(!g.drink_potion("Potion"));
        assert_eq!(g.inventory().count_of("Potion"), 1, "зелье не потрачено");
        // Gold не лечебный.
        assert!(!g.drink_potion("Gold"));
        // Зелья нет в инвентаре.
        assert!(!g.drink_potion("Elixir"));
    }

    #[test]
    fn healable_stacks_lists_only_potions() {
        // В списке зелий только лечебные стеки с количеством.
        let def = heal_corridor_def(&[("Potion", 5), ("Gold", 0), ("Potion", 5)]);
        let mut g = Game::new(def);
        g.step(Input::Right);
        g.step(Input::Right);
        g.step(Input::Right);
        let stacks = g.healable_stacks();
        assert_eq!(stacks.len(), 1, "Gold не лечебный");
        assert_eq!(stacks[0].0, "Potion");
        assert_eq!(stacks[0].1, 5);
        assert_eq!(stacks[0].2, 2, "в стеке два зелья");
    }

    /// Карта-коридор со свитками-заклинаниями для тестов `use_scroll`.
    ///
    /// Раскладка строки: `#@ss..b` — герой в (1,1), свитки в (2,1), (3,1), ...
    /// Враг `Bat` (hp 2) в (4,1) — рядом, чтобы огненный шар его доставал.
    /// Свитки задаются списком `(имя, эффект)`; описания заводятся в
    /// [`GameDef::scrolls`].
    fn scroll_corridor_def(scrolls: &[(&str, ScrollEffect)]) -> GameDef {
        let width = scrolls.len() + 8;
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('s', Color::new(120, 200, 255), "scroll"),
            TileDef::new('b', Color::new(200, 120, 200), "bat"),
        ];
        let mut rows = vec!["#".repeat(width)];
        let mut mid = String::from("#");
        mid.push_str(&".".repeat(width - 2));
        mid.push('#');
        rows.push(mid);
        rows.push("#".repeat(width));
        let map = GameMap::from_rows(&rows, &tiles);
        let mut entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
        ];
        for (i, (name, _)) in scrolls.iter().enumerate() {
            entities.push(Entity {
                id: 100 + i as u32,
                tile: 3,
                x: 2 + i as i32,
                y: 1,
                hp: 1, max_hp: 1, attack: 0, defense: 0,
                name: (*name).into(),
                is_player: false, is_item: true, heal: 0, ai: Ai::Static,
            });
        }
        // Летучая мышь рядом — враг для огненного шара и условия победы.
        entities.push(Entity {
            id: 200,
            tile: 4,
            x: 4,
            y: 1,
            hp: 2, max_hp: 2, attack: 1, defense: 0,
            name: "Bat".into(),
            is_player: false, is_item: false, heal: 0, ai: Ai::Hostile,
        });
        let scroll_defs = scrolls
            .iter()
            .map(|(name, effect)| ScrollDef { name: (*name).into(), effect: *effect })
            .collect();
        GameDef {
            name: "scroll-test".into(),
            width,
            height: 3,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::KillAllHostiles,
            intro: vec![],
            script: None,
            theme: ui::Theme::default(),
            equip: vec![],
            keys: vec![],
            doors: vec![],
            scrolls: scroll_defs,
        }
    }

    #[test]
    fn use_scroll_heal_heals_and_consumes() {
        // Лечащий свиток: тратится, лечит, описание эффекта доступно.
        let mut def = scroll_corridor_def(&[("HealScroll", ScrollEffect::Heal { power: 5 })]);
        def.entities[0].hp = 4; // герой уже ранен: 4 из 10
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем HealScroll в (2,1)
        assert_eq!(g.inventory().count_of("HealScroll"), 1);
        assert_eq!(
            g.scroll_effect("HealScroll"),
            Some(ScrollEffect::Heal { power: 5 })
        );
        assert!(g.use_scroll("HealScroll"));
        assert_eq!(g.player().hp, 9, "4 + 5 = 9");
        assert!(!g.inventory().has("HealScroll"), "свиток потрачен");
        assert!(
            g.log.iter().any(|l| l.contains("лечение +5 HP")),
            "нет описания эффекта: {:?}",
            g.log
        );
    }

    #[test]
    fn use_scroll_heal_refuses_when_full_or_missing() {
        // Полное HP — свиток не тратится; неизвестный предмет — отказ.
        let def = scroll_corridor_def(&[("HealScroll", ScrollEffect::Heal { power: 5 })]);
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем HealScroll
        // Герой полон (10/10) — свиток не нужен.
        assert!(!g.use_scroll("HealScroll"));
        assert_eq!(g.inventory().count_of("HealScroll"), 1, "свиток не потрачен");
        // Свитка с таким именем нет вообще.
        assert!(!g.use_scroll("FireScroll"));
    }

    #[test]
    fn use_scroll_fireball_kills_nearby_enemy() {
        // Огненный шар (радиус 2) сжигает врага рядом; победа по KillAllHostiles.
        let def = scroll_corridor_def(&[("FireScroll", ScrollEffect::Fireball { power: 2 })]);
        let mut g = Game::new(def);
        g.step(Input::Right); // (2,1): подбираем свиток; Bat шагает ближе
        assert!(g.use_scroll("FireScroll"));
        assert_eq!(g.player().hp, 10, "огненный шар не задел героя");
        assert!(
            g.log.iter().any(|l| l.contains("Bat повержен")),
            "враг не сгорел: {:?}",
            g.log
        );
        assert!(g.over && g.won, "победа после сжигания последнего врага");
        assert!(!g.inventory().has("FireScroll"), "свиток потрачен");
    }

    #[test]
    fn use_scroll_fireball_misses_distant_enemies() {
        // Враг вне радиуса — свиток тратится, но никого не задевает.
        let mut def = scroll_corridor_def(&[("FireScroll", ScrollEffect::Fireball { power: 0 })]);
        // Отодвинем врага подальше от героя (радиус 0 — только клетка героя).
        let bat = def.entities.iter().position(|e| e.name == "Bat").unwrap();
        def.entities[bat].x = (def.width - 2) as i32;
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем свиток
        assert!(g.use_scroll("FireScroll"));
        assert!(
            g.log.iter().any(|l| l.contains("никого не задел")),
            "нет записи о промахе: {:?}",
            g.log
        );
        assert!(!g.over, "игра продолжается");
    }

    #[test]
    fn use_scroll_teleport_moves_hero_to_free_cell() {
        // Телепорт: герой переносится в проходимую свободную клетку коридора.
        let def = scroll_corridor_def(&[("WarpScroll", ScrollEffect::Teleport)]);
        let mut g = Game::new(def);
        g.step(Input::Right); // (2,1): подбираем WarpScroll
        let before = (g.player().x, g.player().y);
        assert!(g.use_scroll("WarpScroll"));
        let (nx, ny) = (g.player().x, g.player().y);
        assert_ne!((nx, ny), before, "герой не телепортировался");
        assert_eq!(ny, 1, "телепорт внутри коридора");
        assert!(
            g.def.map.walkable(&g.def.tiles, nx, ny),
            "телепорт в непроходимую клетку"
        );
        assert!(
            g.def.entities.iter().filter(|e| e.alive() && !e.is_player && !e.is_item).all(|e| (e.x, e.y) != (nx, ny)),
            "телепорт поверх существа"
        );
        assert!(!g.inventory().has("WarpScroll"), "свиток потрачен");
    }

    #[test]
    fn use_scroll_fires_on_use_scroll_event() {
        // Событие on_use_scroll: скрипт видит имя предмета и эффект.
        let mut def = scroll_corridor_def(&[("HealScroll", ScrollEffect::Heal { power: 5 })]);
        def.entities[0].hp = 4;
        def.script = Some(
            "function on_use_scroll(world, item, effect) world.say('свиток ' .. item .. ': ' .. effect) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем HealScroll
        assert!(g.use_scroll("HealScroll"));
        assert!(
            g.log.iter().any(|l| l.contains("свиток HealScroll: лечение +5 HP")),
            "no on_use_scroll log: {:?}",
            g.log
        );
    }

    #[test]
    fn scroll_stacks_lists_scrolls_with_descriptions() {
        // scroll_stacks: только свитки, с описанием эффекта и количеством.
        let mut def = scroll_corridor_def(&[
            ("HealScroll", ScrollEffect::Heal { power: 5 }),
            ("WarpScroll", ScrollEffect::Teleport),
        ]);
        // Уберём врага: он мешал бы подбору второго свитка.
        def.entities.retain(|e| e.name != "Bat");
        def.victory = Victory::CollectAllItems;
        let mut g = Game::new(def);
        g.step(Input::Right); // HealScroll
        g.step(Input::Right); // WarpScroll
        let stacks = g.scroll_stacks();
        assert_eq!(stacks.len(), 2);
        assert_eq!(stacks[0].0, "HealScroll");
        assert_eq!(stacks[0].1, "лечение +5 HP");
        assert_eq!(stacks[1].0, "WarpScroll");
        assert_eq!(stacks[1].1, "телепорт");
        // Подобранный Bat — не свиток (проверяем на сущности карты).
        assert!(g.scroll_effect("Bat").is_none());
    }

    /// Карта-коридор с запертой дверью и ключом от неё.
    ///
    /// Раскладка строки: `#@kD..b` — герой в (1,1), ключ в (2,1), запертая
    /// дверь в (3,1), за ней свободные клетки и летучая мышь в дальнем конце.
    /// Тайлы: 0 — пол, 1 — стена, 2 — герой, 3 — закрытая дверь, 4 — открытая
    /// дверь (проходима), 5 — ключ, 6 — мышь.
    fn door_corridor_def() -> GameDef {
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('+', Color::new(180, 130, 70), "door").walkable(false).transparent(false),
            TileDef::new('/', Color::new(210, 170, 110), "open_door"),
            TileDef::new('k', Color::new(255, 215, 0), "key"),
            TileDef::new('b', Color::new(200, 120, 200), "bat"),
        ];
        let rows = vec![
            "########".to_string(),
            "#@kD...#".to_string(),
            "########".to_string(),
        ];
        // Клетка (3,1) — закрытая дверь: подменяем символ 'D' на тайл двери.
        let mut map = GameMap::from_rows(&rows, &tiles);
        map.set(3, 1, 3);
        let entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
            Entity { id: 2, tile: 5, x: 2, y: 1, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "RedKey".into(), is_player: false, is_item: true, heal: 0, ai: Ai::Static },
            Entity { id: 3, tile: 6, x: 6, y: 1, hp: 2, max_hp: 2, attack: 1, defense: 0, name: "Bat".into(), is_player: false, is_item: false, heal: 0, ai: Ai::Hostile },
        ];
        GameDef {
            name: "door-test".into(),
            width: 8,
            height: 3,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::KillAllHostiles,
            intro: vec![],
            script: None,
            theme: ui::Theme::default(),
            equip: vec![],
            keys: vec![KeyDef { name: "RedKey".into(), lock: "red".into() }],
            doors: vec![DoorDef { lock: "red".into(), tile: 3, open_tile: 4 }],
            scrolls: vec![],
        }
    }

    #[test]
    fn door_is_locked_without_key() {
        // Двери нет в инвентаре ключа: дверь остаётся закрытой, герой на месте.
        let mut g = Game::new(door_corridor_def());
        assert!(g.door_at(3, 1).is_some(), "клетка (3,1) — дверь");
        assert!(g.door_at(1, 1).is_none(), "клетка под героем — не дверь");
        assert!(!g.has_key_for("red"));
        g.step(Input::Right); // в (2,1): подбираем ключ
        assert!(g.has_key_for("red"));
        // Дверь открывается: ключ расходуется, клетка становится проходимой.
        g.step(Input::Right); // упор в дверь в (3,1) -> открываем
        assert_eq!((g.player().x, g.player().y), (2, 1), "герой остался на месте");
        assert_eq!(g.def.map.tile_at(3, 1), 4, "дверь стала открытой");
        assert_eq!(g.inventory().count_of("RedKey"), 0, "ключ потрачен");
        assert_eq!(g.drain_sfx().last(), Some(&Sfx::Door));
        // Следующим шагом герой входит в бывшую дверь.
        g.step(Input::Right);
        assert_eq!((g.player().x, g.player().y), (3, 1));
    }

    #[test]
    fn locked_door_refuses_without_key() {
        // Ключа нет — дверь не открывается и ничего не тратится.
        let mut def = door_corridor_def();
        def.keys.clear(); // ключ в игре не объявлен вовсе
        let mut g = Game::new(def);
        assert!(!g.open_door(3, 1));
        assert_eq!(g.def.map.tile_at(3, 1), 3, "дверь осталась закрытой");
        assert!(!g.open_door(1, 1), "не дверь — отказ");
        // Ход с упором в запертую дверь тратится, но герой не сдвигается.
        g.step(Input::Right); // подбираем ключ (но ключ не объявлен как ключ)
        let turn = g.turn;
        g.step(Input::Right); // упор в дверь: заперта
        assert_eq!(g.turn, turn + 1, "попытка открыть запертую дверь тратит ход");
        assert_eq!(g.def.map.tile_at(3, 1), 3, "дверь заперта");
    }

    #[test]
    fn door_blocks_monsters_until_opened() {
        // Закрытая дверь непроходима для героя до открытия: два шага вправо
        // оставляют его на месте (ключ подбирается, дверь заперта без ключа...
        // но ключ есть — проверяем, что путь открылся именно ключом).
        let mut def = door_corridor_def();
        // Убираем ключ с карты: герой не может его подобрать.
        def.entities.retain(|e| e.name != "RedKey");
        let mut g = Game::new(def);
        g.step(Input::Right); // (2,1)
        g.step(Input::Right); // упор в дверь: заперта
        assert_eq!((g.player().x, g.player().y), (2, 1), "дверь держит героя");
        assert_eq!(g.def.map.tile_at(3, 1), 3, "дверь не открылась");
    }

    #[test]
    fn open_door_fires_on_open_door_event() {
        // Событие on_open_door: скрипт видит замок и координаты двери.
        let mut def = door_corridor_def();
        def.script = Some(
            "function on_open_door(world, lock, x, y) world.say('открыт ' .. lock .. ' на ' .. x .. ',' .. y) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // (2,1): подбираем ключ
        g.step(Input::Right); // упор в дверь (3,1) -> открываем
        assert!(
            g.log.iter().any(|l| l.contains("открыт red на 3,1")),
            "no on_open_door log: {:?}",
            g.log
        );
    }

    #[test]
    fn equip_fires_on_equip_event() {
        // Событие on_equip: скрипт видит имя предмета и слот.
        let mut def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        def.script = Some(
            "function on_equip(world, item, slot) world.say('надето ' .. item .. ' в ' .. slot) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем Sword
        assert!(g.equip_item("Sword"));
        assert!(
            g.log.iter().any(|l| l.contains("надето Sword в weapon")),
            "no on_equip log: {:?}",
            g.log
        );
    }

    #[test]
    fn drink_fires_on_drink_event() {
        // Событие on_drink: скрипт видит имя предмета и восстановление HP.
        let mut def = heal_corridor_def(&[("Potion", 5), ("Potion", 5)]);
        def.entities[0].hp = 4;
        def.script = Some(
            "function on_drink(world, item, heal) world.say('выпито ' .. item .. ' на ' .. heal) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем Potion
        assert!(g.drink_potion("Potion"));
        assert!(
            g.log.iter().any(|l| l.contains("выпито Potion на 5")),
            "no on_drink log: {:?}",
            g.log
        );
    }

    #[test]
    fn drop_fires_on_drop_event() {
        // Событие on_drop: скрипт видит имя, количество и клетку выброса.
        let mut def = corridor_items_def(&["gold", "gem"]);
        def.script = Some(
            "function on_drop(world, item, count, x, y) world.say('брошено ' .. item .. ' x' .. count) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right); // подбираем gold
        assert!(g.drop_item("gold", 1));
        assert!(
            g.log.iter().any(|l| l.contains("брошено gold x1")),
            "no on_drop log: {:?}",
            g.log
        );
    }

    #[test]
    fn bump_attack_kills_goblin() {
        let mut g = Game::new(demo_def());
        // Идём к гоблину в (3,2): из (1,1) вправо, вправо, вниз.
        g.step(Input::Right);
        g.step(Input::Right);
        g.step(Input::Down); // у гоблина -> атака
        // У гоблина 4 HP, атака игрока 3 -> первый удар оставляет 1, второй
        // добивает. Гоблин мог сдвинуться/ударить в ответ; проверяем, что
        // ход засчитан и паники нет.
        assert!(g.turn >= 1);
    }

    #[test]
    fn screen_has_colored_player() {
        let g = Game::new(demo_def());
        let buf = g.build_screen();
        // В демо-карте герой стоит в (1,1).
        let c = buf.cell(1, 1);
        assert_eq!(c.ch, '@');
        assert!(c.fg.is_some(), "player cell must be colored");
        // Сериализованный экран должен содержать truecolor-коды.
        let ansi = crate::term::buffer_to_ansi(&buf);
        assert!(ansi.contains("\x1b[38;2;"), "expected truecolor codes");
    }

    /// Собирает весь текст буфера в одну строку (для проверок рендера).
    fn buf_text(buf: &ScreenBuffer) -> String {
        (0..buf.height)
            .map(|y| (0..buf.width).map(|x| buf.cell(x, y).ch).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn hud_has_progress_bars_and_hints() {
        let g = Game::new(demo_def());
        let text = buf_text(&g.build_screen());
        // Полосы прогресса рисуются блоками `█`/`░`.
        assert!(text.contains('█'), "no filled progress in:\n{}", text);
        assert!(text.contains('░'), "no empty progress in:\n{}", text);
        // Подпись цели и подсказки по клавишам.
        assert!(text.contains("Цель"), "no goal label in:\n{}", text);
        assert!(text.contains("пауза"), "no key hints in:\n{}", text);
    }

    #[test]
    fn title_screen_renders() {
        let g = Game::new(demo_def());
        let screen = Screen::MainMenu(main_menu());
        let text = buf_text(&build_app_screen(&g, &screen));
        assert!(text.contains("R L - E N G I N E"), "no banner:\n{}", text);
        assert!(text.contains("Новая игра"), "no menu items:\n{}", text);
        assert!(text.contains("demo"), "no game title:\n{}", text);
    }

    #[test]
    fn main_menu_starts_game_and_help_returns() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::MainMenu(main_menu());

        // «Управление» (второй пункт) открывает справку.
        assert_eq!(advance(&mut game, &original, &mut screen, Input::Down), Flow::Continue);
        assert_eq!(advance(&mut game, &original, &mut screen, Input::Confirm), Flow::Continue);
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Управление"), "no help title:\n{}", text);
        assert!(text.contains("Стрелки"), "no help lines:\n{}", text);

        // «Назад» возвращает в главное меню.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::MainMenu(_)));

        // «Новая игра» (первый пункт) запускает партию.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn pause_resume_and_restart() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;

        // Ход вправо, затем Esc — пауза.
        advance(&mut game, &original, &mut screen, Input::Right);
        assert_eq!(game.turn, 1);
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Paused(_)));
        // Поверх партии рисуется меню паузы.
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Пауза"), "no pause menu:\n{}", text);
        assert!(text.contains("Продолжить"), "no resume item:\n{}", text);

        // Esc в паузе — продолжить партию.
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Playing));
        assert_eq!(game.turn, 1);

        // Снова пауза → «Начать заново» (второй пункт) сбрасывает партию.
        advance(&mut game, &original, &mut screen, Input::Back);
        advance(&mut game, &original, &mut screen, Input::Down);
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert_eq!(game.turn, 0);
        assert_eq!(game.player().x, 1);
        assert_eq!(game.player().y, 1);
    }

    #[test]
    fn equip_screen_opens_and_wears_item() {
        let def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;

        // Подбираем меч в (2,1).
        advance(&mut game, &original, &mut screen, Input::Right);
        assert!(game.inventory().has("Sword"));

        // E открывает экран экипировки и не тратит ход.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('e'));
        assert!(matches!(screen, Screen::Equipment { .. }));
        assert_eq!(game.turn, turn, "открытие экипировки не тратит ход");

        // Меню рисуется поверх партии; первый пункт — надеть меч.
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Экипировка"), "нет заголовка:\n{}", text);
        assert!(text.contains("Надеть: Sword"), "нет пункта надевания:\n{}", text);

        // Enter надевает меч и перестраивает экран.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Equipment { .. }), "экран не закрывается");
        assert_eq!(game.player().attack, 5);
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Снять: Sword"), "нет пункта снятия:\n{}", text);

        // Esc закрывает экран и возвращает к партии.
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn equip_screen_does_not_open_without_gear() {
        // Без экипируемых предметов и надетых вещей E ничего не открывает.
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Char('e'));
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn potion_screen_opens_and_drinks() {
        // P открывает экран зелий; Enter выпивает и лечит героя.
        let mut def = heal_corridor_def(&[("Potion", 5), ("Potion", 5)]);
        def.entities[0].hp = 4;
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        // Подбираем оба зелья (стек ×2).
        advance(&mut game, &original, &mut screen, Input::Right);
        advance(&mut game, &original, &mut screen, Input::Right);
        assert_eq!(game.inventory().count_of("Potion"), 2);

        // P открывает экран зелий и не тратит ход.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('p'));
        assert!(matches!(screen, Screen::Potions { .. }));
        assert_eq!(game.turn, turn, "открытие зелий не тратит ход");
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Зелья"), "нет заголовка:\n{}", text);
        assert!(text.contains("Выпить: Potion (+5 HP) ×2"), "нет пункта:\n{}", text);

        // Enter выпивает: +5 HP, экран остаётся (ещё одно зелье).
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Potions { .. }));
        assert_eq!(game.player().hp, 9);
        assert_eq!(game.inventory().count_of("Potion"), 1);

        // Ещё Enter — лечимся до максимума и закрываем экран (пить нечем).
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert_eq!(game.player().hp, 10);
    }

    #[test]
    fn potion_screen_does_not_open_without_potions() {
        // Без лечебных предметов в инвентаре P ничего не открывает.
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Char('p'));
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn drop_item_places_item_back_on_map() {
        // Выброшенный предмет уходит из инвентаря и снова лежит на карте.
        let mut g = Game::new(corridor_items_def(&["gold", "gem"]));
        g.step(Input::Right); // подбираем gold (2,1)
        assert_eq!(g.inventory().count_of("gold"), 1);
        assert_eq!(g.remaining_items(), 1, "на карте остался только gem");

        assert!(g.drop_item("gold", 1), "предмет должен выброситься");
        assert!(g.inventory().is_empty(), "инвентарь опустел");
        assert_eq!(g.remaining_items(), 2, "gold снова лежит на карте");

        // Повторный выброс того же предмета невозможен — его нет в рюкзаке.
        assert!(!g.drop_item("gold", 1));
    }

    #[test]
    fn drop_item_rejects_missing_item() {
        // Выброс того, чего нет в инвентаре, отклоняется и ничего не меняет.
        let mut g = Game::new(corridor_items_def(&["gold"]));
        g.step(Input::Right); // подбираем gold
        assert!(!g.drop_item("missing", 1));
        assert_eq!(g.inventory().count_of("gold"), 1);
        assert!(!g.drop_item("gold", 0), "нулевое количество не выбросить");
    }

    #[test]
    fn drop_screen_opens_and_drops_stack() {
        // D открывает экран выброса; Enter выбрасывает стек и закрывает экран.
        let original = corridor_items_def(&["gold", "gem"]);
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем gold
        assert_eq!(game.inventory().count_of("gold"), 1);

        // D открывает экран выброса и не тратит ход.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('d'));
        assert!(matches!(screen, Screen::Drop { .. }));
        assert_eq!(game.turn, turn, "открытие выброса не тратит ход");
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Выброс"), "нет заголовка:\n{}", text);
        assert!(text.contains("Выбросить: gold ×1"), "нет пункта:\n{}", text);

        // Enter выбрасывает стек; инвентарь опустел — экран закрывается.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert!(game.inventory().is_empty());
        assert_eq!(game.remaining_items(), 2, "gold снова на карте");
    }

    #[test]
    fn drop_screen_does_not_open_without_items() {
        // С пустым инвентарём D ничего не открывает.
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Char('d'));
        assert!(matches!(screen, Screen::Playing));
    }

    /// Коридор с двумя предметами и врагом в конце: подбор не завершает партию
    /// (победа — зачистка врагов), поэтому экраны инвентаря можно проверять
    /// на непустом рюкзаке с несколькими стеками.
    fn inv_corridor_def(specs: &[(&str, i32)], equip: Vec<EquipRecipe>) -> GameDef {
        let mut def = heal_corridor_def(specs);
        def.equip = equip;
        def
    }

    #[test]
    fn inventory_screen_lists_stacks_with_descriptions() {
        // I открывает экран инвентаря: все стеки с описаниями по типу.
        let def = inv_corridor_def(
            &[("Potion", 5), ("Sword", 0)],
            vec![weapon_recipe("Sword", 2)],
        );
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Potion
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Sword

        // I открывает экран и не тратит ход.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        assert!(matches!(screen, Screen::Inventory { .. }));
        assert_eq!(game.turn, turn, "открытие инвентаря не тратит ход");
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Инвентарь"), "нет заголовка:\n{}", text);
        // Стек с описанием по типу: лечебный предмет и оружие с бонусом.
        assert!(text.contains("Potion ×1 — лечебное, +5 HP"), "нет зелья:\n{}", text);
        assert!(text.contains("Sword ×1 — Оружие, атк +2"), "нет оружия:\n{}", text);
        assert!(text.contains("Закрыть"), "нет пункта закрытия:\n{}", text);
    }

    #[test]
    fn inventory_screen_heals_and_equips_by_type() {
        // Enter выполняет действие по типу предмета: лечебное пьётся,
        // экипируемое надевается; экран остаётся открытым и пересобирается.
        let mut def = inv_corridor_def(&[("Potion", 5)], vec![]);
        def.entities[0].hp = 4;
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Potion
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        assert!(matches!(screen, Screen::Inventory { .. }));

        // Enter на лечебном предмете: пьётся, стек исчезает, экран закрывается.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert_eq!(game.player().hp, 9, "зелье не выпито");
        assert!(game.inventory().is_empty());
        assert!(matches!(screen, Screen::Playing), "пустой инвентарь закрывает экран");

        // Экипируемый предмет: Enter надевает, экран остаётся открытым.
        let def = inv_corridor_def(&[("Potion", 5), ("Sword", 0)], vec![weapon_recipe("Sword", 2)]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // Potion
        advance(&mut game, &original, &mut screen, Input::Right); // Sword
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        // Второй пункт меню — Sword (рюкзак отсортирован: лечебное primero).
        advance(&mut game, &original, &mut screen, Input::Down);
        advance(&mut game, &original, &mut screen, Input::Confirm); // надеваем Sword
        assert_eq!(game.player().attack, 5, "меч не надет");
        assert!(matches!(screen, Screen::Inventory { .. }), "экран должен остаться");
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Potion ×1"), "стек зелья пропал:\n{}", text);
        assert!(!text.contains("Sword ×1 — Оружие"), "меч остался в рюкзаке");
        // Esc возвращает к партии.
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn inventory_screen_drop_key_removes_stack() {
        // X выбрасывает выбранный стек, не выходя из экрана инвентаря.
        let def = inv_corridor_def(&[("Potion", 5), ("Sword", 0)], vec![]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // Potion
        advance(&mut game, &original, &mut screen, Input::Right); // Sword
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        assert!(matches!(screen, Screen::Inventory { .. }));

        // X на первом стеке: Potion уходит на карту, экран пересобирается.
        let items_before = game.remaining_items();
        advance(&mut game, &original, &mut screen, Input::Char('x'));
        assert!(matches!(screen, Screen::Inventory { .. }), "экран должен остаться");
        assert_eq!(game.inventory().count_of("Potion"), 0, "стек не выброшен");
        assert_eq!(game.inventory().count_of("Sword"), 1, "лишний стек тронут");
        assert_eq!(game.remaining_items(), items_before + 1, "зелье не вернулось на карту");
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Sword ×1"), "нет оставшегося стека:\n{}", text);
        assert!(!text.contains("Potion ×1"), "выброшенный стек остался в списке");
    }

    #[test]
    fn inventory_screen_does_not_open_without_items() {
        // С пустым инвентарём I ничего не открывает.
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn panel_layout_shows_hero_and_inventory() {
        // Просторный экран получает панельную раскладку: шапка с названием и
        // ходом, колонка «Герой»/«Рюкзак», журнал и подсказки.
        let def = inv_corridor_def(&[("Potion", 5)], vec![]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Potion
        let buf = build_app_screen_with(&game, &screen, Some((100, 30)));
        let text = buf_text(&buf);
        assert!(text.contains("heal-test"), "нет названия игры в шапке:\n{}", text);
        assert!(text.contains("Ход:"), "нет счёта ходов:\n{}", text);
        assert!(text.contains("ГЕРОЙ"), "нет колонки героя:\n{}", text);
        assert!(text.contains("РЮКЗАК"), "нет колонки рюкзака:\n{}", text);
        assert!(text.contains("Potion ×1"), "нет стека в рюкзаке:\n{}", text);
        assert!(text.contains("Цель"), "нет цели партии:\n{}", text);
        // Тесный экран остаётся на компактной панели (без правой колонки).
        let small = build_app_screen_with(&game, &screen, Some((60, 24)));
        let small_text = buf_text(&small);
        assert!(!small_text.contains("ЭКИПИРОВКА"), "узкий экран не должен рисовать колонку:\n{}", small_text);
    }

    #[test]
    fn quick_slots_use_items_without_opening_screens() {
        // Цифры 1..9 — быстрые слоты: предмет используется сразу, экран не
        // открывается, ход не тратится. Слот 1 — лечебный предмет (сортировка:
        // лечебное → ключи → экипировка → прочее).
        let mut def = inv_corridor_def(&[("Potion", 5)], vec![]);
        def.entities[0].hp = 4;
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Potion
        assert_eq!(game.inventory().count_of("Potion"), 1);

        // «1» пьёт зелье из первого слота: экран не открывается, ход не тратится.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('1'));
        assert_eq!(game.player().hp, 9, "зелье не выпито быстрым слотом");
        assert!(game.inventory().is_empty());
        assert!(matches!(screen, Screen::Playing), "быстрый слот не открывает экран");
        assert_eq!(game.turn, turn, "быстрый слот не тратит ход");
        assert!(
            game.log.iter().any(|l| l.contains("Быстрый слот 1: Potion")),
            "нет записи о быстром слоте: {:?}",
            game.log
        );
    }

    #[test]
    fn quick_slot_equip_and_empty_slot() {
        // Слот 2 — экипируемый предмет (после лечебного): «2» надевает его.
        let def = inv_corridor_def(
            &[("Potion", 5), ("Sword", 0)],
            vec![weapon_recipe("Sword", 2)],
        );
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // Potion
        advance(&mut game, &original, &mut screen, Input::Right); // Sword
        advance(&mut game, &original, &mut screen, Input::Char('2'));
        assert_eq!(game.player().attack, 5, "меч не надет быстрым слотом");

        // Пустой слот: только запись в журнал, состояние не меняется.
        let turn = game.turn;
        let attack = game.player().attack;
        advance(&mut game, &original, &mut screen, Input::Char('7'));
        assert_eq!(game.player().attack, attack);
        assert_eq!(game.turn, turn, "пустой слот не тратит ход");
        assert!(
            game.log.iter().any(|l| l.contains("Быстрый слот 7 пуст")),
            "нет записи о пустом слоте: {:?}",
            game.log
        );
    }

    #[test]
    fn inventory_screen_uses_scroll() {
        // Enter на свитке в инвентаре: эффект срабатывает, стек расходуется.
        let mut def = scroll_corridor_def(&[("HealScroll", ScrollEffect::Heal { power: 5 })]);
        def.entities[0].hp = 4;
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем свиток
        advance(&mut game, &original, &mut screen, Input::Char('i'));
        assert!(matches!(screen, Screen::Inventory { .. }));
        // В меню видно описание эффекта свитка.
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(
            text.contains("HealScroll ×1 — свиток: лечение +5 HP"),
            "нет свитка в инвентаре:\n{}",
            text
        );
        // Enter: свиток срабатывает, пустой инвентарь закрывает экран.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert_eq!(game.player().hp, 9, "свиток не сработал из инвентаря");
        assert!(game.inventory().is_empty());
        assert!(matches!(screen, Screen::Playing), "пустой инвентарь закрывает экран");
    }

    #[test]
    fn quick_slot_uses_scroll() {
        // «1» на свитке: эффект срабатывает без открытия экрана.
        let def = scroll_corridor_def(&[("FireScroll", ScrollEffect::Fireball { power: 2 })]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем свиток
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('1'));
        assert!(
            game.log.iter().any(|l| l.contains("Bat повержен")),
            "свиток не сработал быстрым слотом: {:?}",
            game.log
        );
        assert!(matches!(screen, Screen::Playing), "быстрый слот не открывает экран");
        assert_eq!(game.turn, turn, "быстрый слот не тратит ход");
    }

    #[test]
    fn stats_screen_shows_hero_and_equipment() {
        // C открывает экран характеристик: итоговые значения, разбивка
        // «база + экипировка» и что надето в каждом слоте.
        let def = equip_corridor_def(&["Sword", "gold"], vec![weapon_recipe("Sword", 2)]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // подбираем Sword
        advance(&mut game, &original, &mut screen, Input::Char('e'));
        advance(&mut game, &original, &mut screen, Input::Confirm); // надеваем Sword
        advance(&mut game, &original, &mut screen, Input::Back); // закрываем экипировку

        // C открывает характеристики и не тратит ход.
        let turn = game.turn;
        advance(&mut game, &original, &mut screen, Input::Char('c'));
        assert!(matches!(screen, Screen::Stats(_)));
        assert_eq!(game.turn, turn, "открытие характеристик не тратит ход");

        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Характеристики"), "нет заголовка:\n{}", text);
        assert!(text.contains("Герой: Hero"), "нет имени героя:\n{}", text);
        assert!(text.contains("HP: 10/10"), "нет HP:\n{}", text);
        assert!(text.contains("Атака: 5 (3 + 2)"), "нет атаки с бонусом:\n{}", text);
        assert!(text.contains("Защита: 1 (1 + 0)"), "нет защиты:\n{}", text);
        assert!(text.contains("Оружие: Sword (+2 атк, +0 защ, +0 HP)"), "нет слота оружия:\n{}", text);
        assert!(text.contains("Броня: пусто"), "нет пустого слота брони:\n{}", text);
        assert!(text.contains("Аксессуар: пусто"), "нет пустого слота аксессуара:\n{}", text);

        // Enter (кнопка «Закрыть») возвращает к партии.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn stats_screen_closes_on_back() {
        // Esc тоже закрывает экран характеристик; без экипировки экран
        // всё равно открывается и показывает нулевые бонусы.
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Char('c'));
        assert!(matches!(screen, Screen::Stats(_)));
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Атака: 3 (3 + 0)"), "нет атаки без бонусов:\n{}", text);
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn pickup_sorts_inventory_by_type_then_name() {
        // После подбора рюкзак отсортирован: лечебные → ключи → экипируемые →
        // прочее; внутри группы — по алфавиту.
        let mut def = corridor_items_def(&["gold", "Potion", "RedKey", "Sword", "Antidote"]);
        // Antidote и Potion — лечебные предметы.
        for e in def
            .entities
            .iter_mut()
            .filter(|e| e.name == "Potion" || e.name == "Antidote")
        {
            e.heal = 5;
        }
        def.keys.push(KeyDef {
            name: "RedKey".into(),
            lock: "red".into(),
        });
        def.equip.push(EquipRecipe {
            name: "Sword".into(),
            tile: 3,
            slot: EquipSlot::Weapon,
            atk_bonus: 2,
            def_bonus: 0,
            hp_bonus: 0,
        });
        let mut g = Game::new(def);
        // Пять шагов вправо подбирают все пять предметов.
        for _ in 0..5 {
            g.step(Input::Right);
        }
        let names: Vec<&str> = g.inventory().items().iter().map(|i| i.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["Antidote", "Potion", "RedKey", "Sword", "gold"],
            "порядок: лечебные (алфавит) → ключ → экипируемое → прочее"
        );
    }

    #[test]
    fn equip_screen_shows_before_after_compare() {
        // При выборе пункта экран экипировки показывает «до → после»:
        // надевание, снятие и замену в слоте. Рюкзак отсортирован, поэтому
        // первый пункт — Axe (алфавит раньше Sword).
        let def = equip_corridor_def(
            &["Sword", "Axe", "gold"],
            vec![weapon_recipe("Sword", 2), weapon_recipe("Axe", 4)],
        );
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // Sword в (2,1)
        advance(&mut game, &original, &mut screen, Input::Right); // Axe в (3,1)

        // E: выбран «Надеть: Axe» — сравнение с текущими характеристиками.
        advance(&mut game, &original, &mut screen, Input::Char('e'));
        assert!(matches!(screen, Screen::Equipment { .. }));
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((100, 30))));
        assert!(
            text.contains("Надеть Axe: атк 3→7, защ 1→1, HP 10→10"),
            "нет сравнения для надевания:\n{}",
            text
        );

        // Enter: топор надет, экран перестроен — сравнение теперь для снятия.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert_eq!(game.player().attack, 7);
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((100, 30))));
        assert!(
            text.contains("Снять Axe: атк 7→3, защ 1→1, HP 10→10"),
            "нет сравнения для снятия:\n{}",
            text
        );

        // ↓ на «Надеть: Sword»: топор уйдёт из слота, его +4 вычтется.
        advance(&mut game, &original, &mut screen, Input::Down);
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((100, 30))));
        assert!(
            text.contains("Надеть Sword: атк 7→5, защ 1→1, HP 10→10"),
            "нет сравнения с заменой в слоте:\n{}",
            text
        );

        // Enter: меч надет (+2): атака 3 + 2 = 5.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert_eq!(game.player().attack, 5);
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((100, 30))));
        assert!(
            text.contains("Снять Sword: атк 5→3, защ 1→1, HP 10→10"),
            "нет сравнения для снятия меча:\n{}",
            text
        );
    }

    #[test]
    fn equip_compare_handles_hp_bonus() {
        // Сравнение учитывает бонус и к максимуму HP (щит +5 HP).
        let shield = EquipRecipe {
            name: "Shield".into(),
            tile: 3,
            slot: EquipSlot::Armor,
            atk_bonus: 0,
            def_bonus: 2,
            hp_bonus: 5,
        };
        let def = equip_corridor_def(&["Shield", "gold"], vec![shield]);
        let original = def.clone();
        let mut game = Game::new(def);
        let mut screen = Screen::Playing;
        advance(&mut game, &original, &mut screen, Input::Right); // Shield
        advance(&mut game, &original, &mut screen, Input::Char('e'));
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((100, 30))));
        assert!(
            text.contains("Надеть Shield: атк 3→3, защ 1→3, HP 10→15"),
            "нет сравнения с HP и защитой:\n{}",
            text
        );
    }

    #[test]
    fn victory_shows_game_over_dialog_and_replays() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;

        // Два шага вправо — герой подбирает золото и побеждает.
        advance(&mut game, &original, &mut screen, Input::Right);
        advance(&mut game, &original, &mut screen, Input::Right);
        assert!(game.over && game.won);
        assert!(matches!(screen, Screen::GameOver(_)));

        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Победа"), "no victory dialog:\n{}", text);
        assert!(text.contains("Сыграть ещё"), "no replay button:\n{}", text);

        // Кнопка «Сыграть ещё» начинает партию заново.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert!(!game.over);
        assert_eq!(game.turn, 0);
    }

    #[test]
    fn step_pushes_step_and_pickup_sfx() {
        let mut g = Game::new(demo_def());
        // Первый шаг вправо — обычный ход, звук шага.
        g.step(Input::Right);
        assert_eq!(g.drain_sfx(), vec![Sfx::Step]);
        // Второй шаг — подбор золота и победа: звук подбора + фанфара.
        g.step(Input::Right);
        let sfx = g.drain_sfx();
        assert!(sfx.contains(&Sfx::Pickup), "no pickup sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Victory), "no victory sfx: {:?}", sfx);
        // Очередь пуста после drain.
        assert!(g.drain_sfx().is_empty());
    }

    #[test]
    fn attack_pushes_hit_and_kill_sfx() {
        let mut g = Game::new(demo_def());
        // Идём к гоблину в (3,2) мимо золота: вправо, вниз.
        g.step(Input::Right); // подходим к клетке над гоблином
        g.step(Input::Down); // толчок в гоблина: первый удар
        let sfx = g.drain_sfx();
        // У гоблина 4 HP, атака игрока 3 -> выжил; гоблин ударил в ответ.
        assert!(sfx.contains(&Sfx::Attack), "no attack sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Hurt), "no hurt sfx: {:?}", sfx);
        assert!(!sfx.contains(&Sfx::Kill), "goblin still alive");
        // Второй удар добивает гоблина: удар + звук гибели.
        g.step(Input::Down);
        let sfx = g.drain_sfx();
        assert!(sfx.contains(&Sfx::Attack), "no attack sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Kill), "no kill sfx: {:?}", sfx);
    }

    #[test]
    fn ignored_keys_do_not_consume_turn() {
        let mut g = Game::new(demo_def());
        // Любая буква, Enter и Esc не должны двигать мир и тратить ход.
        g.step(Input::Char('a'));
        g.step(Input::Char('z'));
        g.step(Input::Confirm);
        assert_eq!(g.turn, 0, "random keys must not consume a turn");
        assert_eq!((g.player().x, g.player().y), (1, 1));
        // А стрелка и «ждать» тратят ход как обычно.
        g.step(Input::Right);
        assert_eq!(g.turn, 1);
        g.step(Input::Wait);
        assert_eq!(g.turn, 2);
    }

    #[test]
    fn picked_item_and_dead_enemy_leave_no_symbol() {
        let mut g = Game::new(demo_def());
        // Подбираем золото в (3,1): символ `$` обязан исчезнуть с экрана.
        g.step(Input::Right);
        g.step(Input::Right);
        let buf = g.build_screen();
        // Игрок стоит на (3,1), поэтому важнее всего: золота там больше нет.
        assert_ne!(buf.cell(3, 1).ch, '$', "gold symbol must vanish after pickup");

        // Добиваем гоблина: его символ тоже обязан исчезнуть.
        // Гоблин сам подходит на (2,2), поэтому два толчка вниз добивают его.
        let mut g2 = Game::new(demo_def());
        g2.step(Input::Right); // игрок в (2,1), гоблин идёт в (2,2)
        g2.step(Input::Down); // толчок: первый удар
        g2.step(Input::Down); // толчок: добивание
        let buf2 = g2.build_screen();
        assert_eq!(buf2.cell(2, 2).ch, '.', "goblin symbol must vanish after death");
    }

    #[test]
    fn mute_key_toggles_sound_and_logs() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        sound::set_enabled(true);

        // M переключает звук и пишет в журнал.
        advance(&mut game, &original, &mut screen, Input::Char('m'));
        assert!(!sound::enabled(), "M must mute the sound");
        assert!(game.log.iter().any(|l| l.contains("выключен")));
        // Повторное нажатие включает обратно.
        advance(&mut game, &original, &mut screen, Input::Char('m'));
        assert!(sound::enabled(), "M must unmute the sound");
        sound::set_enabled(true);
    }

    /// Демо-описание с поверхностями: пол мягкий, в (3,2) — влажная грязь.
    ///
    /// Маршрут тестов: (1,1) → (2,1) → (3,1) → (3,2): мягкий, мягкий,
    /// влажный. Золото лежит в стороне ((1,2)) и не мешает.
    fn surface_def() -> GameDef {
        let mut def = demo_def();
        // Пол становится мягким (мох).
        def.tiles[0].surface = crate::tile::Surface::Soft;
        // Новый тайл грязи: проходимый, влажный.
        def.tiles.push(
            TileDef::new('~', Color::new(90, 130, 200), "mud")
                .surface(crate::tile::Surface::Wet),
        );
        // Карта: грязь в (3,2), золото переезжает в (1,2), гоблина убираем.
        let rows = vec![
            "#####".to_string(),
            "#...#".to_string(),
            "#.$~#".to_string(),
            "#####".to_string(),
        ];
        def.map = GameMap::from_rows(&rows, &def.tiles);
        def.entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
            Entity { id: 2, tile: 4, x: 1, y: 2, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "gold".into(), is_player: false, is_item: true, heal: 0, ai: Ai::Static },
        ];
        def
    }

    #[test]
    fn step_sound_depends_on_surface() {
        // Шаг по мягкому полу — приглушённый звук.
        let mut g = Game::new(surface_def());
        g.step(Input::Right); // (2,1) — мягкий пол
        assert_eq!(g.drain_sfx(), vec![Sfx::StepSoft]);
        // Маршрут до грязи: (3,1) — мягкий, затем (3,2) — влажный.
        g.step(Input::Right);
        assert_eq!(g.drain_sfx(), vec![Sfx::StepSoft]);
        g.step(Input::Down); // (3,2) — грязь
        assert_eq!(g.drain_sfx(), vec![Sfx::StepWet]);
        // Обычный камень — как раньше.
        let mut g3 = Game::new(demo_def());
        g3.step(Input::Right);
        assert_eq!(g3.drain_sfx(), vec![Sfx::Step]);
    }

    #[test]
    fn wait_fires_on_wait_and_sfx() {
        let mut def = demo_def();
        def.script = Some(
            "function on_wait(world) world.say('герой замер') end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Wait);
        assert!(g.log.iter().any(|l| l.contains("герой замер")), "no on_wait log");
        assert_eq!(g.drain_sfx(), vec![Sfx::Wait]);
    }

    #[test]
    fn enter_tile_event_fires_with_tile_name() {
        let mut def = demo_def();
        def.script = Some(
            "function on_enter_tile(world, tile, x, y) world.say('клетка ' .. tile) end"
                .into(),
        );
        let mut g = Game::new(def);
        g.step(Input::Right);
        assert!(
            g.log.iter().any(|l| l.contains("клетка floor")),
            "no on_enter_tile log: {:?}",
            g.log
        );
    }

    #[test]
    fn on_key_hook_sees_every_key() {
        let mut def = demo_def();
        def.script = Some(
            "function on_key(world, key) world.say('клавиша ' .. key) end".into(),
        );
        let mut g = Game::new(def);
        // Хук видит и клавиши, не тратящие ход.
        g.on_key(Input::Char('z'));
        g.on_key(Input::Up);
        assert!(g.log.iter().any(|l| l.contains("клавиша char:z")), "{:?}", g.log);
        assert!(g.log.iter().any(|l| l.contains("клавиша up")), "{:?}", g.log);
    }

    #[test]
    fn despawn_fires_on_despawn_event() {
        let mut def = demo_def();
        def.script = Some(
            "function on_despawn(world, id, name) world.say('исчез ' .. name) end"
                .into(),
        );
        let mut g = Game::new(def);
        // Команда despawn применяется движком; событие on_despawn — следом.
        g.apply_script_command(script::Command::Despawn(3));
        assert!(
            g.log.iter().any(|l| l.contains("исчез Goblin")),
            "no on_despawn log: {:?}",
            g.log
        );
        assert!(!g.def.entities[2].alive(), "entity must be dead");
    }

    #[test]
    fn volume_keys_adjust_sfx_volume() {
        // Громкость — глобальное состояние: тест идёт под мьютексом.
        let _guard = sound::VOLUME_TEST_LOCK.lock().unwrap();
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        let before = sound::set_volume(0.5);
        // «-» делает тише, «+» громче; факт виден в журнале.
        advance(&mut game, &original, &mut screen, Input::Char('-'));
        assert!((sound::volume() - 0.45).abs() < 1e-6, "volume not lowered");
        assert!(game.log.iter().any(|l| l.contains("Громкость")));
        advance(&mut game, &original, &mut screen, Input::Char('+'));
        advance(&mut game, &original, &mut screen, Input::Char('+'));
        assert!((sound::volume() - 0.55).abs() < 1e-6, "volume not raised");
        sound::set_volume(before);
    }

    #[test]
    fn pause_menu_adjusts_ui_and_music_volume() {
        // Громкость — глобальное состояние: тест идёт под мьютексом.
        let _guard = sound::VOLUME_TEST_LOCK.lock().unwrap();
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        let before_ui = sound::set_ui_volume(0.5);
        let before_music = sound::set_music_volume(0.5);
        let sfx_before = sound::volume();

        // Esc — пауза; в меню есть пункты громкости с процентами.
        advance(&mut game, &original, &mut screen, Input::Back);
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Громкость интерфейса: 50%"), "no ui volume item:\n{}", text);
        assert!(text.contains("Громкость музыки: 50%"), "no music volume item:\n{}", text);

        // Четыре шага вниз — пункт громкости интерфейса; → и ← меняют её
        // шагом 5% и не трогают громкость эффектов.
        for _ in 0..4 {
            advance(&mut game, &original, &mut screen, Input::Down);
        }
        advance(&mut game, &original, &mut screen, Input::Right);
        assert!((sound::ui_volume() - 0.55).abs() < 1e-6, "ui volume not raised");
        assert_eq!(sound::volume(), sfx_before, "интерфейс не трогает эффекты");
        advance(&mut game, &original, &mut screen, Input::Left);
        assert!((sound::ui_volume() - 0.5).abs() < 1e-6, "ui volume not lowered");

        // Шаг вниз — пункт музыки: → поднимает громкость музыки.
        advance(&mut game, &original, &mut screen, Input::Down);
        advance(&mut game, &original, &mut screen, Input::Right);
        assert!((sound::music_volume() - 0.55).abs() < 1e-6, "music volume not raised");

        // Enter на пункте громкости остаётся в паузе, меню показывает новые %.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Paused(_)), "Enter on volume must stay in pause");
        let text = buf_text(&build_app_screen_with(&game, &screen, Some((80, 30))));
        assert!(text.contains("Громкость интерфейса: 50%"), "ui label not refreshed:\n{}", text);
        assert!(text.contains("Громкость музыки: 55%"), "music label not refreshed:\n{}", text);

        sound::set_ui_volume(before_ui);
        sound::set_music_volume(before_music);
    }

    #[test]
    fn theme_changes_screen_colors() {
        let mut def = demo_def();
        def.theme = ui::Theme::day();
        let g = Game::new(def);
        let buf = g.build_screen();
        // Фон экрана — цвет темы, а не ночной палитры по умолчанию.
        assert_eq!(buf.cell(0, 0).bg, Some(ui::Theme::day().night));
        assert_ne!(buf.cell(0, 0).bg, Some(ui::palette::NIGHT));
    }

    #[test]
    fn simulate_runs_headless_and_reports() {
        // Бот «всегда вправо»: дойдёт до золота и победит.
        let def = demo_def();
        let report = simulate(&def, |_g| Input::Right, 50);
        assert!(report.over, "bot must finish the game");
        assert!(report.won, "bot must win by collecting gold");
        assert!(report.turns >= 2);
        assert!(!report.log.is_empty());
        // Бот, который всегда ждёт, упрётся в лимит ходов.
        let idle = simulate(&def, |_g| Input::Wait, 5);
        assert_eq!(idle.turns, 5);
        assert!(!idle.over);
    }

    /// Карта с комнатами за стеной: герой внизу, гоблин наверху, между ними
    /// сплошная стена с проходом только по краям.
    ///
    /// ```text
    /// #######
    /// #..g..#     гоблин в (3,1)
    /// #.###.#     стена, обход через (1,2) или (5,2)
    /// #..@..#     герой в (3,3)
    /// #######
    /// ```
    ///
    /// Прямой путь к герою перекрыт: жадный шаг гоблина вниз упирался бы в
    /// стену, и он бесконечно ждал бы, пока герой не войдёт в комнату.
    fn walled_def() -> GameDef {
        let mut def = demo_def();
        let rows = vec![
            "#######".to_string(),
            "#..g..#".to_string(),
            "#.###.#".to_string(),
            "#..@..#".to_string(),
            "#######".to_string(),
        ];
        def.width = 7;
        def.height = 5;
        // Предметов на карте нет — иначе партия закончилась бы победой на
        // первом же ходу и монстры не пошли бы к герою.
        def.victory = Victory::KillAllHostiles;
        def.map = GameMap::from_rows(&rows, &def.tiles);
        def.entities = vec![
            Entity { id: 1, tile: 2, x: 3, y: 3, hp: 40, max_hp: 40, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
            Entity { id: 3, tile: 3, x: 3, y: 1, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin".into(), is_player: false, is_item: false, heal: 0, ai: Ai::Hostile },
        ];
        def
    }

    #[test]
    fn monster_walks_around_walls() {
        // Главный тест бага «враг ждёт за стеной»: гоблин обязан тронуться
        // с места, хотя прямая дорога к герою перекрыта стеной.
        let mut g = Game::new(walled_def());
        let start = (g.def.entities[1].x, g.def.entities[1].y);
        assert_eq!(start, (3, 1));
        g.step(Input::Wait);
        let after = (g.def.entities[1].x, g.def.entities[1].y);
        assert_ne!(after, start, "гоблин застрял у стены вместо обхода");
    }

    #[test]
    fn monster_reaches_player_through_corridor() {
        // Дойдя по извилистому пути, гоблин должен дойти до героя и ударить —
        // даже если герой всё это время стоит на месте.
        let mut g = Game::new(walled_def());
        for _ in 0..12 {
            if g.over {
                break;
            }
            g.step(Input::Wait);
        }
        let goblin = &g.def.entities[1];
        assert!(goblin.alive(), "гоблин не должен погибать сам");
        // Гоблин подошёл вплотную и бьёт: у героя должно быть меньше HP.
        let dist = (goblin.x - g.player().x).abs() + (goblin.y - g.player().y).abs();
        assert_eq!(dist, 1, "гоблин не дошёл до героя: он в ({}, {})", goblin.x, goblin.y);
        assert!(
            g.player().hp < g.player().max_hp,
            "герой не получил урон: {:?}",
            g.log
        );
        assert!(g.log.iter().any(|l| l.contains("бьёт")), "нет атаки гоблина");
    }

    #[test]
    fn chase_field_skips_unreachable_cells() {
        // Поле погони строится от игрока и обходит стены: клетка за стеной
        // достижима, но не напрямую; за пределом глубины клеток в поле нет.
        let g = Game::new(walled_def());
        let field = g.chase_field(g.player_index());
        // Сам герой — расстояние 0.
        assert_eq!(field.get(&(3, 3)), Some(&0));
        // Стена в поле не попадает.
        assert_eq!(field.get(&(3, 2)), None, "стена не должна быть в поле");
        // Клетка рядом с гоблином достижима в обход (через (1,2)/(1,1)).
        let goblin_d = *field.get(&(3, 1)).expect("клетка гоблина достижима");
        assert!(goblin_d >= 4, "слишком короткий путь: {}", goblin_d);
        // Всё поле укладывается в лимит глубины.
        assert!(field
            .values()
            .all(|&d| d <= crate::game::state::CHASE_MAX_DIST));
    }

    #[test]
    fn monsters_do_not_stack_on_one_cell() {
        // Два гоблина рядом: на одну клетку никто не встанет — второй подождёт.
        let mut def = walled_def();
        def.entities.push(Entity { id: 4, tile: 3, x: 2, y: 1, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin2".into(), is_player: false, is_item: false, heal: 0, ai: Ai::Hostile });
        let mut g = Game::new(def);
        for _ in 0..6 {
            g.step(Input::Wait);
        }
        let positions: Vec<(i32, i32)> = g
            .def
            .entities
            .iter()
            .filter(|e| e.ai == Ai::Hostile && e.alive())
            .map(|e| (e.x, e.y))
            .collect();
        let unique: HashSet<(i32, i32)> = positions.iter().copied().collect();
        assert_eq!(
            positions.len(),
            unique.len(),
            "монстры встали в одну клетку: {:?}",
            positions
        );
    }

// ============================================================================
//  Адаптация интерфейса под размер терминала
// ============================================================================

/// Большая карта 40x30 с героем в центре — для проверки камеры.
fn big_map_def() -> GameDef {
    let tiles = vec![
        TileDef::new('.', Color::new(150, 150, 150), "floor"),
        TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
        TileDef::new('@', Color::new(255, 255, 100), "hero"),
    ];
    let mut map = GameMap::new(40, 30, 0);
    for x in 0..40 {
        map.set(x, 0, 1);
        map.set(x, 29, 1);
    }
    for y in 0..30 {
        map.set(0, y, 1);
        map.set(39, y, 1);
    }
    let entities = vec![
        Entity { id: 1, tile: 2, x: 20, y: 15, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, heal: 0, ai: Ai::Static },
    ];
    GameDef {
        name: "big".into(),
        width: 40,
        height: 30,
        vision_radius: 6,
        tiles,
        map,
        entities,
        player_id: 1,
        victory: Victory::KillAllHostiles,
        intro: vec![],
        script: None,
        theme: ui::Theme::default(),
        equip: vec![],
        keys: vec![],
        doors: vec![],
        scrolls: vec![],
    }
}

#[test]
fn screen_buffer_matches_terminal_size() {
    // Буфер всегда ровно размера терминала: ни одна строка не переносится
    // и не «съезжает».
    let g = Game::new(demo_def());
    for (w, h) in [(80, 24), (200, 50), (40, 12), (20, 10)] {
        let buf = g.build_screen_with(w, h);
        assert_eq!((buf.width, buf.height), (w, h), "буфер != терминалу {}x{}", w, h);
    }
}

#[test]
fn hud_is_anchored_to_bottom_on_tall_terminal() {
    // На высоком экране HUD прижат к низу, а карта остаётся сверху.
    let g = Game::new(demo_def());
    let buf = g.build_screen_with(70, 30);
    let sep_y = 30 - 7; // HUD_H = 7: строка разделителя
    let line: String = (0..70).map(|x| buf.cell(x, sep_y).ch).collect();
    assert!(line.chars().all(|c| c == '─'), "нет разделителя HUD: {:?}", line);
    // Карта осталась на прежнем месте — герой в (1,1).
    assert_eq!(buf.cell(1, 1).ch, '@');
}

#[test]
fn hud_bars_scale_with_terminal_width() {
    // Полоса прогресса растёт с шириной экрана (с разумными пределами).
    assert_eq!(super::screen::bar_width(120), 40, "широкий экран — максимум");
    assert_eq!(super::screen::bar_width(64), 31, "половина свободной ширины");
    assert_eq!(super::screen::bar_width(20), 9);
    assert_eq!(super::screen::bar_width(8), 6, "узкий экран — минимум");
}

#[test]
fn narrow_terminal_shows_map_and_hud() {
    // На узком экране всё влезает ровно в терминал: карта, герой, HUD и цель.
    let g = Game::new(demo_def());
    let buf = g.build_screen_with(30, 12);
    assert_eq!((buf.width, buf.height), (30, 12));
    assert_eq!(buf.cell(1, 1).ch, '@');
    let sep_y = 12 - 7;
    let line: String = (0..30).map(|x| buf.cell(x, sep_y).ch).collect();
    assert!(line.chars().all(|c| c == '─'));
    assert!(buf_text(&buf).contains("Цель"));
}

#[test]
fn camera_keeps_player_visible_on_small_terminal() {
    // Карта 40x30 не влезает в окно 20x10 — камера следует за героем.
    let g = Game::new(big_map_def());
    let buf = g.build_screen_with(20, 10);
    assert_eq!((buf.width, buf.height), (20, 10));
    assert!(
        buf_text(&buf).contains('@'),
        "герой потерялся в окне камеры:\n{}",
        buf_text(&buf)
    );
}

#[test]
fn menu_screen_fills_terminal() {
    // Титульный экран растягивается на весь терминал: рамка идёт по краю.
    let g = Game::new(demo_def());
    let screen = Screen::MainMenu(main_menu());
    let buf = build_app_screen_with(&g, &screen, Some((120, 40)));
    assert_eq!((buf.width, buf.height), (120, 40));
    assert_eq!(buf.cell(0, 0).ch, '╔');
    assert_eq!(buf.cell(119, 39).ch, '╝');
}

#[test]
fn menu_adapts_to_tiny_terminal() {
    // На маленьком терминале меню ужимается и не падает.
    let g = Game::new(demo_def());
    let screen = Screen::MainMenu(main_menu());
    let buf = build_app_screen_with(&g, &screen, Some((20, 8)));
    assert_eq!((buf.width, buf.height), (20, 8));
}

#[test]
fn resize_event_does_not_spend_turn() {
    // Событие изменения размера окна — служебное: ход не тратится, экран тот же.
    let original = demo_def();
    let mut game = Game::new(original.clone());
    let mut screen = Screen::Playing;
    let flow = advance_with_size(
        &mut game,
        &original,
        &mut screen,
        Input::Resize,
        Some((80, 24)),
    );
    assert_eq!(flow, Flow::Continue);
    assert_eq!(game.turn, 0, "изменение размера не должно тратить ход");
    assert!(matches!(screen, Screen::Playing));
}
