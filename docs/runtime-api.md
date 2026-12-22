# 🧙 Гримуар рантайма — API библиотеки `rl_engine`

> 📜 Страница вики `rl-engine`. Назад на [главную](../README.md) ·
> Соседи: [Кодекс подземелий](rgl-language.md) · [Мастерская интерфейсов](ui-toolkit.md)

Движок можно использовать не только через `rlc`, но и как обычную Rust-библиотеку:
собрать `GameDef` в коде, прогнать партию headless или встроить в своё
приложение. Здесь — публичные типы и функции рантайма.

---

## 📦 Реэкспорты из корня крейта

```rust
use rl_engine::{
    run, run_from_pack, Game, GameDef,       // игровой цикл и описание
    Color, Surface, TileDef,                 // тайлы, цвета, поверхности
    GameMap,                                 // сетка подземелья
    Ai, Entity,                              // сущности и поведение
    Inventory, Item,                         // инвентарь игрока
    EquipSlot, EquipRecipe, Equipment,       // экипировка героя
    DoorDef, KeyDef,                         // запертые двери и ключи
    Input, ScreenBuffer,                     // ввод и буфер экрана
    draw_frame, Align, Dialog, DialogResult, // UI: рамки, диалоги
    FrameStyle, KeyHints, Label, Menu,       // UI: меню, лейблы
    MenuResult, ProgressBar, Rect, Size,     // UI: компоновка
    Theme, Sfx, version,                     // UI: темы, звук, версия
};
```

Модули: `tile`, `map`, `entity`, `fov`, `term`, `ui`, `game`, `sound`,
`script`, `pack`, `inventory`, `equipment`, `doors`, `rlc`, `launcher`.
Устройство слоёв — в [Чердаках башни](architecture.md).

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
| `victory` | `Victory` | условие победы: `CollectAllItems` или `KillAllHostiles` |
| `intro` | `Vec<String>` | стартовые строки журнала |
| `script` | `Option<String>` | исходник Lua-скрипта (директива `script`) |
| `theme` | `ui::Theme` | цветовая тема интерфейса (`Theme` — в [Мастерской](ui-toolkit.md#-цветовые-темы-uitheme)) |
| `equip` | `Vec<EquipRecipe>` | рецепты экипируемых предметов (флаги `equip slot …`) |
| `keys` | `Vec<KeyDef>` | предметы-ключи и их замки (флаг `key <замок>`) |
| `doors` | `Vec<DoorDef>` | запертые двери (директива `door …`) |

---

## 🧱 `TileDef`, `Surface`, `Color`

`TileDef` — тип клетки: `symbol: char`, `color: Color`, `walkable: bool`,
`transparent: bool`, `surface: Surface`, `name: String`. Собирается через
`TileDef::new(symbol, color, name)` и билдеры `.walkable(false)`,
`.transparent(false)`, `.surface(Surface::Soft)`.

| `Surface` | `.rgl`-флаг | Звук шага |
|---|---|---|
| `Stone` (по умолчанию) | `stone` | `Sfx::Step` |
| `Soft` | `soft` | `Sfx::StepSoft` |
| `Wet` | `wet` | `Sfx::StepWet` |

`Color { r, g, b }` — `Color::new(r, g, b)` и `Color::dim(factor)` (затемнение
исследованных клеток). Имена цветов разбирает `tile::color_by_name`
(`black`, `white`, `red`, `green`, `blue`, `yellow`, `cyan`, `magenta`,
`gold`, `orange`, `brown`, `gray`/`grey`, `dark_gray`, `light_gray`).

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
| `walkable(tiles, x, y)` / `transparent(tiles, x, y)` | проходимость и прозрачность |

---

## 👤 `Entity` и `Ai`

| Поле | Тип | Смысл |
|---|---|---|
| `id` | `u32` | уникальный идентификатор |
| `tile` | `u16` | индекс тайла (символ + цвет) |
| `x`, `y` | `i32` | координаты (0-based) |
| `hp`, `max_hp` | `i32` | здоровье и максимум |
| `attack`, `defense` | `i32` | сила атаки и защита |
| `name` | `String` | имя в журнале |
| `is_player`, `is_item` | `bool` | роли сущности |
| `heal` | `i32` | сколько HP лечит предмет при употреблении (0 — не лечебный; флаг `heal N`) |
| `ai` | `Ai` | `Static` (предметы, декор) или `Hostile` (враг) |

Методы: `alive()` — `hp > 0`; `damage_from(attacker_attack)` — урон с учётом
защиты, **минимум 1**. `Ai::Hostile` идёт к игроку по полю расстояний
(в обход стен) и атакует на расстоянии 1.

---

## 🎒 Инвентарь

Рантайм-состояние партии (`src/inventory.rs`): в `.rlpack` не сериализуется,
при новой партии создаётся заново.

```rust
pub const DEFAULT_SLOTS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item { pub name: String, pub tile: u16, pub count: u32 }

#[derive(Clone, Debug)]
pub struct Inventory { /* ... */ }
```

| Метод `Inventory` | Смысл |
|---|---|
| `new(capacity)` | пустой инвентарь на `capacity` слотов |
| `capacity()` / `len()` / `is_empty()` / `is_full()` | размер и заполненность |
| `items() -> &[Item]` | список стеков (имя, тайл, количество) |
| `count_of(name)` / `has(name)` | сколько предметов с таким именем |
| `add(name, tile, count) -> u32` | положить предметы: **0**, если нужен новый слот и инвентарь полон |
| `remove(name, count) -> u32` | забрать предметы; опустевший стек удаляется |

Как это работает в партии:

* подбор (`is_item`) наступанием кладёт предмет в инвентарь; одинаковые
  **имена** складываются в один стек (`Gold` ×2 — один слот);
* при полном инвентаре предмет остаётся на карте, в журнале —
  «Инвентарь полон: «…» не подобрать.», событие `on_pickup` не срабатывает;
* при успехе — «Подобрано: «…» (в инвентаре: N).», звук `Pickup`, `on_pickup`;
* `Game::inventory()` даёт `&Inventory` только для чтения.

---

## 🛡 Экипировка и зелья

Рантайм-состояние партии (`src/equipment.rs`, `src/game/state.rs`): надетые
предметы и выпитые зелья в `.rlpack` не сериализуются.

```rust
pub enum EquipSlot { Weapon, Armor, Trinket }          // три фиксированных слота
pub struct EquipRecipe { pub name: String, pub tile: u16, pub slot: EquipSlot,
                         pub atk_bonus: i32, pub def_bonus: i32, pub hp_bonus: i32 }
pub struct Equipment { /* worn: [Option<EquipRecipe>; 3] */ }
```

Рецепт привязан к **имени** предмета: надеть можно любой предмет с этим
именем из инвентаря. В `.rgl` предмет становится экипируемым флагами
`equip slot <weapon|armor|trinket>`; у него `atk`/`def`/`hp` — это бонусы
рецепта, а не характеристики сущности.

| Метод `Game` | Смысл |
|---|---|
| `game.equipment()` | надетые предметы (`&Equipment`) |
| `game.equip_recipe(name)` | рецепт экипируемого предмета по имени (`Option<&EquipRecipe>`) |
| `game.equip_item(name) -> bool` | надеть предмет из инвентаря; старый из слота возвращается |
| `game.unequip_slot(slot) -> bool` | снять надетое, вернув предмет в инвентарь |
| `game.heal_amount(name) -> i32` | сколько HP лечит предмет (`0` — не лечебный) |
| `game.healable_stacks() -> Vec<(String, i32, u32)>` | лечебные стеки: имя, лечение, количество |
| `game.drink_potion(name) -> bool` | выпить: +HP (не выше максимума), −1 из стека |
| `game.scroll_effect(name) -> Option<ScrollEffect>` | эффект свитка-заклинания по имени предмета |
| `game.scroll_stacks() -> Vec<(String, String, u32)>` | свитковые стеки: имя, описание эффекта, количество |
| `game.use_scroll(name) -> bool` | использовать свиток: −1 из стека, срабатывает эффект (`heal`/`fireball`/`teleport`) |
| `game.drop_item(name, count) -> bool` | выбросить `count` предметов на свободную клетку рядом с героем |

Как это работает в партии:

* надевание/снятие, выброс и экран характеристик **не тратят ход** (клавиши
  `E`, `P`, `D`, `C` обрабатываются экранным слоем); при замене в слоте старый
  предмет возвращается в инвентарь, а его бонусы снимаются;
* выброшенный предмет снова лежит на карте сущностью-предметом (лечебный
  сохраняет `heal`) и подбирается при входе на клетку; если все соседние
  клетки заняты или непроходимы — выброс отклоняется;
* экран характеристик (`C`) показывает итоговые HP/атаку/защиту, разбивку
  «база + экипировка» и содержимое слотов;
* `heal N` имеет смысл только у предметов (`item`): зелье лечит, но при
  полном здоровье не тратится; звук глотка — `Spell`;
* бонусы `hp_bonus` при надевании сразу добавляются к текущему HP, при
  снятии HP не превышает уменьшившийся максимум;
* свитки (`scroll <эффект>` у `item`) — одноразовые предметы: `use_scroll`
  тратит одну штуку из стека и применяет эффект. `heal N` лечит (на полном
  здоровье не тратится), `fireball N` бьёт по всем врагам в радиусе `N`
  клеток от героя (урон `N + 1`, игнорирует защиту), `teleport` переносит
  героя в случайную свободную клетку; звук — `Spell`; после срабатывания
  проверяется конец игры (огненный шар может добить последнего врага).

> 💡 Экран инвентаря (`I`) показывает все стеки с описаниями по типу:
> лечебное, свиток, ключ, экипировка, прочее. `Enter` использует предмет
> (выпить / надеть / сработать свитком), `X` выбрасывает стек. Быстрые слоты
> `1..9` используют предмет из рюкзака без открытия экрана.

---

## 🔑 Ключи и двери

Статические описания (`src/doors.rs`) и рантайм-логика открытия
(`src/game/state.rs`). Состояние открытых дверей живёт в карте партии:
клетка превращается в тайл открытой двери, поэтому отдельно сериализовать
нечего.

```rust
pub struct DoorDef { pub lock: String, pub tile: u16, pub open_tile: u16 }
pub struct KeyDef  { pub name: String, pub lock: String }
```

| Метод `Game` | Смысл |
|---|---|
| `game.door_at(x, y) -> Option<&DoorDef>` | запертая дверь в клетке (`None` — не дверь или уже открыта) |
| `game.key_lock(name) -> Option<&str>` | замок, который открывает предмет с именем `name` |
| `game.has_key_for(lock) -> bool` | есть ли в инвентаре ключ от замка |
| `game.open_door(x, y) -> bool` | открыть дверь ключом: −1 ключ, клетка → `open_tile` |

Как это работает в партии:

* упор в запертую дверь **тратит ход**, герой остаётся на месте;
* ключ ищется по **имени предмета** в инвентаре и расходуется (одна штука
  из стека); при открытии звучит `Sfx::Door`;
* без ключа в журнал пишется «Дверь заперта. Нужен ключ «…».»;
* закрытый тайл двери должен быть `solid`, открытый — `walkable`; иначе
  ошибка компиляции `.rgl`;
* монстры двери не открывают: для них она остаётся стеной;
* из Lua дверь открывается командой `world.open_door(x, y)` и читается
  через `world.walkable(x, y)`.

---

## 🎮 `Game` — состояние и цикл партии

| Поле / метод | Смысл |
|---|---|
| `Game::new(def)` | создать состояние из описания |
| `game.def` | статическое описание (мутируется во время игры) |
| `game.visible` / `game.explored` | видимые и исследованные клетки |
| `game.log` | журнал событий (`Vec<String>`) |
| `game.turn` | номер текущего хода |
| `game.over` / `game.won` | игра завершена / победой |
| `game.player()` | ссылка на сущность игрока |
| `game.inventory()` | инвентарь игрока (`&Inventory`) |
| `game.equipment()` | экипировка игрока (`&Equipment`) |
| `game.step(input)` | один полный ход (игрок → монстры → обзор → итог) |
| `game.on_key(input)` | хук ввода: породить событие скрипта `on_key` |
| `game.drain_sfx()` | забрать и очистить очередь звуков шага |
| `game.say(msg)` | добавить сообщение в журнал |
| `game.build_screen()` | `ScreenBuffer` запасного размера (headless) |
| `game.build_screen_with(w, h)` | `ScreenBuffer` ровно `w×h` под окно терминала |
| `game.fallback_screen_size()` | запасной размер: `max(64, ширина карты) × (высота карты + 7)` |
| `game.render(term)` | нарисовать кадр в `Terminal` (берёт его размер) |

### Порядок `step`

1. Действие игрока (движение / bump-to-attack / подбор / пропуск) —
   события `on_move`, `on_enter_tile`, `on_pickup`, `on_attack`, `on_kill`,
   `on_hurt`, `on_wait`, `on_open_door`. Действия без хода (надеть, выпить,
   выбросить, использовать свиток) порождают `on_equip`, `on_drink`,
   `on_drop`, `on_use_scroll`.
2. Если игра не закончилась — ход всех `Hostile`-сущностей.
3. Пересчёт обзора от новой позиции игрока.
4. Проверка победы/поражения — событие `on_end`.
5. `turn += 1`, затем событие `on_turn` (если игра продолжается).

`Confirm`, `Back`, `Char(_)` и `Resize` ход **не тратят**: `step` их
игнорирует, а `on_key` дёргается отдельно через `Game::on_key`.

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
| `Resize` | терминал изменил размер (`crossterm::Event::Resize`) |

---

## 🖥 `term` — рендер, ввод и размер окна

| Тип / функция | Назначение |
|---|---|
| `Cell` | клетка: `ch`, `fg`, `bg`, `bold` |
| `ScreenBuffer` | двойной буфер: `new`, `clear`, `set`, `set_styled`, `print`, `print_styled`, `fill`, `blit`, `cell` |
| `buffer_to_ansi(buf)` | сериализация буфера в ANSI truecolor-строку |
| `Terminal` | raw-режим и альтернативный экран: `enter`, `draw`, `leave`, `size()` |
| `terminal_size()` | текущий размер терминала `Option<(cols, rows)>` |
| `read_key()` | блокирующее чтение: клавиша → `Input`, изменение размера → `Input::Resize` |

`Terminal::draw` при смене размера окна очищает экран (`ESC[2J`), а
экранное приложение пересобирает кадр под новый размер: HUD остаётся внизу,
полосы тянутся за шириной, камера следует за героем, меню и справка
занимают доступную область. `Game::build_screen()` и `buffer_to_ansi` работают
**без терминала** — это основа headless-тестов рендера; для проверки
адаптивности используйте `Game::build_screen_with(w, h)`.

---

## 🔊 `sound` — процедурные 8-битные звуки

Без внешних зависимостей: меандр синтезируется в WAV прямо в коде,
проигрывает системный плеер (`afplay` / `paplay` / `aplay`).

| Тип / функция | Назначение |
|---|---|
| `Sfx` | `Step`, `StepSoft`, `StepWet`, `Pickup`, `Attack`, `Hurt`, `Kill`, `Victory`, `Defeat`, `Wait`, `Spell`, `MenuMove`, `MenuSelect` |
| `Channel` / `sound::channel(sfx)` | канал звука: `Sfx` (эффекты), `Ui` (меню и диалоги), `Music` (зарезервирован) |
| `sound::play(sfx)` | неблокирующе поставить звук в очередь (в тестах — no-op); громкость берётся из канала эффекта |
| `sound::enabled()` / `set_enabled(on)` / `toggle()` | глобальный выключатель звука |
| `sound::volume()` / `set_volume(v)` | громкость игровых эффектов (0.0–1.0) |
| `sound::ui_volume()` / `set_ui_volume(v)` | громкость звуков интерфейса (0.0–1.0) |
| `sound::music_volume()` / `set_music_volume(v)` | громкость музыкального слоя |
| `sound::render_wav(notes, volume)` / `preset(sfx)` | синтез WAV и ноты пресета |

Звук отключается `RL_SFX=off` (или `0`, `false`, `mute`, `no`). В партии `M`
переключает звук, `-`/`+` — громкость эффектов. В меню паузы `←`/`→` на
пунктах «Громкость интерфейса» и «Громкость музыки» меняют её шагом 5%.

---

## 🔮 `script` — Lua-скрипты игровой логики

```rust
script::Script::new(source, map, tiles) -> Result<Script, String>
script.fire(event, snap, args)          // вызвать обработчик события
script.take_commands() -> Vec<Command>  // забрать очередь команд
```

Типы `Command`, `EventArgs`, `WorldSnapshot`, функция `sfx_from_name` —
в модуле `script`. Список событий (16), таблица `world`, API действий и
песочница описаны в [🔮 Книге заклинаний](scripting.md); `Game` сам вызывает
`fire_script` в нужный момент партии.

---

## 📦 `pack` — бинарный контейнер `.rlpack`

| Функция | Назначение |
|---|---|
| `pack::pack(&def) -> Vec<u8>` | сериализовать `GameDef` в байты |
| `pack::unpack(&bytes) -> Result<GameDef, String>` | десериализовать обратно |

Текущий формат — версия 6 (скрипт, тема, поверхности тайлов, экипировка,
лечение предметов, ключи и двери). Подробная
раскладка полей и правила совместимости версий — в
[Чердаках башни](architecture.md#-формат-rlpack).

---

## 👁 `fov` — обзор

```rust
let visible = rl_engine::fov::compute_visible(&map, &tiles, cx, cy, radius);
```

Клетка видна, если лежит в круге радиуса и прямая от наблюдателя к ней
не перекрыта непрозрачными тайлами (алгоритм Брезенхэма).

---

## 🚪 Запуск игры

```rust
rl_engine::run(def: GameDef) -> std::io::Result<()>;
rl_engine::run_from_pack(bytes: &[u8]) -> Result<(), String>;
```

`run` поднимает экранное приложение: главное меню → партия → пауза (`Esc`)
→ справка → диалог победы/поражения. `run_from_pack` — то, что вызывает
скомпилированная `rlc build` игра.

---

## 🧪 Headless-симуляция

`Game` не зависит от терминала — партию можно прогнать в тестах:

```rust
use rl_engine::{game, Game, GameDef};
use rl_engine::term::Input;

let def: GameDef = /* ... */;
let mut game = Game::new(def);
while !game.over {
    game.step(Input::Right);
}
let buf = game.build_screen_with(80, 24); // кадр под любой размер окна
let ansi = rl_engine::term::buffer_to_ansi(&buf);
assert_eq!((buf.width, buf.height), (80, 24));
```

Готовая песочница — `game::simulate(&def, bot, max_turns)`:

```rust
let report = game::simulate(&def, |_g| Input::Right, 200);
// report.turns — сыграно ходов, report.over / report.won — исход,
// report.log — последние записи журнала
```

---

## ➡️ Куда дальше

* [🔮 Книга заклинаний](scripting.md) — Lua-скрипты: события и API мира.
* [🛠 Мастерская интерфейсов](ui-toolkit.md) — UI-виджеты с примерами.
* [🏰 Чердаки башни](architecture.md) — как всё устроено внутри.
