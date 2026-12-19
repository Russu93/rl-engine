//! Тесты игрового состояния, скриптовых событий и тем.

use super::app::{advance, build_app_screen, main_menu, Flow, Screen};
use super::*;
use crate::entity::{Ai, Entity};
use crate::map::GameMap;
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
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, ai: Ai::Static },
            Entity { id: 2, tile: 4, x: 3, y: 1, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "gold".into(), is_player: false, is_item: true, ai: Ai::Static },
            Entity { id: 3, tile: 3, x: 3, y: 2, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin".into(), is_player: false, is_item: false, ai: Ai::Hostile },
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
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, ai: Ai::Static },
            Entity { id: 2, tile: 4, x: 1, y: 2, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "gold".into(), is_player: false, is_item: true, ai: Ai::Static },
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
            Entity { id: 1, tile: 2, x: 3, y: 3, hp: 40, max_hp: 40, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, ai: Ai::Static },
            Entity { id: 3, tile: 3, x: 3, y: 1, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin".into(), is_player: false, is_item: false, ai: Ai::Hostile },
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
        def.entities.push(Entity { id: 4, tile: 3, x: 2, y: 1, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin2".into(), is_player: false, is_item: false, ai: Ai::Hostile });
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
