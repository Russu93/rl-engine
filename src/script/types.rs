//! Типы данных скриптового слоя: команды к движку, аргументы событий и
//! снимок мира для таблицы `world`.
//!
//! Скрипт не мутирует состояние игры напрямую: обработчики события складывают
//! [`Command`]-ы в очередь, а движок применяет их после возврата обработчика.

use crate::entity::Entity;
use crate::equipment::Equipment;
use crate::inventory::Inventory;
use crate::sound::Sfx;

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
    /// Убрать `count` предметов `name` из инвентаря (`world.take`).
    TakeItem { name: String, count: u32 },
    /// Положить `count` предметов `name` в инвентарь (`world.give`).
    GiveItem { name: String, count: u32 },
    /// Надеть предмет `name` из инвентаря (`world.equip`).
    Equip(String),
    /// Снять предмет из слота `slot` (`world.unequip`).
    Unequip(String),
    /// Выпить зелье `name` (`world.drink`).
    Drink(String),
    /// Открыть запертую дверь в клетке `(x, y)` ключом из инвентаря.
    OpenDoor { x: i32, y: i32 },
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
    /// Событие без дополнительных аргументов (`on_start`, `on_turn`, `on_wait`).
    None,
    /// Игрок сдвинулся в `(x, y)`.
    Move { x: i32, y: i32 },
    /// Игрок вступил на клетку с тайлом `tile` в точке `(x, y)`.
    EnterTile { tile: String, x: i32, y: i32 },
    /// Игрок нажал клавишу с именем `key` (`up`, `char:a` и т.п.).
    Key { key: String },
    /// Подобран предмет `item` в клетке `(x, y)`.
    Pickup { item: String, x: i32, y: i32 },
    /// `attacker` ударил `target` на `damage`.
    Attack { attacker: String, target: String, damage: i32 },
    /// Сущность `victim` погибла в клетке `(x, y)`.
    Kill { victim: String, x: i32, y: i32 },
    /// Сущность с `id` и именем `name` убрана командой `world.despawn`.
    Despawn { id: u32, name: String },
    /// Игрок получил `damage` от `attacker`.
    Hurt { damage: i32, attacker: String },
    /// Игрок открыл дверь с замком `lock` в клетке `(x, y)`.
    OpenDoor { lock: String, x: i32, y: i32 },
    /// Игрок надел предмет `item` в слот `slot` (`weapon`/`armor`/`trinket`).
    Equip { item: String, slot: String },
    /// Игрок выпил лечебный предмет `item`, восстановив `heal` HP.
    Drink { item: String, heal: i32 },
    /// Игрок выбросил `count` предметов `item` на клетку `(x, y)`.
    Drop { item: String, count: u32, x: i32, y: i32 },
    /// Игрок использовал свиток-заклинание `item` с эффектом `effect`
    /// (человекочитаемое описание: «лечение +5 HP», «огненный шар (радиус 2)»,
    /// «телепорт»).
    UseScroll { item: String, effect: String },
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
    /// Все сущности (фильтр по «живым» делает [`Script`](crate::script::Script)).
    pub entities: &'a [Entity],
    /// Сколько предметов ещё не подобрано.
    pub items_left: usize,
    /// Сколько враждебных сущностей живо.
    pub hostiles_left: usize,
    /// Инвентарь игрока (для таблицы `world.inventory`).
    pub inventory: &'a Inventory,
    /// Надетая экипировка игрока (для таблицы `world.equipment`).
    pub equipment: &'a Equipment,
}
