# 🧙 Гримуар рантайма — API библиотеки `rl_engine`

> 📜 Страница вики `rl-engine`. Назад на [главную](../README.md) ·
> Соседи: [Кодекс подземелий](rgl-language.md) · [Мастерская интерфейсов](ui-toolkit.md)

Движок можно использовать не только через `rlc`, но и как обычную Rust-библиотеку:
собрать `GameDef` в коде, прогнать партию headless или встроить в своё
приложение. Эта страница описывает все публичные типы и функции.

---

## 📦 Реэкспорты из корня крейта

```rust
use rl_engine::{
    run, run_from_pack, Game, GameDef,      // игровой цикл и описание
    Color, TileDef,                          // тайлы и цвета
    GameMap,                                 // сетка подземелья
    Ai, Entity,                              // сущности и поведение
    Input, ScreenBuffer,                     // ввод и буфер экрана
    draw_frame, Align, Dialog, DialogResult, // UI: рамки, диалоги
    FrameStyle, KeyHints, Label, Menu,       // UI: меню, лейблы
    MenuResult, ProgressBar, Rect, Size,     // UI: компоновка
};
```

Модули: `tile`, `map`, `entity`, `fov`, `term`, `ui`, `game`, `sound`,
`script`, `pack`, `rlc`.

---

## 🗺 `GameDef` — статическое описание игры

Результат разбора `.rgl` (или ручная сборка в коде). Полностью описывает
мир до начала партии.

| Поле | Тип | Смысл |
|---|---|---|
| `name` | `String` | название игры |
| `width`, `height` | `usize` | размер карты в клетках |
| `vision_radius` | `i32` | радиус обзора игрока |
| `tiles` | `Vec<TileDef>` | все типы клеток (индексируются по id) |
| `map` | `GameMap` | сетка подземелья |
| `entities` | `Vec<Entity>` | игрок, монстры, предметы |
| `player_id` | `u32` | id сущности-игрока |
| `victory` | `Victory` | условие победы |
| `intro` | `Vec<String>` | стартовые строки журнала |
| `script` | `Option<String>` | исходник Lua-скрипта игровой логики (директива `script`) |

### `Victory`

| Вариант | Победа когда |
|---|---|
| `CollectAllItems` | все `item` подобраны |
| `KillAllHostiles` | все `hostile` мертвы |

---

## 🧱 `TileDef` — тип клетки

| Поле | Тип | Смысл |
|---|---|---|
| `symbol` | `char` | рисуемый символ |
| `color` | `Color` | цвет символа |
| `walkable` | `bool` | можно ли ходить (`false` — стена) |
| `transparent` | `bool` | проходит ли обзор (`false` — непрозрачно) |
| `name` | `String` | имя тайла |

```rust
use rl_engine::{Color, TileDef};

let floor = TileDef::new('.', Color::new(150, 150, 150), "floor");
let wall = TileDef::new('#', Color::new(105, 105, 105), "wall")
    .walkable(false)
    .transparent(false);
```

### `Color`

`Color { r: u8, g: u8, b: u8 }`, методы `new(r, g, b)` и `dim(factor)`
(затемнение — используется для исследованных, но не видимых клеток).

Именованные цвета из `.rgl` разбираются функцией `tile::color_by_name`:
`black`, `white`, `red`, `green`, `blue`, `yellow`, `cyan`, `magenta`,
`gold`, `orange`, `brown`, `gray`/`grey`, `dark_gray`/`darkgrey`,
`light_gray`/`lightgrey`.

---

## 🗺 `GameMap` — сетка подземелья

Плоский `Vec<u16>` (row-major), где каждая ячейка — индекс тайла.

| Метод | Назначение |
|---|---|
| `new(width, height, fill)` | карта заданного размера, все клетки = `fill` |
| `from_rows(rows, tiles)` | карта из ASCII-строк (символ ищется по тайлам) |
| `in_bounds(x, y)` | внутри ли клетка границ |
| `tile_at(x, y)` | id тайла в клетке (вне границ — 0) |
| `set(x, y, id)` | поставить тайл |
| `walkable(tiles, x, y)` | проходима ли клетка |
| `transparent(tiles, x, y)` | прозрачна ли клетка для обзора |

---

## 👤 `Entity` — сущность на карте

| Поле | Тип | Смысл |
|---|---|---|
| `id` | `u32` | уникальный идентификатор |
| `tile` | `u16` | индекс тайла (символ + цвет) |
| `x`, `y` | `i32` | координаты (0-based) |
| `hp`, `max_hp` | `i32` | здоровье и максимум |
| `attack`, `defense` | `i32` | сила атаки и защита |
| `name` | `String` | имя в журнале |
| `is_player` | `bool` | игровой персонаж |
| `is_item` | `bool` | подбираемый предмет |
| `ai` | `Ai` | поведение: `Static` или `Hostile` |

Методы:

* `alive()` — `hp > 0`;
* `damage_from(attacker_attack)` — урон с учётом защиты, **минимум 1**.

### `Ai`

| Вариант | Поведение |
|---|---|
| `Static` | никогда не действует сам (предметы, декорации) |
| `Hostile` | жадный шаг к игроку; вблизи (расстояние 1) атакует |

---

## 🎮 `Game` — состояние и цикл партии

| Поле / метод | Смысл |
|---|---|
| `Game::new(def)` | создать состояние из описания |
| `game.def` | статическое описание (мутируется во время игры) |
| `game.visible` | `HashSet<(i32, i32)>` — клетки, видимые сейчас |
| `game.explored` | уже исследованные клетки (помнятся приглушёнными) |
| `game.log` | журнал событий (`Vec<String>`) |
| `game.turn` | номер текущего хода |
| `game.over` / `game.won` | игра завершена / победой |
| `game.player()` | ссылка на сущность игрока |
| `game.step(input)` | один полный ход (игрок → монстры → обзор → итог) |
| `game.drain_sfx()` | забрать и очистить очередь звуковых событий шага |
| `game.say(msg)` | добавить сообщение в журнал (для экранного слоя) |
| `game.build_screen()` | собрать `ScreenBuffer` без ввода-вывода |
| `game.render(term)` | нарисовать кадр в `Terminal` |

### Порядок `step`

1. Действие игрока (движение / bump-to-attack / подбор / пропуск).
2. Если игра не закончилась — ход всех `Hostile`-сущностей.
3. Пересчёт обзора от новой позиции игрока.
4. Проверка победы/поражения.
5. `turn += 1`.

---

## ⌨️ `Input` — действие из клавиши

| Вариант | Откуда |
|---|---|
| `Up` / `Down` / `Left` / `Right` | стрелки или `hjkl` |
| `Wait` | `.` или `5` |
| `Quit` | `q` или `Ctrl-C` |
| `Confirm` | `Enter` или пробел |
| `Back` | `Esc` или `Backspace` |
| `Char(c)` | любой другой печатный символ |

---

## 🖥 `term` — рендер и ввод

| Тип / функция | Назначение |
|---|---|
| `Cell` | клетка: `ch`, `fg`, `bg`, `bold` |
| `ScreenBuffer` | двойной буфер: `new`, `clear`, `set`, `set_styled`, `print`, `print_styled`, `fill`, `blit`, `cell` |
| `buffer_to_ansi(buf)` | сериализация буфера в ANSI truecolor-строку |
| `Terminal` | raw-режим и альтернативный экран: `enter`, `draw`, `leave` |
| `read_key()` | блокирующее чтение клавиши → `Input` |

---

## 🔊 `sound` — процедурные 8-битные звуки

Без внешних зависимостей: меандр синтезируется в WAV прямо в коде,
проигрывает системный плеер (`afplay` / `paplay` / `aplay`).

| Тип / функция | Назначение |
|---|---|
| `Sfx` | пресеты: `Step`, `Pickup`, `Attack`, `Hurt`, `Kill`, `Victory`, `Defeat`, `MenuMove`, `MenuSelect` |
| `sound::play(sfx)` | неблокирующе поставить звук в очередь (в тестах — no-op) |
| `sound::enabled()` / `set_enabled(on)` / `toggle()` | глобальный выключатель звука |
| `sound::render_wav(notes, volume)` | синтез WAV из нот `[(частота_Гц, длительность_мс)]` |
| `sound::preset(sfx)` | ноты пресета |

Звук отключается переменной окружения `RL_SFX=off` (или `0`, `false`,
`mute`, `no`) — читается один раз при первом вызове. В игре клавиша `M`
переключает звук на лету.

```rust
use rl_engine::sound;

sound::set_enabled(true);
sound::play(sound::Sfx::Victory); // не блокирует игровой цикл
```

`Game::build_screen()` + `buffer_to_ansi` работают **без терминала** —
это основа headless-тестов рендера.

---

## 🔮 `script` — Lua-скрипты игровой логики

Игровая логика может жить в отдельном Lua-файле, подключённом к `.rgl`
директивой `script "file.lua"`. Скрипт исполняется во встроенной VM Lua 5.4
(крейт `mlua`); полный гид по событиям и API — в
[🔮 Книге заклинаний](scripting.md).

| Тип / функция | Назначение |
|---|---|
| `script::Script::new(source, map, tiles)` | скомпилировать и выполнить скрипт |
| `script::Script::fire(event, snap, args)` | породить событие (вызвать обработчик) |
| `script::Script::take_commands()` | забрать очередь команд от скрипта |
| `script::Command` | команда: `Say`, `Sfx`, `Spawn`, `Despawn`, `SetHp`, `SetAttack`, `SetDefense` |
| `script::EventArgs` | аргументы события: `None`, `Move`, `Pickup`, `Attack`, `Kill`, `Hurt`, `End` |
| `script::WorldSnapshot` | снимок состояния для сборки таблицы `world` |

`Game` сам дёргает `fire_script` в нужный момент партии; вручную это нужно
только при собственной интеграции.

---

## 📦 `pack` — бинарный контейнер `.rlpack`

| Функция | Назначение |
|---|---|
| `pack::pack(&def) -> Vec<u8>` | сериализовать `GameDef` в байты |
| `pack::unpack(&bytes) -> Result<GameDef, String>` | десериализовать обратно |

Формат (все целые — little-endian):

```text
magic   "RLPK"            4 байта
version u16               версия формата (сейчас 2)
name    u16 длина + utf8  название игры
width   u16, height u16   размер карты
vision  i16               радиус обзора
victory u8                0 = collect, 1 = kill
tiles   u16 количество, затем по каждому:
           symbol u32, r u8, g u8, b u8, flags u8, name u16+utf8
map     height*width значений u16 (id тайлов, row-major)
entities u16 количество, затем по каждой:
           tile u16, x i16, y i16, hp i32, max_hp i32,
           attack i16, defense i16, flags u8, name u16+utf8
player  u16               id сущности-игрока
intro   u16 количество, затем строки u16+utf8
script  u8 присутствие (0/1); при 1: u32 длина + utf8 исходника Lua (v2)
```

Читатель принимает версии 1 и 2: старые пакеты (без скрипта) открываются
как раньше, у них `GameDef.script = None`.

---

## 👁 `fov` — обзор

```rust
use rl_engine::fov;

let visible = fov::compute_visible(&map, &tiles, cx, cy, radius);
```

Клетка видна, если лежит в круге радиуса и прямая от наблюдателя к ней
не перекрыта непрозрачными тайлами (алгоритм Брезенхэма).

---

## 🚪 Запуск игры

```rust
// Из готового описания (полный экран: меню → партия → пауза → финал)
rl_engine::run(def: GameDef) -> std::io::Result<()>;

// Из байтов .rlpack (именно это вызывает скомпилированная игра)
rl_engine::run_from_pack(bytes: &[u8]) -> Result<(), String>;
```

`run` поднимает **экранное приложение**: главное меню → партия → пауза
(`Esc`) → справка → диалог победы/поражения. Все экраны рисуются виджетами
модуля [`ui`](ui-toolkit.md).

---

## 🧪 Headless-симуляция

`Game` не зависит от терминала — партию можно прогнать в тестах:

```rust
use rl_engine::{Game, GameDef};
use rl_engine::term::Input;

let def: GameDef = /* ... */;
let mut game = Game::new(def);

while !game.over {
    let input = Input::Right; // например, решение ИИ или из теста
    game.step(input);         // ход игрока + монстры + обзор + итог
    // game.log — журнал, game.turn — номер хода, game.won — победа
}

// Рендер тоже можно проверить без терминала:
let buf = game.build_screen();
let ansi = rl_engine::term::buffer_to_ansi(&buf);
assert!(ansi.contains("\x1b[38;2;"));
```

---

## ➡️ Куда дальше

* [🔮 Книга заклинаний](scripting.md) — Lua-скрипты: события и API мира.
* [🛠 Мастерская интерфейсов](ui-toolkit.md) — все UI-виджеты с примерами.
* [🏰 Чердаки башни](architecture.md) — как это всё устроено внутри.