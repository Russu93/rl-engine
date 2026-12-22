//! Свитки-заклинания: одноразовые предметы с магическим эффектом.
//!
//! Свиток — это подбираемый предмет (`item`), у которого флагом
//! `scroll <эффект> [N]` в `.rgl` указан эффект при использовании. Эффект
//! привязан к **имени** предмета: подойдёт любой свиток с этим именем из
//! инвентаря. При использовании свиток расходуется (одна штука из стека).
//!
//! Эффекты ([`ScrollEffect`]):
//!
//!   * [`Heal`](ScrollEffect::Heal) — «лечащий» свиток: восстанавливает HP
//!     (как зелье, но расходуется всегда, даже на полном здоровье);
//!   * [`Fireball`](ScrollEffect::Fireball) — «огненный шар»: урон всем
//!     врагам в радиусе взрыва от героя (минимум 1 урона каждому);
//!   * [`Teleport`](ScrollEffect::Teleport) — «телепорт»: герой переносится
//!     в случайную свободную проходимую клетку карты.

/// Эффект свитка-заклинания.
///
/// Числовой параметр `N` у флага `scroll` в `.rgl` задаёт силу эффекта:
/// для [`Heal`](ScrollEffect::Heal) — сколько HP восстанавливается, для
/// [`Fireball`](ScrollEffect::Fireball) — радиус взрыва в клетках.
/// [`Teleport`](ScrollEffect::Teleport) параметра не требует.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollEffect {
    /// Восстановить `power` HP героя (даже на полном здоровье).
    Heal { power: i32 },
    /// Урон всем врагам в радиусе `power` клеток от героя (минимум 1 урона).
    Fireball { power: i32 },
    /// Перенести героя в случайную свободную проходимую клетку.
    Teleport,
}

impl ScrollEffect {
    /// Разбирает эффект из аргумента флага `scroll <имя> [N]` в `.rgl`.
    ///
    /// `power` — обязательный параметр для `heal` и `fireball`, не нужен для
    /// `teleport`. Неизвестное имя эффекта — `None`.
    pub fn by_name(name: &str, power: Option<i32>) -> Option<ScrollEffect> {
        match name.to_ascii_lowercase().as_str() {
            "heal" => Some(ScrollEffect::Heal { power: power? }),
            "fireball" => Some(ScrollEffect::Fireball { power: power? }),
            "teleport" => Some(ScrollEffect::Teleport),
            _ => None,
        }
    }

    /// Короткое описание эффекта для журналов и экранов интерфейса.
    ///
    /// Примеры: «лечение +5 HP», «огненный шар (радиус 2)», «телепорт».
    pub fn description(&self) -> String {
        match self {
            ScrollEffect::Heal { power } => format!("лечение +{} HP", power),
            ScrollEffect::Fireball { power } => format!("огненный шар (радиус {})", power),
            ScrollEffect::Teleport => "телепорт".to_string(),
        }
    }
}

/// Свиток-заклинание в описании игры: имя предмета и его эффект.
///
/// Свиток привязан к **имени** предмета (как ключ — к замку): используется
/// любой предмет с этим именем из инвентаря.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScrollDef {
    /// Имя предмета-свитка (например, `FireScroll`) — по нему свиток ищется
    /// в инвентаре.
    pub name: String,
    /// Эффект, срабатывающий при использовании.
    pub effect: ScrollEffect,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_name_parses_effects() {
        // heal и fireball требуют параметр, teleport — нет.
        assert_eq!(
            ScrollEffect::by_name("heal", Some(5)),
            Some(ScrollEffect::Heal { power: 5 })
        );
        assert_eq!(
            ScrollEffect::by_name("FIREBALL", Some(2)),
            Some(ScrollEffect::Fireball { power: 2 })
        );
        assert_eq!(ScrollEffect::by_name("teleport", None), Some(ScrollEffect::Teleport));
        // Без параметра heal/fireball не разбираются; неизвестное имя — None.
        assert_eq!(ScrollEffect::by_name("heal", None), None);
        assert_eq!(ScrollEffect::by_name("fireball", None), None);
        assert_eq!(ScrollEffect::by_name("lightning", Some(3)), None);
    }

    #[test]
    fn descriptions_are_human_readable() {
        assert_eq!(ScrollEffect::Heal { power: 5 }.description(), "лечение +5 HP");
        assert_eq!(
            ScrollEffect::Fireball { power: 2 }.description(),
            "огненный шар (радиус 2)"
        );
        assert_eq!(ScrollEffect::Teleport.description(), "телепорт");
    }
}