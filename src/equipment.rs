//! Экипировка: надетые предметы дают бонусы к характеристикам героя.
//!
//! Экипируемый предмет описывается в `.rgl` директивой
//! `entity ... item equip slot <слот> [atk N] [def N] [hp N]`. Парсер заводит
//! для него **рецепт** ([`EquipRecipe`]) — метаданные имени предмета: в какой
//! слот он надевается и какие бонусы даёт. Рецепты хранятся в
//! [`GameDef`](crate::game::GameDef) и не зависят от того, лежит предмет на
//! карте или уже подобран в инвентаре.
//!
//! [`Equipment`] — изменяемое состояние партии: какой рецепт надет в каком
//! слоте. Бонусы надетых предметов применяются к характеристикам героя в
//! момент надевания и снимаются при снятии (см.
//! [`Game::equip_item`](crate::game::Game::equip_item) и
//! [`Game::unequip_slot`](crate::game::Game::unequip_slot)).

/// Слот экипировки героя.
///
/// Слотов ровно три и они фиксированы: [`Weapon`](EquipSlot::Weapon),
/// [`Armor`](EquipSlot::Armor), [`Trinket`](EquipSlot::Trinket). В каждый слот
/// одновременно надет только один предмет.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipSlot {
    /// Оружие: обычно даёт бонус к атаке.
    Weapon,
    /// Броня: обычно даёт бонус к защите.
    Armor,
    /// Аксессуар: любой бонус.
    Trinket,
}

impl EquipSlot {
    /// Все слоты в фиксированном порядке (Weapon, Armor, Trinket).
    pub const ALL: [EquipSlot; 3] = [
        EquipSlot::Weapon,
        EquipSlot::Armor,
        EquipSlot::Trinket,
    ];

    /// Индекс слота в массиве [`EquipSlot::ALL`](EquipSlot::ALL).
    pub fn index(self) -> usize {
        match self {
            EquipSlot::Weapon => 0,
            EquipSlot::Armor => 1,
            EquipSlot::Trinket => 2,
        }
    }

    /// Разбирает имя слота из `.rgl` (`weapon`/`armor`/`trinket`, без учёта
    /// регистра). Неизвестное имя — `None`.
    pub fn by_name(s: &str) -> Option<EquipSlot> {
        match s.to_ascii_lowercase().as_str() {
            "weapon" => Some(EquipSlot::Weapon),
            "armor" => Some(EquipSlot::Armor),
            "trinket" => Some(EquipSlot::Trinket),
            _ => None,
        }
    }

    /// Машинное имя слота для `.rgl` (строчными).
    pub fn as_str(self) -> &'static str {
        match self {
            EquipSlot::Weapon => "weapon",
            EquipSlot::Armor => "armor",
            EquipSlot::Trinket => "trinket",
        }
    }

    /// Читаемое имя слота (для журнала и экрана экипировки).
    pub fn title(self) -> &'static str {
        match self {
            EquipSlot::Weapon => "Оружие",
            EquipSlot::Armor => "Броня",
            EquipSlot::Trinket => "Аксессуар",
        }
    }
}

/// Рецепт экипируемого предмета: метаданные имени предмета.
///
/// Создаётся парсером `.rgl` для сущностей с флагом `equip` и хранится в
/// [`GameDef`](crate::game::GameDef). Имя рецепта совпадает с именем предмета
/// (стека в инвентаре), поэтому надеть можно любой предмет с этим именем.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquipRecipe {
    /// Имя предмета (совпадает с именем сущности и стека в инвентаре).
    pub name: String,
    /// Индекс тайла — для отрисовки иконки при возврате в инвентарь.
    pub tile: u16,
    /// Слот, в который предмет надевается.
    pub slot: EquipSlot,
    /// Бонус к атаке при экипировке.
    pub atk_bonus: i32,
    /// Бонус к защите при экипировке.
    pub def_bonus: i32,
    /// Бонус к максимальному здоровью при экипировке.
    pub hp_bonus: i32,
}

/// Экипировка героя: надетый предмет в каждом слоте.
///
/// Хранит копии рецептов надетых предметов. Пустая экипировка — все слоты
/// свободны.
#[derive(Clone, Debug, Default)]
pub struct Equipment {
    /// Надетый рецепт для каждого слота (индекс = [`EquipSlot::index`]).
    worn: [Option<EquipRecipe>; 3],
}

impl Equipment {
    /// Пустая экипировка (все слоты свободны).
    pub fn new() -> Self {
        Equipment { worn: [None, None, None] }
    }

    /// Надетый рецепт в слоте (если слот занят).
    pub fn worn(&self, slot: EquipSlot) -> Option<&EquipRecipe> {
        self.worn[slot.index()].as_ref()
    }

    /// Занят ли слот (надет ли в него предмет).
    pub fn is_worn(&self, slot: EquipSlot) -> bool {
        self.worn[slot.index()].is_some()
    }

    /// Пустая ли экипировка (ни один слот не занят).
    pub fn is_empty(&self) -> bool {
        self.worn.iter().all(|w| w.is_none())
    }

    /// Надеть рецепт в его слот.
    ///
    /// Если слот был занят, прежний предмет возвращается (`Some`), чтобы
    /// вызывающий код мог положить его обратно в инвентарь.
    pub fn equip(&mut self, recipe: EquipRecipe) -> Option<EquipRecipe> {
        std::mem::replace(&mut self.worn[recipe.slot.index()], Some(recipe))
    }

    /// Снять предмет из слота, освобождая его.
    pub fn unequip(&mut self, slot: EquipSlot) -> Option<EquipRecipe> {
        self.worn[slot.index()].take()
    }

    /// Все надетые рецепты (в порядке слотов Weapon → Armor → Trinket).
    pub fn worn_items(&self) -> impl Iterator<Item = &EquipRecipe> {
        self.worn.iter().filter_map(|w| w.as_ref())
    }

    /// Суммарный бонус к атаке от всех надетых предметов.
    pub fn atk_bonus(&self) -> i32 {
        self.worn_items().map(|r| r.atk_bonus).sum()
    }

    /// Суммарный бонус к защите от всех надетых предметов.
    pub fn def_bonus(&self) -> i32 {
        self.worn_items().map(|r| r.def_bonus).sum()
    }

    /// Суммарный бонус к максимальному здоровью от всех надетых предметов.
    pub fn hp_bonus(&self) -> i32 {
        self.worn_items().map(|r| r.hp_bonus).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(name: &str, slot: EquipSlot, atk: i32, def: i32, hp: i32) -> EquipRecipe {
        EquipRecipe {
            name: name.into(),
            tile: 0,
            slot,
            atk_bonus: atk,
            def_bonus: def,
            hp_bonus: hp,
        }
    }

    #[test]
    fn slot_names_round_trip() {
        for slot in EquipSlot::ALL {
            assert_eq!(EquipSlot::by_name(slot.as_str()), Some(slot));
        }
        assert_eq!(EquipSlot::by_name("WEAPON"), Some(EquipSlot::Weapon));
        assert_eq!(EquipSlot::by_name("щит"), None);
    }

    #[test]
    fn fresh_equipment_is_empty() {
        let eq = Equipment::new();
        assert!(eq.is_empty());
        assert!(!eq.is_worn(EquipSlot::Weapon));
        assert_eq!(eq.atk_bonus(), 0);
        assert_eq!(eq.def_bonus(), 0);
        assert_eq!(eq.hp_bonus(), 0);
    }

    #[test]
    fn equip_returns_previous_item() {
        let mut eq = Equipment::new();
        assert_eq!(eq.equip(recipe("Rusty Sword", EquipSlot::Weapon, 2, 0, 0)), None);
        assert!(eq.is_worn(EquipSlot::Weapon));
        // Новый меч в тот же слот — старый возвращается.
        let old = eq.equip(recipe("Bone Sword", EquipSlot::Weapon, 4, 0, 0));
        assert_eq!(old.map(|r| r.name), Some("Rusty Sword".into()));
        assert_eq!(eq.worn(EquipSlot::Weapon).unwrap().name, "Bone Sword");
    }

    #[test]
    fn bonuses_sum_across_slots() {
        let mut eq = Equipment::new();
        eq.equip(recipe("Sword", EquipSlot::Weapon, 3, 0, 0));
        eq.equip(recipe("Mail", EquipSlot::Armor, 0, 2, 5));
        eq.equip(recipe("Ring", EquipSlot::Trinket, 1, 1, 0));
        assert_eq!(eq.atk_bonus(), 4);
        assert_eq!(eq.def_bonus(), 3);
        assert_eq!(eq.hp_bonus(), 5);
        assert_eq!(eq.worn_items().count(), 3);
        assert!(!eq.is_empty());
    }

    #[test]
    fn unequip_frees_slot() {
        let mut eq = Equipment::new();
        eq.equip(recipe("Sword", EquipSlot::Weapon, 3, 0, 0));
        let taken = eq.unequip(EquipSlot::Weapon);
        assert_eq!(taken.map(|r| r.name), Some("Sword".into()));
        assert!(!eq.is_worn(EquipSlot::Weapon));
        assert!(eq.is_empty());
        // Повторное снятие пустого слота — ничего.
        assert!(eq.unequip(EquipSlot::Weapon).is_none());
    }
}
