//! Lua-скрипты игровой логики.
//!
//! Игра может содержать Lua-скрипт (директива `script "game.lua"` в `.rgl`).
//! Скрипт вшивается в игру и исполняется во встроенной VM Lua 5.4 (крейт
//! `mlua`), поэтому скомпилированная игра не требует установленного Lua.
//!
//! # Как это работает
//!
//! Движок во время партии порождает **события**, а скрипт может определить
//! функции-обработчики с такими именами (аргумент `world` — см. ниже):
//!
//! | Событие | Обработчик | Аргументы |
//! |---|---|---|
//! | начало игры | `on_start` | `world` |
//! | конец полного хода | `on_turn` | `world` |
//! | игрок сдвинулся | `on_move` | `world, x, y` |
//! | подобран предмет | `on_pickup` | `world, имя_предмета, x, y` |
//! | атака | `on_attack` | `world, атакующий, цель, урон` |
//! | сущность погибла | `on_kill` | `world, имя_жертвы, x, y` |
//! | игрок получил урон | `on_hurt` | `world, урон, атакующий` |
//! | игра закончилась | `on_end` | `world, won` |
//!
//! Первый аргумент каждого обработчика — таблица `world`: снимок состояния
//! игры и API для действий над миром (см. раздел «Таблица world»).
//!
//! # Безопасность
//!
//! * каждый обработчик вызывается как `pcall`: ошибка скрипта не роняет игру
//!   — она попадает в игровой журнал, и партия продолжается;
//! * хук по инструкциям VM прерывает бесконечные циклы: если обработчик
//!   выполняет слишком много инструкций, он завершается с ошибкой;
//! * у состояния Lua выставлен лимит памяти.
//!
//! # Таблица `world`
//!
//! Поля: `turn` (номер хода), `width`/`height` (размер карты),
//! `player` (таблица игрока), `entities` (список живых сущностей),
//! `items_left` / `hostiles_left` (сколько осталось собрать/убить).
//!
//! Таблица сущности: `id`, `name`, `tile` (имя тайла), `x`, `y`, `hp`,
//! `max_hp`, `attack`, `defense`, `alive`, `is_player`, `is_item`, `hostile`.
//!
//! Функции:
//! * `world.tile(x, y)` — имя тайла в клетке (nil — вне карты);
//! * `world.walkable(x, y)` — проходима ли клетка;
//! * `world.say(msg)` — сообщение в игровой журнал;
//! * `world.sfx(name)` — звук: `step`, `pickup`, `attack`, `hurt`, `kill`,
//!   `victory`, `defeat`, `menu_move`, `menu_select`;
//! * `world.spawn(spec)` — создать сущность; `spec` — таблица с полями
//!   `tile` (имя тайла), `x`, `y` и необязательными `name`, `hp`, `max_hp`,
//!   `attack`, `defense`, `hostile`, `item`;
//! * `world.despawn(id)` — убрать сущность по id;
//! * `world.set_hp(id, hp)`, `world.set_attack(id, v)`,
//!   `world.set_defense(id, v)` — изменить характеристики сущности.
//!
//! Команды (`say`, `spawn`, `set_hp`, ...) не выполняются мгновенно: они
//! накапливаются в очереди и применяются движком после возврата обработчика.
//! Так состояние игры остаётся согласованным даже при ошибках скрипта.

use crate::entity::{Ai, Entity};
use crate::map::GameMap;
use crate::sound::Sfx;
use crate::tile::TileDef;
use mlua::debug::HookTriggers;
use mlua::{Function, Lua, Table, VmState};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Как часто (в инструкциях VM) срабатывает хук безопасности.
const HOOK_INTERVAL: u32 = 50_000;
/// Максимум срабатываний хука на один обработчик
/// (200 × 50 000 = 10 млн инструкций — защита от бесконечных циклов).
const MAX_HOOK_CALLS: u64 = 200;
/// Лимит памяти состояния Lua (16 МиБ).
const MEMORY_LIMIT: usize = 16 * 1024 * 1024;

/// Команда от скрипта к движку.
///
/// Скрипт не мутирует состояние игры напрямую: он складывает команды в
/// очередь, а [`Game`](crate::game::Game) применяет их после возврата
/// обработчика события.
#[derive(Clone, Debug)]
pub enum Command {
    /// Сообщение в игровой журнал.
    Say(String),
    /// Проиграть звуковой эффект.
    Sfx(Sfx),
    /// Создать новую сущность.
    Spawn(SpawnSpec),
    /// Убрать сущность (помечает её мёртвой; id остаётся стабильным).
    Despawn(u32),
    /// Изменить здоровье сущности (не больше `max_hp`).
    SetHp { id: u32, hp: i32 },
    /// Изменить силу атаки сущности (не меньше 0).
    SetAttack { id: u32, v: i32 },
    /// Изменить защиту сущности (не меньше 0).
    SetDefense { id: u32, v: i32 },
}

/// Параметры создания сущности из скрипта (результат `world.spawn`).
#[derive(Clone, Debug)]
pub struct SpawnSpec {
    /// Имя тайла сущности (должен быть объявлен в `.rgl`).
    pub tile: String,
    /// Координата X.
    pub x: i32,
    /// Координата Y.
    pub y: i32,
    /// Отображаемое имя (по умолчанию — имя тайла).
    pub name: String,
    /// Стартовое здоровье (не меньше 1).
    pub hp: i32,
    /// Максимальное здоровье (по умолчанию — `hp`).
    pub max_hp: i32,
    /// Сила атаки.
    pub attack: i32,
    /// Защита.
    pub defense: i32,
    /// Враждебна ли сущность (ходит к игроку и бьёт).
    pub hostile: bool,
    /// Предмет ли это (подбирается при входе игрока).
    pub item: bool,
}

/// Аргументы события (передаются обработчику после таблицы `world`).
#[derive(Clone, Debug)]
pub enum EventArgs {
    /// Событие без дополнительных аргументов (`on_start`, `on_turn`).
    None,
    /// Игрок сдвинулся в `(x, y)`.
    Move { x: i32, y: i32 },
    /// Подобран предмет `item` в клетке `(x, y)`.
    Pickup { item: String, x: i32, y: i32 },
    /// `attacker` ударил `target` на `damage`.
    Attack { attacker: String, target: String, damage: i32 },
    /// Сущность `victim` погибла в клетке `(x, y)`.
    Kill { victim: String, x: i32, y: i32 },
    /// Игрок получил `damage` от `attacker`.
    Hurt { damage: i32, attacker: String },
    /// Игра закончилась (`won` — победа ли это).
    End { won: bool },
}

/// Снимок состояния мира для передачи в скрипт.
///
/// Строится движком перед каждым событием; скрипт видит только живые сущности.
pub struct WorldSnapshot<'a> {
    /// Номер текущего хода.
    pub turn: u32,
    /// Ширина карты.
    pub width: usize,
    /// Высота карты.
    pub height: usize,
    /// Игрок.
    pub player: &'a Entity,
    /// Все сущности (фильтр по «живым» делает [`Script`]).
    pub entities: &'a [Entity],
    /// Сколько предметов ещё не подобрано.
    pub items_left: usize,
    /// Сколько враждебных сущностей живо.
    pub hostiles_left: usize,
}

/// Загруженная Lua-скриптовая логика игры.
pub struct Script {
    /// Встроенная VM Lua 5.4.
    lua: Lua,
    /// Очередь команд от скрипта (общая с Lua-функциями API).
    commands: Rc<RefCell<Vec<Command>>>,
    /// Счётчик срабатываний хука безопасности (сбрасывается на событие).
    hook_counter: Rc<Cell<u64>>,
    /// Имена тайлов (для `world.tile` и таблиц сущностей).
    tile_names: Rc<Vec<String>>,
    // Статические функции API — дешёвые ссылки, раскладываются в `world`
    // при каждом событии. Карту и флаги проходимости они держат через свои
    // `Rc`-клоны, поэтому отдельные поля не нужны.
    f_tile: Function,
    f_walkable: Function,
    f_say: Function,
    f_sfx: Function,
    f_spawn: Function,
    f_despawn: Function,
    f_set_hp: Function,
    f_set_attack: Function,
    f_set_defense: Function,
}

// Ручной `Debug`: внутренняя VM Lua не реализует `Debug`, а для отладки
// достаточно факта наличия скрипта.
impl std::fmt::Debug for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Script").finish_non_exhaustive()
    }
}

impl Script {
    /// Компилирует и выполняет исходник скрипта, регистрируя API.
    ///
    /// Ошибки компиляции и выполнения верхнего уровня возвращаются строкой —
    /// вызывающий код (движок) может показать их в журнале и продолжить без
    /// скрипта.
    pub fn new(source: &str, map: &GameMap, tiles: &[TileDef]) -> Result<Script, String> {
        let lua = Lua::new();
        // Лимит памяти: скрипт не должен съедать всю память процесса.
        let _ = lua.set_memory_limit(MEMORY_LIMIT);

        let commands = Rc::new(RefCell::new(Vec::new()));
        let hook_counter = Rc::new(Cell::new(0u64));
        let tile_names: Rc<Vec<String>> =
            Rc::new(tiles.iter().map(|t| t.name.clone()).collect());
        let walkable: Rc<Vec<bool>> = Rc::new(tiles.iter().map(|t| t.walkable).collect());
        let map_rc = Rc::new(map.clone());

        // --- world.tile(x, y): имя тайла в клетке ---
        let f_tile = {
            let m = Rc::clone(&map_rc);
            let names = Rc::clone(&tile_names);
            lua.create_function(move |_lua, (x, y): (i32, i32)| {
                if x < 0 || y < 0 || x as usize >= m.width || y as usize >= m.height {
                    return Ok(None::<String>);
                }
                let tid = m.tile_at(x, y) as usize;
                Ok(names.get(tid).cloned())
            })
            .map_err(|e| format!("регистрация world.tile: {}", e))?
        };

        // --- world.walkable(x, y): проходима ли клетка ---
        let f_walkable = {
            let m = Rc::clone(&map_rc);
            let walk = Rc::clone(&walkable);
            lua.create_function(move |_lua, (x, y): (i32, i32)| {
                if x < 0 || y < 0 || x as usize >= m.width || y as usize >= m.height {
                    return Ok(false);
                }
                let tid = m.tile_at(x, y) as usize;
                Ok(walk.get(tid).copied().unwrap_or(false))
            })
            .map_err(|e| format!("регистрация world.walkable: {}", e))?
        };

        // --- world.say(msg): сообщение в журнал ---
        let f_say = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, msg: String| {
                c.borrow_mut().push(Command::Say(msg));
                Ok(())
            })
            .map_err(|e| format!("регистрация world.say: {}", e))?
        };

        // --- world.sfx(name): звуковой эффект ---
        let f_sfx = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, name: String| {
                match sfx_from_name(&name) {
                    Some(sfx) => {
                        c.borrow_mut().push(Command::Sfx(sfx));
                        Ok(())
                    }
                    None => Err(mlua::Error::runtime(format!(
                        "неизвестный звук '{}'",
                        name
                    ))),
                }
            })
            .map_err(|e| format!("регистрация world.sfx: {}", e))?
        };

        // --- world.spawn(spec): создать сущность ---
        let f_spawn = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, spec: Table| {
                // Обязательные поля: tile, x, y. Ошибки здесь ловит pcall
                // вызова обработчика.
                let tile: String = spec
                    .get("tile")
                    .map_err(|_| mlua::Error::runtime("world.spawn: обязательное поле 'tile'"))?;
                let x: i32 = spec
                    .get("x")
                    .map_err(|_| mlua::Error::runtime("world.spawn: обязательное поле 'x'"))?;
                let y: i32 = spec
                    .get("y")
                    .map_err(|_| mlua::Error::runtime("world.spawn: обязательное поле 'y'"))?;
                // Необязательные поля со значениями по умолчанию.
                let name: String = match spec.get("name") {
                    Ok(s) => s,
                    Err(_) => tile.clone(),
                };
                let hp: i32 = spec.get("hp").unwrap_or(1);
                let max_hp: i32 = spec.get("max_hp").unwrap_or(hp);
                let attack: i32 = spec.get("attack").unwrap_or(0);
                let defense: i32 = spec.get("defense").unwrap_or(0);
                let hostile: bool = spec.get("hostile").unwrap_or(false);
                let item: bool = spec.get("item").unwrap_or(false);
                c.borrow_mut().push(Command::Spawn(SpawnSpec {
                    tile,
                    x,
                    y,
                    name,
                    hp,
                    max_hp,
                    attack,
                    defense,
                    hostile,
                    item,
                }));
                Ok(())
            })
            .map_err(|e| format!("регистрация world.spawn: {}", e))?
        };

        // --- world.despawn(id): убрать сущность ---
        let f_despawn = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, id: u32| {
                c.borrow_mut().push(Command::Despawn(id));
                Ok(())
            })
            .map_err(|e| format!("регистрация world.despawn: {}", e))?
        };

        // --- world.set_hp / set_attack / set_defense ---
        let f_set_hp = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, (id, hp): (u32, i32)| {
                c.borrow_mut().push(Command::SetHp { id, hp });
                Ok(())
            })
            .map_err(|e| format!("регистрация world.set_hp: {}", e))?
        };
        let f_set_attack = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, (id, v): (u32, i32)| {
                c.borrow_mut().push(Command::SetAttack { id, v });
                Ok(())
            })
            .map_err(|e| format!("регистрация world.set_attack: {}", e))?
        };
        let f_set_defense = {
            let c = Rc::clone(&commands);
            lua.create_function(move |_lua, (id, v): (u32, i32)| {
                c.borrow_mut().push(Command::SetDefense { id, v });
                Ok(())
            })
            .map_err(|e| format!("регистрация world.set_defense: {}", e))?
        };

        let script = Script {
            lua,
            commands,
            hook_counter,
            tile_names,
            f_tile,
            f_walkable,
            f_say,
            f_sfx,
            f_spawn,
            f_despawn,
            f_set_hp,
            f_set_attack,
            f_set_defense,
        };

        // Хук безопасности ставим ДО выполнения исходника: бесконечный цикл
        // на верхнем уровне не должен вешать игру.
        script.install_safety_hook()?;

        // Компиляция и выполнение верхнего уровня скрипта (определения
        // функций и стартовый код).
        script
            .lua
            .load(source)
            .set_name("script")
            .exec()
            .map_err(|e| format!("ошибка Lua-скрипта: {}", e))?;

        Ok(script)
    }

    /// Ставит хук по инструкциям VM: прерывает обработчик, выполнивший
    /// слишком много инструкций (защита от бесконечных циклов).
    fn install_safety_hook(&self) -> Result<(), String> {
        let counter = Rc::clone(&self.hook_counter);
        self.lua
            .set_hook(
                HookTriggers::new().every_nth_instruction(HOOK_INTERVAL),
                move |_lua, _debug| {
                    counter.set(counter.get() + 1);
                    if counter.get() > MAX_HOOK_CALLS {
                        Err(mlua::Error::runtime(
                            "скрипт превысил лимит инструкций (бесконечный цикл?)",
                        ))
                    } else {
                        Ok(VmState::Continue)
                    }
                },
            )
            .map_err(|e| format!("установка хука безопасности: {}", e))
    }

    /// Порождает событие: собирает таблицу `world`, вызывает обработчик
    /// (если он определён в скрипте) и забирает накопленные команды.
    ///
    /// Ошибки обработчика возвращаются вызывающему коду — движок пишет их в
    /// журнал и продолжает партию. Команды, накопленные до ошибки, остаются
    /// в очереди до следующего [`take_commands`](Script::take_commands).
    pub fn fire(
        &self,
        event: &str,
        snap: &WorldSnapshot<'_>,
        args: &EventArgs,
    ) -> Result<(), String> {
        // Счётчик инструкций — на каждое событие свой.
        self.hook_counter.set(0);

        // Обработчик может быть не определён — это не ошибка.
        let handler: Option<Function> = self
            .lua
            .globals()
            .get(event)
            .map_err(|e| format!("чтение обработчика '{}': {}", event, e))?;
        let Some(handler) = handler else {
            return Ok(());
        };

        let world = self
            .build_world(snap)
            .map_err(|e| format!("сборка таблицы world: {}", e))?;

        // Вызов обработчика с аргументами события. Все ветки обёрнуты в
        // pcall-семантику mlua: ошибки становятся Err, а не паникой.
        let result = match args {
            EventArgs::None => handler.call::<()>(world),
            EventArgs::Move { x, y } => handler.call::<()>((world, *x, *y)),
            EventArgs::Pickup { item, x, y } => {
                handler.call::<()>((world, item.as_str(), *x, *y))
            }
            EventArgs::Attack { attacker, target, damage } => {
                handler.call::<()>((world, attacker.as_str(), target.as_str(), *damage))
            }
            EventArgs::Kill { victim, x, y } => {
                handler.call::<()>((world, victim.as_str(), *x, *y))
            }
            EventArgs::Hurt { damage, attacker } => {
                handler.call::<()>((world, *damage, attacker.as_str()))
            }
            EventArgs::End { won } => handler.call::<()>((world, *won)),
        };
        result.map_err(|e| format!("{}: {}", event, e))
    }

    /// Забирает и очищает очередь команд от скрипта.
    pub fn take_commands(&self) -> Vec<Command> {
        std::mem::take(&mut *self.commands.borrow_mut())
    }

    /// Собирает таблицу `world` из снимка состояния.
    fn build_world(&self, snap: &WorldSnapshot<'_>) -> mlua::Result<Table> {
        let lua = &self.lua;
        let world = lua.create_table()?;
        world.set("turn", snap.turn)?;
        world.set("width", snap.width)?;
        world.set("height", snap.height)?;
        world.set("items_left", snap.items_left)?;
        world.set("hostiles_left", snap.hostiles_left)?;
        world.set("player", self.entity_table(snap.player)?)?;

        // Список живых сущностей — последовательность (работает `#` и `ipairs`).
        let ents = lua.create_table()?;
        let mut idx: i32 = 1;
        for e in snap.entities.iter().filter(|e| e.alive()) {
            ents.set(idx, self.entity_table(e)?)?;
            idx += 1;
        }
        world.set("entities", ents)?;

        // Функции API (статические; clone — дешёвая ссылка на Lua-значение).
        world.set("tile", self.f_tile.clone())?;
        world.set("walkable", self.f_walkable.clone())?;
        world.set("say", self.f_say.clone())?;
        world.set("sfx", self.f_sfx.clone())?;
        world.set("spawn", self.f_spawn.clone())?;
        world.set("despawn", self.f_despawn.clone())?;
        world.set("set_hp", self.f_set_hp.clone())?;
        world.set("set_attack", self.f_set_attack.clone())?;
        world.set("set_defense", self.f_set_defense.clone())?;
        Ok(world)
    }

    /// Превращает сущность в Lua-таблицу.
    fn entity_table(&self, e: &Entity) -> mlua::Result<Table> {
        let t = self.lua.create_table()?;
        t.set("id", e.id)?;
        t.set("name", e.name.as_str())?;
        t.set(
            "tile",
            self.tile_names.get(e.tile as usize).cloned().unwrap_or_default(),
        )?;
        t.set("x", e.x)?;
        t.set("y", e.y)?;
        t.set("hp", e.hp)?;
        t.set("max_hp", e.max_hp)?;
        t.set("attack", e.attack)?;
        t.set("defense", e.defense)?;
        t.set("alive", e.alive())?;
        t.set("is_player", e.is_player)?;
        t.set("is_item", e.is_item)?;
        t.set("hostile", e.ai == Ai::Hostile)?;
        Ok(t)
    }
}

/// Имя звукового эффекта из скрипта → [`Sfx`].
///
/// Неизвестное имя — `None` (обработчик `world.sfx` сообщит об ошибке).
pub fn sfx_from_name(name: &str) -> Option<Sfx> {
    match name {
        "step" => Some(Sfx::Step),
        "pickup" => Some(Sfx::Pickup),
        "attack" => Some(Sfx::Attack),
        "hurt" => Some(Sfx::Hurt),
        "kill" => Some(Sfx::Kill),
        "victory" => Some(Sfx::Victory),
        "defeat" => Some(Sfx::Defeat),
        "menu_move" => Some(Sfx::MenuMove),
        "menu_select" => Some(Sfx::MenuSelect),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Color;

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
}