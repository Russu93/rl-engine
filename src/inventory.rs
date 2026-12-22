//! Инвентарь игрока: подбираемые предметы с ограниченным числом слотов.
//!
//! Предметы хранятся **стеками по имени**: несколько предметов с одинаковым
//! именем занимают один слот и увеличивают счётчик стека (так золото или
//! зелья не забивают инвентарь поштучно). Число свободных слотов ограничивает
//! [`Inventory::capacity`]; когда все слоты заняты, новый предмет не помещается.
//!
//! Инвентарь — это изменяемое состояние партии (живёт в [`Game`](crate::game::Game)),
//! а не часть статичного описания мира, поэтому в `.rlpack` не сериализуется.

/// Сколько слотов в инвентаре по умолчанию.
///
/// Используется [`Game`](crate::game::Game), если в описании игры не задано иное.
pub const DEFAULT_SLOTS: usize = 10;

/// Один предмет (стек) в инвентаре.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Имя предмета (совпадает с именем сущности на карте).
    pub name: String,
    /// Индекс тайла — для отрисовки иконки предмета.
    pub tile: u16,
    /// Размер стека: сколько предметов этого имени лежит в стеке.
    pub count: u32,
}

/// Инвентарь: набор стеков предметов с ограниченным числом слотов.
#[derive(Clone, Debug)]
pub struct Inventory {
    /// Занятые слоты (по одному стеку на уникальное имя).
    items: Vec<Item>,
    /// Максимальное число занятых слотов.
    capacity: usize,
}

impl Inventory {
    /// Создаёт пустой инвентарь на `capacity` слотов.
    pub fn new(capacity: usize) -> Self {
        Inventory { items: Vec::new(), capacity }
    }

    /// Максимальное число слотов.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Сколько слотов занято (число уникальных стеков).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Пуст ли инвентарь.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Полон ли инвентарь (все слоты заняты).
    pub fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }

    /// Ссылка на все занятые слоты (стеки).
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Сколько всего предметов с таким именем лежит в инвентаре.
    pub fn count_of(&self, name: &str) -> u32 {
        self.items
            .iter()
            .filter(|i| i.name == name)
            .map(|i| i.count)
            .sum()
    }

    /// Есть ли в инвентаре хотя бы один предмет с таким именем.
    pub fn has(&self, name: &str) -> bool {
        self.count_of(name) > 0
    }

    /// Положить `count` предметов `name` (тайл `tile` для отрисовки).
    ///
    /// Если стек с таким именем уже есть — предметы складываются в него и не
    /// занимают новый слот. Иначе нужен свободный слот. Возвращает, сколько
    /// предметов действительно поместилось: `0`, если нужен новый слот, а все
    /// заняты (тогда предмет остаётся на карте).
    pub fn add(&mut self, name: &str, tile: u16, count: u32) -> u32 {
        // Сначала пробуем сложить в существующий стек того же имени.
        if let Some(stack) = self.items.iter_mut().find(|i| i.name == name) {
            stack.count += count;
            return count;
        }
        // Новый стек: нужен свободный слот.
        if self.is_full() {
            return 0;
        }
        self.items.push(Item { name: name.to_string(), tile, count });
        count
    }

    /// Сортирует стеки по ключу, который возвращает `key` для каждого стека.
    ///
    /// Ключ должен поддерживать [`Ord`](std::cmp::Ord) (например, кортеж
    /// `(группа, имя)`). Сортировка устойчивая: предметы с равным ключом
    /// сохраняют относительный порядок.
    pub fn sort_by_key<K: Ord>(&mut self, mut key: impl FnMut(&Item) -> K) {
        self.items.sort_by_key(|i| key(i));
    }

    /// Убрать `count` предметов `name`. Возвращает, сколько убрали (меньше
    /// `count`, если предметов было меньше). Стек, опустевший до нуля,
    /// удаляется и освобождает слот.
    pub fn remove(&mut self, name: &str, count: u32) -> u32 {
        let mut remaining = count;
        let mut idx = 0;
        while idx < self.items.len() && remaining > 0 {
            if self.items[idx].name == name {
                let take = remaining.min(self.items[idx].count);
                self.items[idx].count -= take;
                remaining -= take;
                if self.items[idx].count == 0 {
                    self.items.remove(idx); // стек опустел — освобождаем слот
                    continue;
                }
            }
            idx += 1;
        }
        count - remaining
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_inventory_is_not_full() {
        let inv = Inventory::new(3);
        assert!(inv.is_empty());
        assert!(!inv.is_full());
        assert_eq!(inv.len(), 0);
        assert_eq!(inv.capacity(), 3);
    }

    #[test]
    fn add_new_item_takes_a_slot() {
        let mut inv = Inventory::new(2);
        assert_eq!(inv.add("gold", 4, 1), 1);
        assert_eq!(inv.len(), 1);
        assert_eq!(inv.count_of("gold"), 1);
        assert!(inv.has("gold"));
        assert!(!inv.has("potion"));
    }

    #[test]
    fn same_name_stacks_into_one_slot() {
        let mut inv = Inventory::new(2);
        inv.add("gold", 4, 1);
        inv.add("gold", 4, 5); // стек, не новый слот
        assert_eq!(inv.len(), 1, "одинаковые имена — один стек");
        assert_eq!(inv.count_of("gold"), 6);
    }

    #[test]
    fn full_inventory_rejects_new_names() {
        let mut inv = Inventory::new(2);
        assert_eq!(inv.add("gold", 4, 1), 1);
        assert_eq!(inv.add("potion", 5, 1), 1);
        assert!(inv.is_full());
        // Третье уникальное имя не помещается.
        assert_eq!(inv.add("key", 6, 1), 0);
        assert_eq!(inv.len(), 2);
        // А существующий стек — пополняется даже когда инвентарь полон.
        assert_eq!(inv.add("gold", 4, 3), 3);
        assert_eq!(inv.count_of("gold"), 4);
    }

    #[test]
    fn remove_takes_from_stack_and_drops_empty() {
        let mut inv = Inventory::new(3);
        inv.add("potion", 5, 3);
        assert_eq!(inv.remove("potion", 1), 1);
        assert_eq!(inv.count_of("potion"), 2);
        assert_eq!(inv.remove("potion", 5), 2); // забирает остаток
        assert_eq!(inv.count_of("potion"), 0);
        assert!(inv.is_empty(), "пустой стек должен исчезнуть");
    }

    #[test]
    fn remove_missing_returns_zero() {
        let mut inv = Inventory::new(2);
        inv.add("gold", 4, 2);
        inv.remove("potion", 1);
        assert_eq!(inv.count_of("gold"), 2);
    }

    #[test]
    fn sort_by_key_orders_stacks() {
        // Сортировка по кортежу (группа, имя): лечебное раньше ключевого.
        let mut inv = Inventory::new(4);
        inv.add("gold", 4, 1);
        inv.add("Potion", 5, 1);
        inv.add("Apple", 6, 1);
        inv.sort_by_key(|i| (i.name == "Potion", i.name.clone()));
        let names: Vec<&str> = inv.items().iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["Apple", "gold", "Potion"]);
    }
}