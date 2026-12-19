//! Ядро Lua-скриптов: загрузка [`Script`], выполнение обработчиков событий,
//! регистрация API мира и песочница безопасности.
//!
//! [`Script::new`] компилирует исходник и регистрирует таблицу `world`
//! (см. документацию модуля [`crate::script`]); [`Script::fire`] вызывает
//! обработчик события как `pcall` под защитой instruction-hook и лимита
//! памяти; команды скрипта копятся в очереди и извлекаются [`Script::take_commands`].

use super::types::{Command, EventArgs, SpawnSpec, WorldSnapshot};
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

/// Глобальные имена, заблокированные песочницей скриптов.
///
/// Обнуляются после загрузки исходника: обращение к ним в Lua даёт `nil`,
/// а попытка вызвать — ошибку «attempt to call a nil value».
pub(super) const BLOCKED_GLOBALS: [&str; 7] = [
    "io",
    "os",
    "debug",
    "require",
    "load",
    "loadstring",
    "dofile",
];

/// Загруженная Lua-скриптовая логика игры.
pub struct Script {
    /// Встроенная VM Lua 5.4.
    pub(super) lua: Lua,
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

        // Песочница: обнуляем опасные глобальные имена. Встроенная VM не
        // открывает библиотеки io/os/debug, а загрузчики кода принудительно
        // nil-ятся — у скрипта нет пути к файловой системе и процессу.
        {
            let globals = script.lua.globals();
            for name in BLOCKED_GLOBALS {
                let _ = globals.set(name, mlua::Value::Nil);
            }
        }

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
            EventArgs::EnterTile { tile, x, y } => {
                handler.call::<()>((world, tile.as_str(), *x, *y))
            }
            EventArgs::Key { key } => handler.call::<()>((world, key.as_str())),
            EventArgs::Pickup { item, x, y } => {
                handler.call::<()>((world, item.as_str(), *x, *y))
            }
            EventArgs::Attack { attacker, target, damage } => {
                handler.call::<()>((world, attacker.as_str(), target.as_str(), *damage))
            }
            EventArgs::Kill { victim, x, y } => {
                handler.call::<()>((world, victim.as_str(), *x, *y))
            }
            EventArgs::Despawn { id, name } => {
                handler.call::<()>((world, *id, name.as_str()))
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
        "step_soft" => Some(Sfx::StepSoft),
        "step_wet" => Some(Sfx::StepWet),
        "pickup" => Some(Sfx::Pickup),
        "attack" => Some(Sfx::Attack),
        "hurt" => Some(Sfx::Hurt),
        "kill" => Some(Sfx::Kill),
        "victory" => Some(Sfx::Victory),
        "defeat" => Some(Sfx::Defeat),
        "wait" => Some(Sfx::Wait),
        "spell" => Some(Sfx::Spell),
        "menu_move" => Some(Sfx::MenuMove),
        "menu_select" => Some(Sfx::MenuSelect),
        _ => None,
    }
}
