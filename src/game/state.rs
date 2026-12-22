//! Состояние игры: [`GameDef`] (описание мира), [`Game`] (изменяемое
//! состояние партии) и пошаговый цикл [`step`](struct.Game.html#method.step).
//!
//! Игровой цикл строго пошаговый: один ход игрока → ход всех монстров →
//! пересчёт обзора → проверка условий победы/поражения. Слой приложения
//! (меню, пауза, справка) живёт в модуле `app` этого пакета, headless-
//! симуляция — в модуле `sim` этого пакета.

use crate::entity::{Ai, Entity};
use crate::doors::{DoorDef, KeyDef};
use crate::equipment::{EquipRecipe, EquipSlot, Equipment};
use crate::fov;
use crate::inventory::{Inventory, DEFAULT_SLOTS};
use crate::map::GameMap;
use crate::scroll::ScrollDef;
use crate::script;
use crate::sound::Sfx;
use crate::term::Input;
use crate::tile::TileDef;
use crate::ui;
use std::collections::{HashMap, HashSet};

/// Минимальная ширина экрана (чтобы HUD и меню помещались даже на малых картах).
pub(super) const MIN_SCREEN_W: usize = 64;
/// Высота нижней панели (HUD) в строках.
pub(super) const HUD_H: usize = 7;
/// Минимум строк, которые остаются под карту: панель не съедает весь экран.
pub(super) const MIN_MAP_H: usize = 3;
/// Минимальная ширина полосы прогресса в HUD.
pub(super) const MIN_BAR_W: usize = 6;
/// Максимальная ширина полосы прогресса в HUD (на широких экранах).
pub(super) const MAX_BAR_W: usize = 40;

/// Максимум раундов отложенных скриптовых событий за одно событие
/// (защита от цепочек `on_despawn → despawn → on_despawn → ...`).
const MAX_SCRIPT_EVENT_ROUNDS: usize = 32;

/// Группа предмета для сортировки рюкзака: меньше номер — раньше в списке.
///
/// Порядок: лечебные предметы → ключи → экипируемые → прочее. Тип определяется
/// по описанию игры: `heal` у предмета-сущности, список ключей и рецептов
/// экипировки.
fn item_group(def: &GameDef, name: &str) -> u8 {
    if def
        .entities
        .iter()
        .any(|e| e.is_item && e.name == name && e.heal > 0)
    {
        0
    } else if def.scrolls.iter().any(|s| s.name == name) {
        1
    } else if def.keys.iter().any(|k| k.name == name) {
        2
    } else if def.equip.iter().any(|r| r.name == name) {
        3
    } else {
        4
    }
}

/// Порядок обхода соседей: сначала горизонталь, потом вертикаль.
///
/// Порядок фиксированный: при равных вариантах хода монстр выбирает первого
/// из них, поэтому поведение детерминировано (и при равенстве монстр
/// предпочитает шагать по горизонтали — как и в прежнем жадном AI).
const DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Глубина поиска пути монстром: максимальное расстояние от игрока (в клетках),
/// на котором монстр ещё «чувствует» игрока и идёт к нему в обход стен.
/// Дальше монстр откатывается к прежнему жадному шагу.
pub(super) const CHASE_MAX_DIST: i32 = 24;

/// Потолок клеток, которые обходит поиск пути за один ход.
///
/// Обход в ширину линеен по площади карты, но ограничение не даёт ходу
/// монстров разрастаться на картах в десятки тысяч клеток.
const CHASE_MAX_CELLS: usize = 4096;

/// Поле погони: расстояние от игрока до каждой достижимой клетки.
///
/// Клетки за пределом [`CHASE_MAX_DIST`] (или недостижимые из-за стен) в поле
/// отсутствуют — для них монстр использует жадный шаг.
pub(super) type ChaseField = HashMap<(i32, i32), i32>;

/// Условие победы в игре.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Victory {
    /// Собрать все предметы на карте.
    CollectAllItems,
    /// Уничтожить всех враждебных сущностей.
    KillAllHostiles,
}

/// Статическое описание игры — результат разбора `.rgl`-файла.
///
/// [`GameDef`] полностью описывает «мир» до начала партии: какие бывают
/// клетки, как выглядит карта, кто на ней стоит и когда игра заканчивается.
#[derive(Clone, Debug)]
pub struct GameDef {
    /// Название игры (используется в заголовке и для имени бинарника).
    pub name: String,
    /// Ширина карты в клетках.
    pub width: usize,
    /// Высота карты в клетках.
    pub height: usize,
    /// Радиус обзора игрока в клетках.
    pub vision_radius: i32,
    /// Все типы клеток игры (индексируются по id).
    pub tiles: Vec<TileDef>,
    /// Сетка подземелья.
    pub map: GameMap,
    /// Все сущности: игрок, монстры, предметы.
    pub entities: Vec<Entity>,
    /// Идентификатор сущности-игрока (в [`entities`](GameDef::entities)).
    pub player_id: u32,
    /// Условие победы.
    pub victory: Victory,
    /// Стартовые строки игрового журнала (показываются при запуске).
    pub intro: Vec<String>,
    /// Исходник Lua-скрипта игровой логики (директива `script` в `.rgl`).
    ///
    /// `None` — игра живёт только на встроенной логике движка.
    pub script: Option<String>,
    /// Цветовая тема интерфейса (директива `theme` в `.rgl`).
    pub theme: ui::Theme,
    /// Рецепты экипируемых предметов (сущности с флагом `equip` в `.rgl`).
    ///
    /// Рецепт привязан к **имени** предмета: надеть можно любой предмет с этим
    /// именем, лежит ли он на карте или уже в инвентаре. Пустой список — в игре
    /// нет экипируемых предметов.
    pub equip: Vec<EquipRecipe>,
    /// Описания предметов-ключей (сущности с флагом `key <замок>` в `.rgl`).
    ///
    /// Ключ привязан к имени предмета: подойдёт любой предмет с этим именем
    /// из инвентаря. Пустой список — в игре нет ключей.
    pub keys: Vec<KeyDef>,
    /// Запертые двери (директивы `door <замок> <тайл> <открытый-тайл>`).
    ///
    /// Пустой список — в игре нет дверей.
    pub doors: Vec<DoorDef>,
    /// Описания свитков-заклинаний (сущности с флагом `scroll <эффект>` в `.rgl`).
    ///
    /// Свиток привязан к имени предмета: подойдёт любой предмет с этим именем
    /// из инвентаря. Пустой список — в игре нет свитков.
    pub scrolls: Vec<ScrollDef>,
}

/// Изменяемое состояние игры.
///
/// [`Game`] хранит всё, что меняется по ходу партии: что сейчас видно, что
/// уже исследовано, журнал событий, номер хода и признаки конца игры.
pub struct Game {
    /// Статическое описание мира (не меняется во время игры).
    pub def: GameDef,
    /// Клетки, видимые прямо сейчас (в радиусе обзора и без препятствий).
    pub visible: HashSet<(i32, i32)>,
    /// Клетки, которые игрок уже когда-либо видел (помнятся, но затемнены).
    pub explored: HashSet<(i32, i32)>,
    /// Журнал событий (последние сообщения показываются внизу экрана).
    pub log: Vec<String>,
    /// Номер текущего хода (увеличивается после каждого полного хода).
    pub turn: u32,
    /// Игра завершена (победа, поражение или выход).
    pub over: bool,
    /// Завершена ли игра победой (актуально, когда [`over`](Game::over) = true).
    pub won: bool,
    /// Всего предметов на карте (для прогресса в HUD).
    pub(super) items_total: usize,
    /// Всего враждебных сущностей на карте (для прогресса в HUD).
    pub(super) hostiles_total: usize,
    /// Звуковые события, накопившиеся с последнего [`drain_sfx`](Game::drain_sfx).
    ///
    /// Сама логика звука не проигрывает: она лишь складывает эффекты в эту
    /// очередь, а решает [`advance`] (экранный слой) или вызывающий код.
    /// Так [`Game::step`](Game::step) остаётся чистой и тестируемой headless.
    sfx: Vec<Sfx>,
    /// Lua-скрипт игровой логики (если задан в описании игры).
    script: Option<script::Script>,
    /// Идёт ли сейчас обработка скриптового события (защита от вложенных
    /// вызовов: события из команд скрипта откладываются в очередь).
    script_busy: bool,
    /// События, накопленные при применении команд скрипта (например
    /// `on_despawn`); проигрываются после основного обработчика.
    pending_events: Vec<(String, script::EventArgs)>,
    /// Инвентарь игрока: подобранные предметы с ограниченным числом слотов.
    inventory: Inventory,
    /// Экипировка игрока: надетые предметы по слотам.
    equipment: Equipment,
}

impl Game {
    /// Создаёт новое состояние игры из описания [`GameDef`].
    ///
    /// Считает стартовое количество предметов и врагов, пересчитывает обзор
    /// от позиции игрока и заполняет журнал стартовыми сообщениями.
    pub fn new(def: GameDef) -> Self {
        // Считаем стартовые счётчики для HUD (прогресс победы).
        let items_total = def.entities.iter().filter(|e| e.is_item).count();
        let hostiles_total = def
            .entities
            .iter()
            .filter(|e| e.ai == Ai::Hostile && !e.is_player)
            .count();
        // Пытаемся загрузить Lua-скрипт, если он задан в описании игры.
        // Ошибка не фатальна: игра продолжит без скрипта, а сообщение
        // попадёт в журнал.
        let mut script_error: Option<String> = None;
        let loaded_script = match def.script.as_deref() {
            Some(src) => match script::Script::new(src, &def.map, &def.tiles) {
                Ok(s) => Some(s),
                Err(e) => {
                    script_error = Some(e);
                    None
                }
            },
            None => None,
        };
        let mut g = Game {
            def,
            visible: HashSet::new(),
            explored: HashSet::new(),
            log: Vec::new(),
            turn: 0,
            over: false,
            won: false,
            items_total,
            hostiles_total,
            sfx: Vec::new(),
            script: loaded_script,
            script_busy: false,
            pending_events: Vec::new(),
            inventory: Inventory::new(DEFAULT_SLOTS),
            equipment: Equipment::new(),
        };
        // Пересчитываем обзор от стартовой позиции игрока.
        let (px, py) = {
            let p = g.player();
            (p.x, p.y)
        };
        g.update_visibility(px, py);
        // Заполняем журнал стартовыми строками из описания игры.
        for m in &g.def.intro.clone() {
            g.log.push(m.clone());
        }
        if let Some(e) = script_error {
            g.log_msg(format!("Скрипт не загружен: {}", e));
        }
        // Событие начала игры: скрипт может добавить свои сообщения.
        g.fire_script("on_start", script::EventArgs::None);
        g
    }

    /// Индекс сущности-игрока в [`entities`](GameDef::entities).
    ///
    /// Паника, если игрока нет (это ошибка описания игры).
    pub fn player_index(&self) -> usize {
        self.def
            .entities
            .iter()
            .position(|e| e.id == self.def.player_id)
            .expect("player entity missing")
    }

    /// Ссылка на сущность игрока.
    pub fn player(&self) -> &Entity {
        let i = self.player_index();
        &self.def.entities[i]
    }

    /// Изменяемая ссылка на сущность игрока.
    fn player_mut(&mut self) -> &mut Entity {
        let i = self.player_index();
        &mut self.def.entities[i]
    }

    /// Инвентарь игрока: подобранные предметы.
    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// Экипировка игрока: надетые предметы по слотам.
    pub fn equipment(&self) -> &Equipment {
        &self.equipment
    }

    /// Рецепт экипируемого предмета по имени (если такое имя есть в описании).
    pub fn equip_recipe(&self, name: &str) -> Option<&EquipRecipe> {
        self.def.equip.iter().find(|r| r.name == name)
    }

    /// Надевает предмет `name` из инвентаря в его слот.
    ///
    /// Предмет должен быть экипируемым (иметь рецепт в описании игры) и лежать
    /// в инвентаре. Если слот уже занят, прежний предмет возвращается в
    /// инвентарь, а его бонусы снимаются. Бонусы нового предмета применяются к
    /// характеристикам героя. Возвращает `true`, если надевание состоялось.
    pub fn equip_item(&mut self, name: &str) -> bool {
        // Рецепт обязателен: без него предмет не экипируется.
        let Some(recipe) = self.equip_recipe(name).cloned() else {
            self.log_msg(format!("«{}» нельзя экипировать.", name));
            return false;
        };
        // Предмет должен быть в инвентаре.
        if !self.inventory.has(name) {
            self.log_msg(format!("«{}» нет в инвентаре.", name));
            return false;
        }
        // Забираем один предмет из инвентаря (он уходит в слот).
        self.inventory.remove(name, 1);
        // Если слот был занят — снимаем старый: бонусы вниз, предмет в инвентарь.
        if let Some(old) = self.equipment.equip(recipe.clone()) {
            self.apply_equip_bonus(&old, -1);
            self.return_to_inventory(&old);
            self.log_msg(format!("Снято: «{}».", old.name));
        }
        // Надеваем новый и применяем бонусы.
        self.apply_equip_bonus(&recipe, 1);
        self.log_msg(format!(
            "Надето: «{}» [{}].",
            recipe.name,
            recipe.slot.title()
        ));
        // Событие надевания: скрипт видит предмет и слот.
        self.fire_script(
            "on_equip",
            script::EventArgs::Equip {
                item: recipe.name,
                slot: recipe.slot.as_str().to_string(),
            },
        );
        true
    }

    /// Снимает предмет из слота, возвращая его в инвентарь.
    ///
    /// Бонусы предмета вычитаются из характеристик героя. Возвращает `true`, если
    /// слот был занят и предмет снят.
    pub fn unequip_slot(&mut self, slot: EquipSlot) -> bool {
        let Some(recipe) = self.equipment.unequip(slot) else {
            return false; // слот и так пуст
        };
        self.apply_equip_bonus(&recipe, -1);
        self.return_to_inventory(&recipe);
        self.log_msg(format!("Снято: «{}».", recipe.name));
        true
    }

    /// Возвращает предмет в инвентарь (при снятии или замене в слоте).
    ///
    /// Если инвентарь полон и стека с таким именем нет, предмет теряется — но
    /// это крайний случай (освободив слот, чаще всего место находится).
    fn return_to_inventory(&mut self, recipe: &EquipRecipe) {
        if self.inventory.add(&recipe.name, recipe.tile, 1) == 0 {
            self.log_msg(format!("Инвентарь полон: «{}» потеряно.", recipe.name));
        }
    }

    /// Применяет (или снимает, при `sign = -1`) бонусы надетого предмета к
    /// герою.
    ///
    /// При надевании бонус к здоровью сразу добавляется к текущему HP; при
    /// снятии HP не даёт превысить уменьшившийся максимум.
    fn apply_equip_bonus(&mut self, recipe: &EquipRecipe, sign: i32) {
        let p = self.player_mut();
        p.attack += sign * recipe.atk_bonus;
        p.defense += sign * recipe.def_bonus;
        p.max_hp += sign * recipe.hp_bonus;
        if sign > 0 {
            p.hp += recipe.hp_bonus;
        } else if p.hp > p.max_hp {
            p.hp = p.max_hp;
        }
    }

    /// Сколько HP восстанавливает лечебный предмет с именем `name`
    /// (0 — предмет не лечебный).
    pub fn heal_amount(&self, name: &str) -> i32 {
        self.def
            .entities
            .iter()
            .find(|e| e.is_item && e.name == name && e.heal > 0)
            .map(|e| e.heal)
            .unwrap_or(0)
    }

    /// Лечебные стеки в инвентаре: `(имя, сколько HP лечит, количество)`.
    ///
    /// По этому списку строится меню зелий (клавиша `P`).
    pub fn healable_stacks(&self) -> Vec<(String, i32, u32)> {
        self.inventory
            .items()
            .iter()
            .filter_map(|item| {
                let heal = self.heal_amount(&item.name);
                if heal > 0 {
                    Some((item.name.clone(), heal, item.count))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Сортирует рюкзак: сначала по типу предмета, затем по алфавиту.
    ///
    /// Порядок групп: лечебные предметы → свитки → ключи → экипируемые → прочее.
    /// Вызывается автоматически после подбора предмета ([`pickup_at`](Self::pickup_at)),
    /// поэтому рюкзак всегда лежит в аккуратном порядке.
    pub fn sort_inventory(&mut self) {
        let def = &self.def;
        self.inventory
            .sort_by_key(|item| (item_group(def, &item.name), item.name.clone()));
    }

    /// Выпивает лечебный предмет `name` из инвентаря.
    ///
    /// Восстанавливает HP (не выше максимума) и расходует один предмет из
    /// стека. Возвращает `true`, если зелье выпито. Отказы: предмет не
    /// лечебный, его нет в инвентаре или здоровье уже полное.
    pub fn drink_potion(&mut self, name: &str) -> bool {
        let heal = self.heal_amount(name);
        if heal <= 0 {
            self.log_msg(format!("«{}» нельзя выпить.", name));
            return false;
        }
        if !self.inventory.has(name) {
            self.log_msg(format!("«{}» нет в инвентаре.", name));
            return false;
        }
        // На полном здоровье зелье не тратим — жалко.
        if self.player().hp >= self.player().max_hp {
            self.log_msg("Здоровье уже полное — зелье не нужно.".into());
            return false;
        }
        // Расходуем один предмет из стека и лечим героя.
        self.inventory.remove(name, 1);
        let (healed, hp, max_hp) = {
            let p = self.player_mut();
            let before = p.hp;
            p.hp = (p.hp + heal).min(p.max_hp);
            (p.hp - before, p.hp, p.max_hp)
        };
        self.log_msg(format!(
            "Выпито «{}»: +{} HP ({}/{}).",
            name, healed, hp, max_hp
        ));
        self.sfx.push(Sfx::Spell);
        // Событие глотка: скрипт видит предмет и сколько HP восстановлено.
        self.fire_script(
            "on_drink",
            script::EventArgs::Drink { item: name.to_string(), heal },
        );
        true
    }

    /// Эффект свитка-заклинания с именем `name` (None — предмет не свиток).
    ///
    /// Свиток привязан к имени предмета (см. [`GameDef::scrolls`]): подойдёт
    /// любой предмет с этим именем из инвентаря.
    pub fn scroll_effect(&self, name: &str) -> Option<crate::scroll::ScrollEffect> {
        self.def
            .scrolls
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.effect)
    }

    /// Свитковые стеки в инвентаре: `(имя, описание эффекта, количество)`.
    ///
    /// По этому списку строится раздел свитков в интерфейсе использования.
    pub fn scroll_stacks(&self) -> Vec<(String, String, u32)> {
        self.inventory
            .items()
            .iter()
            .filter_map(|item| {
                self.scroll_effect(&item.name)
                    .map(|eff| (item.name.clone(), eff.description(), item.count))
            })
            .collect()
    }

    /// Использует свиток-заклинание `name` из инвентаря.
    ///
    /// Свиток расходуется (одна штука из стека) и срабатывает его эффект
    /// (см. [`ScrollEffect`](crate::scroll::ScrollEffect)):
    ///
    ///   * `heal N` — восстанавливает `N` HP (на полном здоровье не тратится);
    ///   * `fireball N` — поджигает всех врагов в радиусе `N` клеток от героя
    ///     (урон `N + 1`, магия игнорирует защиту);
    ///   * `teleport` — переносит героя в случайную свободную проходимую клетку.
    ///
    /// Возвращает `true`, если свиток сработал (предмет есть и эффект применён).
    pub fn use_scroll(&mut self, name: &str) -> bool {
        let Some(effect) = self.scroll_effect(name) else {
            self.log_msg(format!("«{}» — не свиток.", name));
            return false;
        };
        if !self.inventory.has(name) {
            self.log_msg(format!("«{}» нет в инвентаре.", name));
            return false;
        }
        // Лечащий свиток на полном здоровье не тратим — жалко (как зелье).
        if let crate::scroll::ScrollEffect::Heal { power } = effect {
            if self.player().hp >= self.player().max_hp {
                self.log_msg("Здоровье уже полное — свиток не нужен.".into());
                return false;
            }
            self.inventory.remove(name, 1);
            let (healed, hp, max_hp) = {
                let p = self.player_mut();
                let before = p.hp;
                p.hp = (p.hp + power).min(p.max_hp);
                (p.hp - before, p.hp, p.max_hp)
            };
            self.log_msg(format!(
                "Свиток «{}»: {} (+{} HP, {}/{}).",
                name,
                effect.description(),
                healed,
                hp,
                max_hp
            ));
            self.sfx.push(Sfx::Spell);
            self.fire_script(
                "on_use_scroll",
                script::EventArgs::UseScroll {
                    item: name.to_string(),
                    effect: effect.description(),
                },
            );
            return true;
        }
        // Остальные эффекты тратят свиток всегда.
        self.inventory.remove(name, 1);
        self.log_msg(format!(
            "Свиток «{}»: {}.",
            name,
            effect.description()
        ));
        self.sfx.push(Sfx::Spell);
        match effect {
            crate::scroll::ScrollEffect::Fireball { power } => {
                self.fireball(name, power);
            }
            crate::scroll::ScrollEffect::Teleport => {
                self.teleport_hero();
            }
            crate::scroll::ScrollEffect::Heal { .. } => {}
        }
        self.fire_script(
            "on_use_scroll",
            script::EventArgs::UseScroll {
                item: name.to_string(),
                effect: effect.description(),
            },
        );
        // Огненный шар мог добить последних врагов — проверяем конец игры.
        self.check_end();
        true
    }

    /// Огненный шар: поджигает всех враждебных существ в радиусе `power`
    /// клеток от героя (евклидово, диагонали входят).
    ///
    /// Урон магии равен `power + 1` и игнорирует защиту цели (минимум 1).
    /// Для каждого задетого врага emits события `on_attack` и (при гибели)
    /// `on_kill` — скрипт видит полную картину боя.
    fn fireball(&mut self, scroll_name: &str, power: i32) {
        let (px, py) = {
            let p = self.player();
            (p.x, p.y)
        };
        let radius_sq = power * power;
        // Собираем индексы целей заранее: borrows не конфликтуют с мутацией.
        let targets: Vec<usize> = self
            .def
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive() && !e.is_player && !e.is_item && e.ai == Ai::Hostile)
            .filter(|(_, e)| {
                let dx = e.x - px;
                let dy = e.y - py;
                dx * dx + dy * dy <= radius_sq
            })
            .map(|(i, _)| i)
            .collect();
        let damage = power + 1;
        let hit_any = !targets.is_empty();
        for i in targets {
            let tname = self.def.entities[i].name.clone();
            self.def.entities[i].hp -= damage;
            self.sfx.push(Sfx::Attack);
            self.log_msg(format!(
                "Огненная волна сжигает {} на {} (у {} {} HP)",
                tname,
                damage,
                tname,
                self.def.entities[i].hp.max(0)
            ));
            self.fire_script(
                "on_attack",
                script::EventArgs::Attack {
                    attacker: scroll_name.to_string(),
                    target: tname.clone(),
                    damage,
                },
            );
            if !self.def.entities[i].alive() {
                self.log_msg(format!("{} повержен!", tname));
                self.sfx.push(Sfx::Kill);
                let (kx, ky) = (self.def.entities[i].x, self.def.entities[i].y);
                self.fire_script(
                    "on_kill",
                    script::EventArgs::Kill { victim: tname, x: kx, y: ky },
                );
            }
        }
        if !hit_any {
            self.log_msg("Взрыв огненного шара никого не задел.".into());
        }
    }

    /// Телепорт: переносит героя в случайную свободную проходимую клетку.
    ///
    /// Клетка выбирается детерминированно (псевдослучайно по номеру хода и
    /// текущей позиции), чтобы поведение игры оставалось воспроизводимым.
    fn teleport_hero(&mut self) {
        let (px, py) = {
            let p = self.player();
            (p.x, p.y)
        };
        // Все проходимые свободные клетки (без существ и предметов).
        let mut spots: Vec<(i32, i32)> = Vec::new();
        for y in 0..self.def.height as i32 {
            for x in 0..self.def.width as i32 {
                if (x, y) == (px, py) {
                    continue;
                }
                if !self.def.map.walkable(&self.def.tiles, x, y) {
                    continue;
                }
                if self.creature_at(x, y).is_some() || self.item_at(x, y).is_some() {
                    continue;
                }
                spots.push((x, y));
            }
        }
        if spots.is_empty() {
            self.log_msg("Свиток телепортируется, но вокруг нет свободных клеток.".into());
            return;
        }
        // Простой детерминированный хеш от состояния (xorshift-шаг).
        let mut seed = (self.turn as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ ((px as u64) << 32)
            ^ (py as u64)
            ^ 0xA5A5_A5A5_5A5A_5A5A;
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let idx = (seed % spots.len() as u64) as usize;
        let (nx, ny) = spots[idx];
        {
            let p = self.player_mut();
            p.x = nx;
            p.y = ny;
        }
        self.log_msg(format!("Вас перенесло в ({}; {}).", nx, ny));
        // Телепорт меняет обзор: пересчитываем видимость от новой позиции.
        self.update_visibility(nx, ny);
    }

    /// Выбрасывает `count` предметов `name` из инвентаря на клетку рядом с героем.
    ///
    /// Предмет ложится в первую свободную проходимую клетку по соседству (в
    /// порядке: север, восток, юг, запад, затем диагонали). Возвращает `true`,
    /// если предмет выброшен. Отказы: предмета нет в инвентаре или все
    /// соседние клетки заняты.
    pub fn drop_item(&mut self, name: &str, count: u32) -> bool {
        if count == 0 || !self.inventory.has(name) {
            self.log_msg(format!("«{}» нет в инвентаре.", name));
            return false;
        }
        // Тайл предмета — из стека инвентаря (нужен для отрисовки на карте).
        let tile = self
            .inventory
            .items()
            .iter()
            .find(|i| i.name == name)
            .map(|i| i.tile)
            .unwrap_or(0);
        let (px, py) = {
            let p = self.player();
            (p.x, p.y)
        };
        // Ищем свободную клетку по соседству с героем.
        const NEIGHBORS: [(i32, i32); 8] = [
            (0, -1),
            (1, 0),
            (0, 1),
            (-1, 0),
            (1, -1),
            (1, 1),
            (-1, 1),
            (-1, -1),
        ];
        let mut spot = None;
        for (dx, dy) in NEIGHBORS {
            let (x, y) = (px + dx, py + dy);
            if !self.def.map.in_bounds(x, y) {
                continue;
            }
            if !self.def.map.walkable(&self.def.tiles, x, y) {
                continue;
            }
            if self.creature_at(x, y).is_some() || self.item_at(x, y).is_some() {
                continue;
            }
            spot = Some((x, y));
            break;
        }
        let Some((x, y)) = spot else {
            self.log_msg(format!(
                "Некуда положить «{}» — соседние клетки заняты.",
                name
            ));
            return false;
        };
        // Убираем из инвентаря и кладём предмет на карту.
        let took = self.inventory.remove(name, count);
        let id = self.def.entities.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        let heal = self.heal_amount(name);
        self.def.entities.push(Entity {
            id,
            tile,
            x,
            y,
            hp: 1,
            max_hp: 1,
            attack: 0,
            defense: 0,
            name: name.to_string(),
            is_player: false,
            is_item: true,
            heal,
            ai: Ai::Static,
        });
        self.log_msg(format!(
            "Выброшено: «{}» ×{} — лежит на ({}, {}).",
            name, took, x, y
        ));
        // Событие выброса: скрипт видит предмет, количество и клетку.
        self.fire_script(
            "on_drop",
            script::EventArgs::Drop {
                item: name.to_string(),
                count: took,
                x,
                y,
            },
        );
        true
    }

    /// Замок, который открывает предмет с именем `name` (`None` — не ключ).
    pub fn key_lock(&self, name: &str) -> Option<&str> {
        self.def
            .keys
            .iter()
            .find(|k| k.name == name)
            .map(|k| k.lock.as_str())
    }

    /// Дверь в клетке `(x, y)`, если эта клетка — запертая дверь.
    ///
    /// Уже открытая дверь — это обычный тайл, поэтому `None`. Вне границ карты
    /// дверей нет: `tile_at` вернул бы нулевой тайл, а он может быть дверью.
    pub fn door_at(&self, x: i32, y: i32) -> Option<&DoorDef> {
        if !self.def.map.in_bounds(x, y) {
            return None;
        }
        let tile = self.def.map.tile_at(x, y);
        self.def.doors.iter().find(|d| d.tile == tile)
    }

    /// Есть ли в инвентаре ключ от замка `lock`.
    pub fn has_key_for(&self, lock: &str) -> bool {
        self.def
            .keys
            .iter()
            .any(|k| k.lock == lock && self.inventory.has(&k.name))
    }

    /// Имя ключа из инвентаря, который открывает замок `lock`.
    ///
    /// Если подходящих ключей несколько, берётся первый по порядку описания.
    fn key_name_for_lock(&self, lock: &str) -> Option<String> {
        self.def
            .keys
            .iter()
            .find(|k| k.lock == lock && self.inventory.has(&k.name))
            .map(|k| k.name.clone())
    }

    /// Пытается открыть запертую дверь в клетке `(x, y)`.
    ///
    /// Если клетка — дверь и в инвентаре есть ключ от её замка, клетка
    /// превращается в тайл открытой двери, а один ключ расходуется. Иначе
    /// в журнал пишется, что дверь заперта. Возвращает `true`, если дверь
    /// открыта.
    pub fn open_door(&mut self, x: i32, y: i32) -> bool {
        let Some(door) = self.door_at(x, y).cloned() else {
            return false;
        };
        let Some(key) = self.key_name_for_lock(&door.lock) else {
            // Ключа нет: подсказываем, какой ключ подошёл бы (если он есть в игре).
            match self.def.keys.iter().find(|k| k.lock == door.lock) {
                Some(k) => self.log_msg(format!("Дверь заперта. Нужен ключ «{}».", k.name)),
                None => self.log_msg(format!("Дверь заперта (замок «{}»).", door.lock)),
            }
            return false;
        };
        // Тратим ключ и превращаем клетку в открытую дверь.
        self.inventory.remove(&key, 1);
        self.def.map.set(x, y, door.open_tile);
        self.log_msg(format!("Дверь открыта ключом «{}».", key));
        self.sfx.push(Sfx::Door);
        // Событие открытия двери: скрипт может отреагировать (засада и т.п.).
        self.fire_script(
            "on_open_door",
            script::EventArgs::OpenDoor { lock: door.lock, x, y },
        );
        true
    }

    /// Пересчитывает видимость и исследованные клетки от точки `(px, py)`.
    ///
    /// Все newly видимые клетки добавляются в [`explored`](Game::explored)
    /// (чтобы игрок помнил уже пройденные места), а [`visible`](Game::visible)
    /// заменяется свежим набором.
    fn update_visibility(&mut self, px: i32, py: i32) {
        let r = self.def.vision_radius;
        let vis = fov::compute_visible(&self.def.map, &self.def.tiles, px, py, r);
        for c in &vis {
            self.explored.insert(*c);
        }
        self.visible = vis;
    }

    /// Добавляет сообщение в журнал, обрезая его до разумного размера.
    ///
    /// Когда сообщений становится больше 200, старые 100 отбрасываются,
    /// чтобы журнал не рос бесконечно.
    fn log_msg(&mut self, s: String) {
        self.log.push(s);
        if self.log.len() > 200 {
            self.log.drain(0..100);
        }
    }

    /// Публичное добавление сообщения в журнал (для экранного слоя).
    ///
    /// Например, чтобы показать результат переключения звука по клавише `M`.
    pub fn say(&mut self, msg: impl Into<String>) {
        self.log_msg(msg.into());
    }

    /// Забирает и очищает накопленные звуковые события.
    ///
    /// Вызывается из экранного слоя (`advance`) после каждого шага:
    /// события шага проигрываются и очередь опустошается.
    pub fn drain_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sfx)
    }

    /// Порождает событие Lua-скрипта (если скрипт загружен).
    ///
    /// Строит снимок мира, вызывает обработчик события и применяет команды,
    /// накопленные скриптом. Ошибки обработчика попадают в журнал — партия
    /// продолжается.
    ///
    /// Вложенные вызовы (события, порождённые командами скрипта, например
    /// `on_despawn`) не рекурсивны: они ставятся в очередь и проигрываются
    /// после основного обработчика, с ограничением длины цепочки.
    fn fire_script(&mut self, event: &str, args: script::EventArgs) {
        if self.script.is_none() {
            return;
        }
        // Вложенный вызов во время применения команд — откладываем.
        if self.script_busy {
            self.pending_events.push((event.to_string(), args));
            return;
        }
        self.script_busy = true;
        self.run_script_event(event, args);
        // События, накопленные при применении команд (on_despawn и т.п.).
        // Цепочка ограничена: скрипт не может зациклить движок вглубь.
        let mut rounds = 0;
        while !self.pending_events.is_empty() && rounds < MAX_SCRIPT_EVENT_ROUNDS {
            rounds += 1;
            let (event, args) = self.pending_events.remove(0);
            self.run_script_event(&event, args);
        }
        self.pending_events.clear();
        self.script_busy = false;
    }

    /// Тело события: снимок мира → обработчик → применение команд скрипта.
    fn run_script_event(&mut self, event: &str, args: script::EventArgs) {
        // Снимок состояния мира для таблицы `world`.
        let pi = self.player_index();
        let snap = script::WorldSnapshot {
            turn: self.turn,
            width: self.def.width,
            height: self.def.height,
            player: &self.def.entities[pi],
            entities: &self.def.entities,
            items_left: self.remaining_items(),
            hostiles_left: self.remaining_hostiles(),
            inventory: &self.inventory,
            equipment: &self.equipment,
        };
        let result = {
            let scr = self.script.as_ref().expect("проверено выше");
            scr.fire(event, &snap, &args)
        };
        if let Err(e) = result {
            self.log_msg(format!("Ошибка скрипта [{}]: {}", event, e));
        }
        // Команды скрипта применяются после возврата обработчика.
        let cmds = {
            let scr = self.script.as_ref().expect("проверено выше");
            scr.take_commands()
        };
        for cmd in cmds {
            self.apply_script_command(cmd);
        }
    }

    /// Хук ввода для скрипта: порождает событие `on_key` с именем клавиши.
    ///
    /// Вызывается экранным слоем для каждого нажатия во время партии, в том
    /// для клавиш, которые не тратят ход (буквы, Enter, Esc). Имена клавиш:
    /// `up`, `down`, `left`, `right`, `wait`, `confirm`, `back`, `quit`
    /// и `char:<символ>`.
    pub fn on_key(&mut self, input: Input) {
        let key: String = match input {
            Input::Up => "up".into(),
            Input::Down => "down".into(),
            Input::Left => "left".into(),
            Input::Right => "right".into(),
            Input::Wait => "wait".into(),
            Input::Confirm => "confirm".into(),
            Input::Back => "back".into(),
            Input::Quit => "quit".into(),
            Input::Char(c) => format!("char:{}", c),
            // Изменение размера окна — служебное событие, скрипт не дёргаем.
            Input::Resize => return,
        };
        self.fire_script("on_key", script::EventArgs::Key { key });
    }

    /// Применяет одну команду от Lua-скрипта к состоянию игры.
    pub(super) fn apply_script_command(&mut self, cmd: script::Command) {
        match cmd {
            script::Command::Say(msg) => self.log_msg(msg),
            script::Command::Sfx(sfx) => self.sfx.push(sfx),
            script::Command::Despawn(id) => {
                // «Убрать» = пометить мёртвой: индексы сущностей остаются
                // стабильными (в отличие от удаления из списка).
                if let Some(e) = self.def.entities.iter_mut().find(|e| e.id == id) {
                    e.hp = 0;
                    // Событие исчезновения сущности для скрипта.
                    let name = e.name.clone();
                    self.fire_script(
                        "on_despawn",
                        script::EventArgs::Despawn { id, name },
                    );
                }
            }
            script::Command::SetHp { id, hp } => {
                if let Some(e) = self.def.entities.iter_mut().find(|e| e.id == id) {
                    e.hp = hp.min(e.max_hp);
                }
            }
            script::Command::SetAttack { id, v } => {
                if let Some(e) = self.def.entities.iter_mut().find(|e| e.id == id) {
                    e.attack = v.max(0);
                }
            }
            script::Command::SetDefense { id, v } => {
                if let Some(e) = self.def.entities.iter_mut().find(|e| e.id == id) {
                    e.defense = v.max(0);
                }
            }
            script::Command::Spawn(spec) => self.spawn_entity(spec),
            // --- API инвентаря, экипировки и зелий из скрипта ---
            script::Command::TakeItem { name, count } => {
                let took = self.inventory.remove(&name, count);
                if took == 0 {
                    self.log_msg(format!("Скрипт: «{}» нет в инвентаре.", name));
                }
            }
            script::Command::GiveItem { name, count } => {
                // Тайл предмета берём с карты: у предмета-сущности с таким
                // именем он уже объявлен. Нет такого предмета — тайл 0.
                let tile = self
                    .def
                    .entities
                    .iter()
                    .find(|e| e.name == name)
                    .map_or(0, |e| e.tile);
                let added = self.inventory.add(&name, tile, count);
                if added == 0 {
                    self.log_msg(format!("Скрипт: инвентарь полон, «{}» не помещается.", name));
                }
            }
            script::Command::Equip(name) => {
                self.equip_item(&name);
            }
            script::Command::Unequip(slot) => {
                match EquipSlot::by_name(&slot) {
                    Some(s) => {
                        self.unequip_slot(s);
                    }
                    None => self.log_msg(format!("Скрипт: неизвестный слот '{}'.", slot)),
                }
            }
            script::Command::Drink(name) => {
                self.drink_potion(&name);
            }
            script::Command::OpenDoor { x, y } => {
                self.open_door(x, y);
            }
        }
        // Скрипт мог изменить количество предметов/врагов: пересчитываем
        // счётчики HUD, чтобы прогресс-бары не разъезжались.
        self.items_total = self.items_total.max(self.remaining_items());
        self.hostiles_total = self.hostiles_total.max(self.remaining_hostiles());
    }

    /// Создаёт сущность по команде скрипта (с проверками).
    ///
    /// Неверные параметры (неизвестный тайл, координаты вне карты, занятая
    /// клетка) отклоняются с сообщением в журнал.
    fn spawn_entity(&mut self, spec: script::SpawnSpec) {
        // Тайл должен быть объявлен в описании игры.
        let tile_id = match self.def.tiles.iter().position(|t| t.name == spec.tile) {
            Some(i) => i as u16,
            None => {
                self.log_msg(format!("Скрипт: неизвестный тайл '{}'.", spec.tile));
                return;
            }
        };
        // Координаты — внутри карты.
        if spec.x < 0
            || spec.y < 0
            || spec.x as usize >= self.def.width
            || spec.y as usize >= self.def.height
        {
            self.log_msg(format!(
                "Скрипт: координаты ({}, {}) вне карты.",
                spec.x, spec.y
            ));
            return;
        }
        // Клетка должна быть проходимой и свободной.
        if !self.def.map.walkable(&self.def.tiles, spec.x, spec.y) {
            self.log_msg(format!(
                "Скрипт: клетка ({}, {}) непроходима.",
                spec.x, spec.y
            ));
            return;
        }
        if self.creature_at(spec.x, spec.y).is_some() || self.item_at(spec.x, spec.y).is_some() {
            self.log_msg(format!(
                "Скрипт: клетка ({}, {}) занята.",
                spec.x, spec.y
            ));
            return;
        }
        // Новый id — максимум существующих + 1.
        let id = self.def.entities.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        let hp = spec.hp.max(1);
        self.def.entities.push(Entity {
            id,
            tile: tile_id,
            x: spec.x,
            y: spec.y,
            hp,
            max_hp: spec.max_hp.max(hp),
            attack: spec.attack.max(0),
            defense: spec.defense.max(0),
            name: spec.name,
            is_player: false,
            is_item: spec.item,
            heal: 0,
            ai: if spec.hostile { Ai::Hostile } else { Ai::Static },
        });
    }

    /// Индекс живого существа (не предмета) в клетке `(x, y)`, если он есть.
    fn creature_at(&self, x: i32, y: i32) -> Option<usize> {
        self.def.entities.iter().position(|e| {
            e.alive() && !e.is_item && e.x == x && e.y == y
        })
    }

    /// Индекс подбираемого предмета в клетке `(x, y)`, если он есть.
    fn item_at(&self, x: i32, y: i32) -> Option<usize> {
        self.def.entities.iter().position(|e| {
            e.alive() && e.is_item && e.x == x && e.y == y
        })
    }

    /// Сколько предметов ещё не подобрано.
    pub(super) fn remaining_items(&self) -> usize {
        self.def.entities.iter().filter(|e| e.is_item && e.alive()).count()
    }

    /// Сколько враждебных сущностей ещё живо.
    pub(super) fn remaining_hostiles(&self) -> usize {
        self.def
            .entities
            .iter()
            .filter(|e| e.ai == Ai::Hostile && !e.is_player && e.alive())
            .count()
    }

    /// Продвигает мир на один ход согласно входному действию `input`.
    ///
    /// Порядок шага:
    /// 1. Обработать действие игрока (движение/атака/пропуск/выход).
    /// 2. Если игра не закончилась — сходить всем монстрам.
    /// 3. Пересчитать обзор от новой позиции игрока.
    /// 4. Проверить условия победы/поражения.
    /// 5. Увеличить счётчик хода.
    pub fn step(&mut self, input: Input) {
        // Если игра уже завершена — игнорируем все дальнейшие действия.
        if self.over {
            return;
        }
        match input {
            Input::Quit => {
                // Игрок решил выйти — это не победа и не поражение.
                self.over = true;
                self.won = false;
                self.log_msg("Вы покинули подземелье.".into());
                return;
            }
            Input::Wait => {
                // Пропуск хода: мягкий блип и событие скрипта `on_wait`.
                self.sfx.push(Sfx::Wait);
                self.fire_script("on_wait", script::EventArgs::None);
            }
            Input::Up => self.player_move(0, -1),
            Input::Down => self.player_move(0, 1),
            Input::Left => self.player_move(-1, 0),
            Input::Right => self.player_move(1, 0),
            // Подтверждение, «назад» и буквенные хоткеи обрабатываются
            // экранным приложением (меню/диалоги), а не игровой логикой.
            // Важно: такие клавиши НЕ тратят ход — мир не должен шевелиться
            // от случайного нажатия Enter или любой буквы. Сюда же относится
            // служебное изменение размера окна.
            Input::Confirm | Input::Back | Input::Char(_) | Input::Resize => return,
        }
        // Если ход игрока завершил игру (погиб/победил) — монстры не ходят.
        if self.over {
            return;
        }
        // Ход всех враждебных сущностей.
        self.monster_turn();
        // Обзор пересчитывается от актуальной позиции игрока.
        let (px, py) = {
            let p = self.player();
            (p.x, p.y)
        };
        self.update_visibility(px, py);
        // Победа/поражение проверяются после всех действий хода.
        self.check_end();
        self.turn += 1;
        // Событие полного хода (пропускаем, если игра уже закончилась).
        if !self.over {
            self.fire_script("on_turn", script::EventArgs::None);
        }
    }

    /// Пытается сдвинуть игрока на `(dx, dy)`.
    ///
    /// Если на целевой клетке стоит живое существо — игрок бьёт его (bump-to-
    /// attack), вместо перемещения. Если клетка проходима — игрок встаёт на
    /// неё и подбирает лежащий предмет.
    fn player_move(&mut self, dx: i32, dy: i32) {
        let pi = self.player_index();
        let (px, py) = {
            let p = &self.def.entities[pi];
            (p.x, p.y)
        };
        let nx = px + dx;
        let ny = py + dy;

        // Толчок в врага = атака (перемещения не происходит).
        if let Some(ti) = self.creature_at(nx, ny) {
            self.attack(pi, ti);
            return;
        }
        // Запертая дверь: открываем подходящим ключом (или сообщаем, что заперто).
        // Открытие — действие хода: герой остаётся на месте, дверь становится
        // проходимой, войти можно следующий ход.
        if self.door_at(nx, ny).is_some() {
            self.open_door(nx, ny);
            return;
        }
        // Если клетка проходима — перемещаемся и подбираем предмет.
        if self.def.map.walkable(&self.def.tiles, nx, ny) {
            self.player_mut().x = nx;
            self.player_mut().y = ny;
            // Событие движения — до подбора (порядок событий естественный).
            self.fire_script("on_move", script::EventArgs::Move { x: nx, y: ny });
            // Событие входа на клетку: имя тайла под ногами.
            let tile_id = self.def.map.tile_at(nx, ny) as usize;
            let (tile_name, surface) = self.def.tiles.get(tile_id).map_or(
                (String::new(), crate::tile::Surface::Stone),
                |t| (t.name.clone(), t.surface),
            );
            self.fire_script(
                "on_enter_tile",
                script::EventArgs::EnterTile { tile: tile_name, x: nx, y: ny },
            );
            // Подбор уже добавит свой звук; шаг — тихий тик по поверхности.
            if !self.pickup_at(nx, ny) {
                self.sfx.push(match surface {
                    crate::tile::Surface::Soft => Sfx::StepSoft,
                    crate::tile::Surface::Wet => Sfx::StepWet,
                    crate::tile::Surface::Stone => Sfx::Step,
                });
            }
        }
    }

    /// Пытается подобрать предмет в клетке `(x, y)`.
    ///
    /// Подбор «помечает» предмет мёртвым (`hp = 0`), чтобы он исчез с карты
    /// и больше не участвовал в подсчётах. Возвращает `true`, если предмет
    /// действительно был подобран.
    fn pickup_at(&mut self, x: i32, y: i32) -> bool {
        let Some(ii) = self.item_at(x, y) else {
            return false;
        };
        let (name, tile) = {
            let e = &self.def.entities[ii];
            (e.name.clone(), e.tile)
        };
        // Кладём предмет в инвентарь. Если все слоты заняты — предмет остаётся
        // на карте, и подбор не происходит.
        if self.inventory.add(&name, tile, 1) == 0 {
            self.log_msg(format!("Инвентарь полон: «{}» не подобрать.", name));
            return false;
        }
        self.def.entities[ii].hp = 0; // помечаем предмет подобранным
        let total = self.inventory.count_of(&name);
        self.log_msg(format!("Подобрано: «{}» (в инвентаре: {}).", name, total));
        // Рюкзак держим отсортированным: сначала по типу, затем по алфавиту.
        self.sort_inventory();
        self.sfx.push(Sfx::Pickup);
        // Событие подбора: скрипт может отреагировать (наказать игрока и т.п.).
        self.fire_script(
            "on_pickup",
            script::EventArgs::Pickup { item: name, x, y },
        );
        true
    }

    /// Атака: сущность `ai` бьёт сущность `di`.
    ///
    /// Урон считается через [`damage_from`](Entity::damage_from) (атака минус
    /// защита, минимум 1). Если цель погибает, в журнал пишется соответствующее
    /// сообщение (особое — если погиб игрок).
    fn attack(&mut self, ai: usize, di: usize) {
        let dmg = self.def.entities[di].damage_from(self.def.entities[ai].attack);
        self.def.entities[di].hp -= dmg;
        let aname = self.def.entities[ai].name.clone();
        let dname = self.def.entities[di].name.clone();
        let dhp = self.def.entities[di].hp;
        let target_is_player = self.def.entities[di].is_player;
        // Звук попадания: если бьют игрока — тревожный тон, иначе — шлёпок удара.
        self.sfx.push(if target_is_player {
            Sfx::Hurt
        } else {
            Sfx::Attack
        });
        if !self.def.entities[di].alive() {
            // Цель погибла.
            if target_is_player {
                self.log_msg(format!("{} вас убивает. Вы погибли.", aname));
            } else {
                self.log_msg(format!("{} повержен!", dname));
                // Враг мёртв — короткий фанфарный аккорд поверх удара.
                self.sfx.push(Sfx::Kill);
            }
        } else {
            // Цель выжила — показываем нанесённый урон и остаток HP.
            self.log_msg(format!(
                "{} бьёт {} на {} (у {} {} HP)",
                aname, dname, dmg, dname, dhp
            ));
        }
        // События боя: сам удар, затем смерть цели или урон игроку.
        self.fire_script(
            "on_attack",
            script::EventArgs::Attack {
                attacker: aname.clone(),
                target: dname.clone(),
                damage: dmg,
            },
        );
        if !self.def.entities[di].alive() {
            let (vx, vy) = {
                let e = &self.def.entities[di];
                (e.x, e.y)
            };
            self.fire_script(
                "on_kill",
                script::EventArgs::Kill { victim: dname, x: vx, y: vy },
            );
        } else if target_is_player {
            self.fire_script(
                "on_hurt",
                script::EventArgs::Hurt { damage: dmg, attacker: aname },
            );
        }
    }

    /// Свободна ли клетка `(x, y)` для хода монстра.
    ///
    /// Клетка должна быть проходимой и на ней не должно быть других существ.
    fn cell_free_for_monster(&self, x: i32, y: i32) -> bool {
        if !self.def.map.walkable(&self.def.tiles, x, y) {
            return false;
        }
        self.creature_at(x, y).is_none()
    }

    /// Ход всех враждебных сущностей.
    ///
    /// AI ищет путь к игроку **в обход стен**: за ход строится одно поле
    /// расстояний от игрока (обход в ширину), а каждый монстр шагает в соседнюю
    /// клетку, ближайшую к игроку. Благодаря этому враг больше не замирает у
    /// стены, пока игрок не войдет в комнату, а выходит к нему сам.
    ///
    /// Если путь не найден (монстр слишком далеко, обход занят другим врагом
    /// или до игрока нет проходимой дороги), монстр делает прежний жадный шаг.
    fn monster_turn(&mut self) {
        let pi = self.player_index();
        // Собираем индексы всех живых враждебных сущностей (кроме игрока).
        let hostiles: Vec<usize> = (0..self.def.entities.len())
            .filter(|&i| {
                let e = &self.def.entities[i];
                e.alive() && !e.is_player && !e.is_item && e.ai == Ai::Hostile
            })
            .collect();
        if hostiles.is_empty() {
            return;
        }
        // Одно поле погони на весь ход: его переиспользуют все монстры.
        let field = self.chase_field(pi);
        for i in hostiles {
            // Монстр мог погибнуть в этом же ходе (например, от ловушки) —
            // пропускаем его.
            if !self.def.entities[i].alive() {
                continue;
            }
            let (ex, ey) = {
                let e = &self.def.entities[i];
                (e.x, e.y)
            };
            let (px, py) = {
                let e = &self.def.entities[pi];
                (e.x, e.y)
            };
            // Расстояние Манхэттена: |dx| + |dy|.
            // Если монстр уже рядом — бьёт игрока и не двигается.
            if (ex - px).abs() + (ey - py).abs() == 1 {
                self.attack(i, pi);
                continue;
            }
            // Сначала шаг в обход стен, иначе — жадный шаг к игроку.
            if !self.step_along_chase(i, &field) {
                self.step_greedy(i);
            }
        }
    }

    /// Строит поле погони: расстояние от игрока до каждой достижимой клетки.
    ///
    /// Обход в ширину от позиции игрока по **проходимым** клеткам: стены
    /// обходятся, поэтому в поле есть путь и вокруг комнаты. Ограничен
    /// [`CHASE_MAX_DIST`] и [`CHASE_MAX_CELLS`].
    ///
    /// Занятые существами клетки в обходе не учитываются: расчистить место
    /// монстр пробует уже на шаге ([`step_along_chase`](Self::step_along_chase)),
    /// а не на этапе поиска — иначе поле дырало бы от каждого стоящего врага.
    pub(super) fn chase_field(&self, player_index: usize) -> ChaseField {
        let mut field: ChaseField = HashMap::new();
        let (px, py) = {
            let p = &self.def.entities[player_index];
            (p.x, p.y)
        };
        field.insert((px, py), 0);
        let mut frontier = vec![(px, py)];
        let mut dist = 1i32;
        while dist <= CHASE_MAX_DIST && !frontier.is_empty() && field.len() < CHASE_MAX_CELLS {
            let mut next: Vec<(i32, i32)> = Vec::new();
            for &(x, y) in &frontier {
                for &(dx, dy) in &DIRECTIONS {
                    let (nx, ny) = (x + dx, y + dy);
                    if field.contains_key(&(nx, ny)) {
                        continue;
                    }
                    if !self.def.map.walkable(&self.def.tiles, nx, ny) {
                        continue;
                    }
                    field.insert((nx, ny), dist);
                    next.push((nx, ny));
                }
            }
            frontier = next;
            dist += 1;
        }
        field
    }

    /// Шаг монстра по полю погони: в соседнюю клетку, ближайшую к игроку.
    ///
    /// Возвращает `true`, если монстр сдвинулся. `false` — если поля для его
    /// клетки нет (слишком далеко от игрока) или все «улучшающие» соседи заняты.
    fn step_along_chase(&mut self, i: usize, field: &ChaseField) -> bool {
        let (ex, ey) = {
            let e = &self.def.entities[i];
            (e.x, e.y)
        };
        // Вне поля погони монстр игрок «не чувствует» — выходим к жадному шагу.
        let Some(&here) = field.get(&(ex, ey)) else {
            return false;
        };
        if here <= 0 {
            return false;
        }
        // Лучший свободный сосед, чьё расстояние до игрока меньше текущего.
        // Обход в фиксированном порядке: при равных расстояниях побеждает
        // первый найденный (горизонталь).
        let mut best: Option<(i32, i32, i32)> = None;
        for &(dx, dy) in &DIRECTIONS {
            let (nx, ny) = (ex + dx, ey + dy);
            let Some(&d) = field.get(&(nx, ny)) else {
                continue;
            };
            if d >= here || !self.cell_free_for_monster(nx, ny) {
                continue;
            }
            if best.map_or(true, |(_, _, best_d)| d < best_d) {
                best = Some((nx, ny, d));
            }
        }
        match best {
            Some((nx, ny, _)) => {
                self.def.entities[i].x = nx;
                self.def.entities[i].y = ny;
                true
            }
            None => false,
        }
    }

    /// Жадный шаг к игроку — запасной вариант, когда обходной путь не найден.
    ///
    /// Пробуем главную ось (ту, где разрыв больше; при равенстве — горизонталь),
    /// а если она заблокирована — вторую. Раньше монстр при упоре в стену
    /// просто стоял на месте.
    fn step_greedy(&mut self, i: usize) -> bool {
        let (ex, ey) = {
            let e = &self.def.entities[i];
            (e.x, e.y)
        };
        let (px, py) = {
            let e = &self.def.entities[self.player_index()];
            (e.x, e.y)
        };
        let gx: i32 = if px != ex {
            if px > ex { 1 } else { -1 }
        } else {
            0
        };
        let gy: i32 = if py != ey {
            if py > ey { 1 } else { -1 }
        } else {
            0
        };
        // Главная ось — где разрыв больше; при равенстве приоритет у X.
        let (first, second) = if gx.abs() >= gy.abs() {
            ((gx, 0), (0, gy))
        } else {
            ((0, gy), (gx, 0))
        };
        for &(dx, dy) in &[first, second] {
            if dx == 0 && dy == 0 {
                continue;
            }
            let (nx, ny) = (ex + dx, ey + dy);
            if self.cell_free_for_monster(nx, ny) {
                self.def.entities[i].x = nx;
                self.def.entities[i].y = ny;
                return true;
            }
        }
        false
    }

    /// Проверяет условия окончания игры после хода.
    ///
    /// Победа наступает, когда выполнено условие [`victory`](GameDef::victory):
    /// собрано всё золото либо повержены все враги. Поражение — когда игрок
    /// погиб.
    fn check_end(&mut self) {
        if !self.player().alive() {
            // Игрок погиб — поражение.
            self.over = true;
            self.won = false;
            self.sfx.push(Sfx::Defeat);
            self.fire_script("on_end", script::EventArgs::End { won: false });
            return;
        }
        match self.def.victory {
            Victory::CollectAllItems => {
                // Победа, когда не осталось неподобранных предметов.
                if self.remaining_items() == 0 {
                    self.over = true;
                    self.won = true;
                    self.log_msg("Всё золото собрано! Победа!".into());
                    self.sfx.push(Sfx::Victory);
                    self.fire_script("on_end", script::EventArgs::End { won: true });
                }
            }
            Victory::KillAllHostiles => {
                // Победа, когда не осталось живых врагов.
                if self.remaining_hostiles() == 0 {
                    self.over = true;
                    self.won = true;
                    self.log_msg("Все враги повержены! Победа!".into());
                    self.sfx.push(Sfx::Victory);
                    self.fire_script("on_end", script::EventArgs::End { won: true });
                }
            }
        }
    }

}

