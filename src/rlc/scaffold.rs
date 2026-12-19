//! Каркас нового проекта: `rlc new <имя>` раскладывает скелет рогалика.
//!
//! Создаются три файла в новой папке:
//!
//!   * `<имя>.rgl` — минимальное, но рабочее описание игры (тайлы, карта,
//!     сущности, условие победы, подключение скрипта);
//!   * `game.lua` — Lua-скрипт с примерами обработчиков событий;
//!   * `README.md` — короткая инструкция: как запустить и что менять.
//!
//! Папка должна быть свободна (или отсутствовать): `rlc new` не затирает
//! существующие файлы — это защита от случайной потери работы.

use std::path::Path;

/// Создаёт проект `<имя>` в папке `dir` (относительно текущего каталога).
///
/// Возвращает `Ok(())` и печатает подсказку по запуску; `Err` — если папка
/// уже существует или файл не удаётся записать.
pub fn create(name: &str, dir: &str) -> Result<(), String> {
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
    let rgl = scaffold_rgl(name);
    let lua = scaffold_lua();
    let readme = scaffold_readme(name);

    write(root.join(format!("{}.rgl", name)), &rgl)?;
    write(root.join("game.lua"), &lua)?;
    write(root.join("README.md"), &readme)?;

    // Самопроверка: каркас обязан разбираться парсером (иначе шаблон сломан).
    let src = std::fs::read_to_string(root.join(format!("{}.rgl", name)))
        .map_err(|e| format!("cannot read back rgl: {}", e))?;
    crate::rlc::parser::parse_with_base(&src, Some(root))?;

    println!("created project '{}' in {}/", name, dir);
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

/// Шаблон `.rgl`: комната с героем, золотом и гоблином.
fn scaffold_rgl(name: &str) -> String {
    // Строки карты собираются отдельно: в raw-строке последовательность
    // `"#` обрубила бы литерал, поэтому кавычки навешиваются в коде.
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
    let map_block = rows
        .iter()
        .map(|r| format!("\"{}\"", r))
        .collect::<Vec<_>>()
        .join("\n");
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
{map_block}
}}

entity hero   Hero   3  2  hp 12 atk 3 def 1 player
entity gold   Gold  12  4  item
entity gold   Gold  20  6  item
entity goblin Goblin 15 5  hp 5 atk 2 def 0 hostile

script "game.lua"
"#,
        name = name,
        map_block = map_block
    )
}

/// Шаблон `game.lua`: обработчики событий с комментариями-подсказками.
fn scaffold_lua() -> String {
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

/// Шаблон `README.md`: как запустить проект и куда расти дальше.
fn scaffold_readme(name: &str) -> String {
    format!(
        r#"# {name}

Рогалик на движке rl-engine.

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

* больше комнат и ловушек — правь блок `map` в `.rgl`;
* новое поведение — обработчики событий в `game.lua`;
* звуки — `world.sfx("attack")` и др. (список: docs/scripting.md).
"#,
        name = name
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_parses_as_valid_game() {
        // Каркас должен быть валидным .rgl. Директиву `script` убираем:
        // в тесте нет базового каталога с game.lua (внутри `create` проверка
        // идёт с базой — там скрипт читается).
        let rgl = scaffold_rgl("testgame");
        let without_script: String = rgl
            .lines()
            .filter(|l| !l.starts_with("script "))
            .collect::<Vec<_>>()
            .join("\n");
        let def =
            crate::rlc::parser::parse_with_base(&without_script, None).expect("каркас должен разбираться");
        assert_eq!(def.name, "testgame");
        // Карта каркаса — ровно 24x9, герой и сущности на месте.
        assert_eq!(def.width, 24);
        assert_eq!(def.height, 9);
        assert_eq!(def.entities.len(), 4);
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
    fn create_rejects_bad_names() {
        // Имя проекта не должно ломать файловую систему.
        let err = create("../evil", "some/where").expect_err("плохое имя");
        assert!(err.contains("некорректное имя"), "{}", err);
    }
}