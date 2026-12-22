//! Каркас нового проекта: `rlc new <имя> [--template T]` раскладывает скелет
//! рогалика.
//!
//! Создаются три файла в новой папке:
//!
//!   * `<имя>.rgl` — минимальное, но рабочее описание игры (тайлы, карта,
//!     сущности, условие победы, подключение скрипта);
//!   * `game.lua` — Lua-скрипт с примерами обработчиков событий;
//!   * `README.md` — короткая инструкция: как запустить и что менять.
//!
//! Шаблоны (`--template`): `basic` — комната с золотом и гоблином (по
//! умолчанию), `arena` — арена с волнами врагов (`victory kill`),
//! `dark` — тёмная пещера с ключом и запертой дверью (`theme inferno`).
//!
//! Папка должна быть свободна (или отсутствовать): `rlc new` не затирает
//! существующие файлы — это защита от случайной потери работы.

use std::path::Path;

/// Шаблон каркаса проекта.
///
/// Определяет раскладку карты, набор сущностей, условие победы, тему и
/// стартовый Lua-скрипт. [`parse_template`] разбирает строку `--template`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    /// Комната с золотом и гоблином: классический «собери всё золото».
    Basic,
    /// Арена с волнами врагов: победа — перебить всех (`victory kill`).
    Arena,
    /// Тёмная пещера с ключом и запертой дверью (`theme inferno`).
    Dark,
}

impl Template {
    /// Все шаблоны по порядку (для справки и документации).
    pub const ALL: [Template; 3] = [Template::Basic, Template::Arena, Template::Dark];

    /// Имя шаблона для CLI: `basic`, `arena`, `dark`.
    pub fn name(&self) -> &'static str {
        match self {
            Template::Basic => "basic",
            Template::Arena => "arena",
            Template::Dark => "dark",
        }
    }

    /// Короткое описание шаблона (для справки `rlc help`).
    pub fn description(&self) -> &'static str {
        match self {
            Template::Basic => "комната с золотом и гоблином (victory collect)",
            Template::Arena => "арена с волнами врагов (victory kill)",
            Template::Dark => "тёмная пещера: ключ, запертая дверь, тема inferno",
        }
    }
}

/// Разбирает имя шаблона из строки `--template` (без учёта регистра).
pub fn parse_template(s: &str) -> Result<Template, String> {
    match s.to_ascii_lowercase().as_str() {
        "basic" => Ok(Template::Basic),
        "arena" => Ok(Template::Arena),
        "dark" => Ok(Template::Dark),
        other => Err(format!(
            "unknown template '{}'; available: {}",
            other,
            Template::ALL
                .iter()
                .map(|t| t.name())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Создаёт проект `<имя>` в папке `dir` (относительно текущего каталога)
/// по шаблону [`Template::Basic`].
pub fn create(name: &str, dir: &str) -> Result<(), String> {
    create_with_template(name, dir, Template::Basic)
}

/// Создаёт проект `<имя>` в папке `dir` по выбранному шаблону.
///
/// Возвращает `Ok(())` и печатает подсказку по запуску; `Err` — если папка
/// уже существует или файл не удаётся записать.
pub fn create_with_template(name: &str, dir: &str, template: Template) -> Result<(), String> {
    // Имя проекта — хотя бы один печатный символ без разделителей пути.
    if name.is_empty() || name.contains('/') || name.contains('\\') || name == "." || name == ".."
    {
        return Err(format!("некорректное имя проекта '{}'", name));
    }

    let root = Path::new(dir);
    // Папка должна быть свободна: не затираем чужую работу.
    if root.exists() {
        return Err(format!("папка '{}' уже существует", dir));
    }
    std::fs::create_dir_all(root)
        .map_err(|e| format!("cannot create '{}': {}", dir, e))?;

    // --- Файлы каркаса ---
    let rgl = scaffold_rgl(name, template);
    let lua = scaffold_lua(template);
    let readme = scaffold_readme(name, template);

    write(root.join(format!("{}.rgl", name)), &rgl)?;
    write(root.join("game.lua"), &lua)?;
    write(root.join("README.md"), &readme)?;

    // Самопроверка: каркас обязан разбираться парсером (иначе шаблон сломан).
    let src = std::fs::read_to_string(root.join(format!("{}.rgl", name)))
        .map_err(|e| format!("cannot read back rgl: {}", e))?;
    crate::rlc::parser::parse_with_base(&src, Some(root))?;

    println!("created project '{}' in {}/", name, dir);
    if template != Template::Basic {
        println!("template:         {} ({})", template.name(), template.description());
    }
    println!("play it with:   rlc run {}/{}.rgl", dir, name);
    println!("build binary:   rlc build {}/{}.rgl", dir, name);
    Ok(())
}

/// Записывает файл, превращая ошибки ввода-вывода в понятные сообщения.
fn write(path: impl AsRef<Path>, content: &str) -> Result<(), String> {
    let path = path.as_ref();
    std::fs::write(path, content)
        .map_err(|e| format!("cannot write '{}': {}", path.display(), e))
}

/// Шаблон `.rgl` для выбранного [`Template`].
fn scaffold_rgl(name: &str, template: Template) -> String {
    match template {
        Template::Basic => scaffold_rgl_basic(name),
        Template::Arena => scaffold_rgl_arena(name),
        Template::Dark => scaffold_rgl_dark(name),
    }
}

/// Строки карты `.rgl`: кавычки навешиваются в коде, а не в raw-строке —
/// в ней последовательность `"#` обрубила бы литерал.
fn map_block(rows: &[&str]) -> String {
    rows.iter()
        .map(|r| format!("\"{}\"", r))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Шаблон `basic`: комната с героем, золотом и гоблином (победный сбор).
fn scaffold_rgl_basic(name: &str) -> String {
    let rows = [
        "########################",
        "#......................#",
        "#..@...................#",
        "#......................#",
        "#...........$..........#",
        "#..............g.......#",
        "#...................$..#",
        "#......................#",
        "########################",
    ];
    format!(
        r#"game "{name}"
size 24 9
vision 6
victory collect
msg "Найди всё золото и вернись живым."
msg "Стрелки — движение, . — пропустить ход."

tile floor . gray walk see stone
tile wall  # dark_gray solid opaque stone
tile hero  @ yellow walk see stone
tile goblin g red walk see stone
tile gold  $ gold walk see stone

map {{
{map}
}}

entity hero   Hero   3  2  hp 12 atk 3 def 1 player
entity gold   Gold  12  4  item
entity gold   Gold  20  6  item
entity goblin Goblin 15 5  hp 5 atk 2 def 0 hostile

script "game.lua"
"#,
        name = name,
        map = map_block(&rows)
    )
}

/// Шаблон `arena`: арена с волнами врагов, победа — перебить всех.
fn scaffold_rgl_arena(name: &str) -> String {
    let rows = [
        "########################",
        "#......................#",
        "#..@...................#",
        "#......................#",
        "#..g...................#",
        "#......................#",
        "#...................g..#",
        "#......................#",
        "########################",
    ];
    format!(
        r#"game "{name}"
size 24 9
vision 6
victory kill
msg "Арена: перебей всех гоблинов."
msg "За каждым падением встаёт новый — держись до последней волны."
msg "Стрелки — движение, . — пропустить ход."

tile floor . gray walk see stone
tile wall  # dark_gray solid opaque stone
tile hero  @ yellow walk see stone
tile goblin g red walk see stone
tile potion ! magenta walk see stone

map {{
{map}
}}

entity hero   Hero   3  2  hp 14 atk 3 def 1 player
entity goblin Goblin 3  4  hp 5 atk 2 def 0 hostile
entity goblin Goblin 20 6  hp 5 atk 2 def 0 hostile

# Припас на арене: зелье лечит 6 HP.
entity potion Potion 8 4 item heal 6

script "game.lua"
"#,
        name = name,
        map = map_block(&rows)
    )
}

/// Шаблон `dark`: тёмная пещера с ключом и запертой дверью (тема inferno).
fn scaffold_rgl_dark(name: &str) -> String {
    let rows = [
        "########################",
        "#......#...............#",
        "#..@...#...............#",
        "#......#...............#",
        "#......#....g..........#",
        "#......#...............#",
        "#.k....#....g..........#",
        "#......#...............#",
        "########################",
    ];
    format!(
        r#"game "{name}"
size 24 9
vision 4
victory kill
theme inferno
msg "Тёмная пещера. Ключ лежит слева, за дверью — скелеты."
msg "Упор в запертую дверь тратит ход: без ключа она не откроется."
msg "Стрелки — движение, . — пропустить ход."

tile floor . gray walk see stone
tile wall  # dark_gray solid opaque stone
tile hero  @ yellow walk see stone
tile door  + brown solid opaque stone
tile door_o / light_gray walk see stone
tile key   k gold walk see stone
tile skeleton s red walk see stone

map {{
{map}
}}

entity hero Hero 3 2 hp 12 atk 3 def 1 player

# Ключ RedKey подходит к замку `red`; при открытии тратится.
entity key RedKey 2 6 item key red

# Дверь: закрытый тайл `door` -> открытый тайл `door_o` (проходимый).
door red door door_o

# Скелеты за дверью: hp 6, atk 3, def 1.
entity skeleton Skeleton 11 4 hp 6 atk 3 def 1 hostile
entity skeleton Skeleton 11 6 hp 6 atk 3 def 1 hostile

script "game.lua"
"#,
        name = name,
        map = map_block(&rows)
    )
}

/// Шаблон `game.lua` для выбранного [`Template`].
fn scaffold_lua(template: Template) -> String {
    match template {
        Template::Basic => scaffold_lua_basic(),
        Template::Arena => scaffold_lua_arena(),
        Template::Dark => scaffold_lua_dark(),
    }
}

/// Lua-шаблон `basic`: обработчики событий с комментариями-подсказками.
fn scaffold_lua_basic() -> String {
    r#"-- Скрипт игры: обработчики событий Lua 5.4.
-- Первый аргумент каждого обработчика — таблица `world` (состояние и API).
-- Полный список событий и API: docs/scripting.md в репозитории rl-engine.

function on_start(world)
    world.say("Скрипт активен. Удачи!")
end

-- Конец каждого полного хода.
function on_turn(world)
    -- Пример: каждые 10 ходов монстры зовут на помощь.
    if world.turn % 10 == 0 and world.hostiles_left > 0 then
        world.say("Гоблины что-то обсуждают в глубине...")
    end
end

-- Игрок вступил на клетку (имя тайла, координаты).
function on_enter_tile(world, tile, x, y)
    if tile == 'gold' then
        -- Звук подбора проигрывает сам движок; здесь — своё сообщение.
        world.say("Что-то блеснуло под ногами...")
    end
end

-- Победа/поражение: won = true, если игра закончилась победой.
function on_end(world, won)
    if won then
        world.say("Подземелье покорено!")
    else
        world.say("В следующий раз повезёт больше.")
    end
end
"#
    .to_string()
}

/// Lua-шаблон `arena`: волны врагов — за каждым падением встаёт новый.
fn scaffold_lua_arena() -> String {
    r#"-- Скрипт арены: волны гоблинов.
-- За каждым падением врага встаёт новый — пока не кончатся волны.

local waves = 3      -- волн на каждого гоблина стартовой карты
local spawned = {}   -- имя врага -> сколько раз уже возродился

function on_start(world)
    world.say("Арена. Гоблинов: "..world.hostiles_left..". Держись!")
end

-- Враг повержен: возможно, пора новая волна.
function on_kill(world, name, x, y)
    if name == 'Goblin' then
        spawned[name] = (spawned[name] or 0) + 1
        if spawned[name] <= waves then
            world.spawn({ tile = 'goblin', name = 'Goblin',
                          x = x, y = y, hp = 5, attack = 2, defense = 0,
                          hostile = true })
            world.say("На месте павшего встаёт новый гоблин!")
        else
            world.say("Последний гоблин пал. Арена твоя!")
        end
    end
end

-- Победа/поражение: won = true, если игра закончилась победой.
function on_end(world, won)
    if won then
        world.say("Арена пройдена!")
    else
        world.say("Арена забрала ещё одного бойца.")
    end
end
"#
    .to_string()
}

/// Lua-шаблон `dark`: тёмная пещера — свет тусклый, за дверью скелеты.
fn scaffold_lua_dark() -> String {
    r#"-- Скрипт тёмной пещеры: подсказки и атмосфера.
-- Ключ лежит слева; за запертой дверью — два скелета.

function on_start(world)
    world.say("Тьма. Кругозор маленького фонаря не велик.")
end

-- Игрок вступил на клетку (имя тайла, координаты).
function on_enter_tile(world, tile, x, y)
    if tile == 'key' then
        world.say("Ключ! Теперь дверь поддастся.")
    elseif tile == 'door_o' then
        world.say("Ты открыл дверь. Из темноты слышны щелчки костей...")
    end
end

-- Дверь открыта (замок, координаты).
function on_open_door(world, lock, x, y)
    world.say("Замок '".lock.."' щёлкнул и поддался.")
end

-- Победа/поражение: won = true, если игра закончилась победой.
function on_end(world, won)
    if won then
        world.say("Пещера очищена. Свет вернулся.")
    else
        world.say("Тьма забрала тебя.")
    end
end
"#
    .to_string()
}

/// Шаблон `README.md`: как запустить проект и куда расти дальше.
fn scaffold_readme(name: &str, template: Template) -> String {
    let (goal, tips) = match template {
        Template::Basic => (
            "Собери всё золото и не дай гоблину победить.",
            "* новое поведение — обработчики событий в `game.lua`;\n* звуки — `world.sfx(\"attack\")` и др. (список: docs/scripting.md).",
        ),
        Template::Arena => (
            "Перебей все волны гоблинов: за каждым падением встаёт новый.",
            "* волны задаёт переменная `waves` в `game.lua`;\n* новое поведение — обработчики событий `on_kill`, `on_end`.",
        ),
        Template::Dark => (
            "Найди ключ слева, открой запертую дверь и разбери скелетов.",
            "* новый замок — директива `door <замок> <тайл> <открытый-тайл>`;\n* ключ — предмет с флагом `key <замок>`;\n* темы — `theme inferno` (см. docs/rgl-language.md).",
        ),
    };
    format!(
        r#"# {name}

Рогалик на движке rl-engine (шаблон `{template}`).

Цель: {goal}

## Запуск

```sh
rlc run {name}.rgl      # играть сразу из .rgl
rlc check {name}.rgl    # проверить описание игры
rlc build {name}.rgl    # собрать нативный бинарник
```

## Структура

* `{name}.rgl` — тайлы, карта, сущности, условие победы;
* `game.lua` — Lua-скрипт игровой логики (события `on_start`, `on_turn`, ...).

## Куда расти

{tips}
"#,
        name = name,
        template = template.name(),
        goal = goal,
        tips = tips
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Разбирает `.rgl` каркаса как есть: с директивой `script` и базовым
    /// каталогом, где лежит `game.lua` (его нет — поэтому без скрипта).
    fn parse_scaffold(rgl: &str) -> crate::game::GameDef {
        let without_script: String = rgl
            .lines()
            .filter(|l| !l.starts_with("script "))
            .collect::<Vec<_>>()
            .join("\n");
        crate::rlc::parser::parse_with_base(&without_script, None).expect("каркас должен разбираться")
    }

    #[test]
    fn scaffold_parses_as_valid_game() {
        // Каркас basic должен быть валидным .rgl (директиву `script`
        // убираем: в тесте нет базового каталога с game.lua).
        let def = parse_scaffold(&scaffold_rgl("testgame", Template::Basic));
        assert_eq!(def.name, "testgame");
        // Карта каркаса — ровно 24x9, герой и сущности на месте.
        assert_eq!(def.width, 24);
        assert_eq!(def.height, 9);
        assert_eq!(def.entities.len(), 4);
    }

    #[test]
    fn all_templates_parse_as_valid_games() {
        // Каждый шаблон обязан разбираться парсером (иначе шаблон сломан).
        for t in Template::ALL {
            let def = parse_scaffold(&scaffold_rgl("tgame", t));
            assert_eq!(def.name, "tgame", "шаблон {}", t.name());
            assert_eq!(def.width, 24, "шаблон {}", t.name());
            assert_eq!(def.height, 9, "шаблон {}", t.name());
            assert!(!def.entities.is_empty(), "шаблон {} пуст", t.name());
            // У каждого каркаса есть герой.
            assert!(
                def.entities.iter().any(|e| e.is_player),
                "шаблон {} без героя",
                t.name()
            );
        }
        // Разные шаблоны дают разное число сущностей и условия победы.
        let basic = parse_scaffold(&scaffold_rgl("g", Template::Basic));
        let arena = parse_scaffold(&scaffold_rgl("g", Template::Arena));
        let dark = parse_scaffold(&scaffold_rgl("g", Template::Dark));
        assert_eq!(basic.entities.len(), 4);
        assert_eq!(arena.entities.len(), 4); // герой + 2 гоблина + зелье
        assert_eq!(dark.entities.len(), 4); // герой + ключ + 2 скелета
        assert_eq!(dark.victory, crate::game::Victory::KillAllHostiles);
        assert_eq!(arena.victory, crate::game::Victory::KillAllHostiles);
        // У тёмного шаблона есть запертая дверь и ключ.
        assert_eq!(dark.doors.len(), 1);
        assert_eq!(dark.keys.len(), 1);
    }

    #[test]
    fn template_names_round_trip() {
        // parse_template принимает все имена (в т.ч. в верхнем регистре)
        // и отклоняет неизвестное со списком доступных.
        assert_eq!(parse_template("basic").unwrap(), Template::Basic);
        assert_eq!(parse_template("ARENA").unwrap(), Template::Arena);
        assert_eq!(parse_template("Dark").unwrap(), Template::Dark);
        let err = parse_template("nope").expect_err("неизвестный шаблон");
        assert!(err.contains("unknown template"), "{}", err);
        assert!(err.contains("basic") && err.contains("arena") && err.contains("dark"), "{}", err);
    }

    #[test]
    fn create_writes_project_and_refuses_existing() {
        // Каркас раскладывается на диск и не затирает занятую папку.
        let dir = std::env::temp_dir().join("rlc_new_test_project");
        let _ = std::fs::remove_dir_all(&dir);
        let dir_str = dir.to_str().expect("utf8 path").to_string();
        create("mygame", &dir_str).expect("create");
        assert!(dir.join("mygame.rgl").exists(), "rgl not written");
        assert!(dir.join("game.lua").exists(), "lua not written");
        assert!(dir.join("README.md").exists(), "readme not written");
        // Второй вызов в занятую папку — ошибка.
        let err = create("mygame", &dir_str).expect_err("занятая папка");
        assert!(err.contains("уже существует"), "непонятная ошибка: {}", err);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_with_template_writes_template_files() {
        // Проект по шаблону arena: .rgl содержит victory kill, README —
        // имя шаблона; game.lua арены знает про волны.
        let dir = std::env::temp_dir().join("rlc_new_test_arena");
        let _ = std::fs::remove_dir_all(&dir);
        let dir_str = dir.to_str().expect("utf8 path").to_string();
        create_with_template("arenagame", &dir_str, Template::Arena).expect("create arena");
        let rgl = std::fs::read_to_string(dir.join("arenagame.rgl")).expect("read rgl");
        assert!(rgl.contains("victory kill"), "rgl not arena: {}", rgl);
        let readme = std::fs::read_to_string(dir.join("README.md")).expect("read readme");
        assert!(readme.contains("шаблон `arena`"), "readme not arena");
        let lua = std::fs::read_to_string(dir.join("game.lua")).expect("read lua");
        assert!(lua.contains("on_kill"), "lua without waves");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_rejects_bad_names() {
        // Имя проекта не должно ломать файловую систему.
        let err = create("../evil", "some/where").expect_err("плохое имя");
        assert!(err.contains("некорректное имя"), "{}", err);
    }
}