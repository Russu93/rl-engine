//! Экранное приложение: главное меню, пауза, справка, финальные диалоги
//! и запуск игры в терминале ([`run`] / [`run_from_pack`]).
//!
//! Слой переводит ввод клавиш в события состояния игры (модуль `state`)
//! и рисует кадры через [`ui`](crate::ui) виджеты.

use super::state::{Game, GameDef, HUD_H, MIN_SCREEN_W};
use crate::equipment::EquipSlot;
use crate::pack;
use crate::sound::{self, Sfx};
use crate::term::{self, Input, ScreenBuffer, Terminal};
use crate::ui::{self, Align, Dialog, DialogResult, FrameStyle, Label, Menu, MenuResult, Rect, Size};

// ============================================================================
//  Экранное приложение: главное меню, пауза, справка, финальные диалоги
// ============================================================================

/// Куда вернуться из экрана справки по нажатию «Назад».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HelpBack {
    MainMenu,
    Paused,
}

/// Действие экрана экипировки: привязано к пункту меню по индексу.
#[derive(Clone, Debug)]
pub(super) enum EquipAction {
    /// Снять предмет из слота.
    Unequip(EquipSlot),
    /// Надеть предмет из инвентаря по имени.
    Equip(String),
    /// Закрыть экран и вернуться к партии.
    Close,
}

/// Действие экрана зелий: привязано к пункту меню по индексу.
#[derive(Clone, Debug)]
pub(super) enum PotionAction {
    /// Выпить лечебный предмет с таким именем.
    Drink(String),
    /// Закрыть экран и вернуться к партии.
    Close,
}

/// Действие экрана выброса: привязано к пункту меню по индексу.
#[derive(Clone, Debug)]
pub(super) enum DropAction {
    /// Выбросить весь стек предмета с таким именем.
    Drop(String),
    /// Закрыть экран и вернуться к партии.
    Close,
}

/// Действие экрана инвентаря: привязано к пункту меню по индексу.
///
/// Выброс стека — не действие меню, а клавиша `X` на выбранном предмете
/// (см. обработку [`Screen::Inventory`](Screen)).
#[derive(Clone, Debug)]
pub(super) enum InvAction {
    /// Выполнить с предметом основное действие по его типу: надеть (экипируемый),
    /// выпить (лечебный) или осмотреть (прочий предмет).
    Use(String),
    /// Закрыть экран и вернуться к партии.
    Close,
}

/// Текущий экран приложения, запущенного через [`run`].
pub(super) enum Screen {
    /// Главное меню: новая игра / управление / выход.
    MainMenu(Menu),
    /// Экран справки по управлению.
    Help {
        back: HelpBack,
        dialog: Dialog,
    },
    /// Идёт партия.
    Playing,
    /// Пауза поверх партии.
    Paused(Menu),
    /// Экран экипировки поверх партии (открывается по `E`).
    Equipment {
        menu: Menu,
        actions: Vec<EquipAction>,
    },
    /// Экран зелий поверх партии (открывается по `P`).
    Potions {
        menu: Menu,
        actions: Vec<PotionAction>,
    },
    /// Экран выброса предмета поверх партии (открывается по `D`).
    Drop {
        menu: Menu,
        actions: Vec<DropAction>,
    },
    /// Экран инвентаря поверх партии (открывается по `I`): список всех стеков
    /// с описанием и действиями — надеть, выпить, осмотреть, выбросить.
    Inventory {
        menu: Menu,
        actions: Vec<InvAction>,
    },
    /// Экран характеристик героя (открывается по `C`).
    Stats(Dialog),
    /// Игра завершена: победа или поражение.
    GameOver(Dialog),
}

/// Что делать игровому циклу после обработки ввода.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flow {
    Continue,
    Exit,
}

/// Главное меню игры.
pub(super) fn main_menu() -> Menu {
    Menu::new("Главное меню")
        .items(["Новая игра", "Управление", "Выход"])
        .hint("↑↓ — выбор   Enter — ок   Esc — выход")
}

/// Меню паузы, открывается по `Esc`/`q` во время партии.
fn pause_menu() -> Menu {
    Menu::new("Пауза")
        .items([
            "Продолжить".to_string(),
            "Начать заново".to_string(),
            "Управление".to_string(),
            "Выход в меню".to_string(),
            format!(
                "Громкость интерфейса: {}%  (←→)",
                (sound::ui_volume() * 100.0).round() as u32
            ),
            format!(
                "Громкость музыки: {}%  (←→)",
                (sound::music_volume() * 100.0).round() as u32
            ),
        ])
        .hint("↑↓ — выбор   ←→ — громкость   Enter — ок   Esc — продолжить")
}

/// Индексы пунктов громкости в меню паузы (после «Выход в меню»).
const PAUSE_UI_VOLUME: usize = 4;
const PAUSE_MUSIC_VOLUME: usize = 5;

/// Шаг изменения громкости в меню паузы (5%).
const VOLUME_STEP: f32 = 0.05;

/// Собирает экран экипировки: меню действий и параллельный список действий.
///
/// Порядок пунктов: сначала снятие надетых предметов (в порядке слотов), затем
/// надевание экипируемых предметов из инвентаря, в конце — «Закрыть». Индекс
/// пункта в меню соответствует индексу в [`EquipAction`].
fn equipment_screen(game: &Game) -> (Menu, Vec<EquipAction>) {
    let mut actions: Vec<EquipAction> = Vec::new();
    let mut labels: Vec<String> = Vec::new();

    // Снятие надетого (в фиксированном порядке слотов).
    for slot in EquipSlot::ALL {
        if let Some(r) = game.equipment().worn(slot) {
            actions.push(EquipAction::Unequip(slot));
            labels.push(format!("Снять: {} [{}]", r.name, slot.title()));
        }
    }
    // Надевание экипируемых предметов, лежащих в инвентаре.
    for item in game.inventory().items() {
        if let Some(recipe) = game.equip_recipe(&item.name) {
            actions.push(EquipAction::Equip(item.name.clone()));
            labels.push(format!(
                "Надеть: {} (+{} атк, +{} защ, +{} HP)",
                item.name, recipe.atk_bonus, recipe.def_bonus, recipe.hp_bonus
            ));
        }
    }
    // Закрытие экрана.
    actions.push(EquipAction::Close);
    labels.push("Закрыть".into());

    let hint = equip_compare_hint(game, actions.first());
    let menu = Menu::new("Экипировка")
        .items(labels)
        .hint(hint);
    (menu, actions)
}

/// Подсказка экрана экипировки: для выбранного действия показывает изменение
/// характеристик «до → после» (атака, защита, максимум HP).
///
/// Для `Close` или пустого списка — обычная навигационная подсказка.
fn equip_compare_hint(game: &Game, action: Option<&EquipAction>) -> String {
    const NAV: &str = "↑↓ — выбор   Enter — ок   Esc — назад";
    let p = game.player();
    let (atk, def, hp) = (p.attack, p.defense, p.max_hp);
    match action {
        Some(EquipAction::Equip(name)) => {
            let Some(recipe) = game.equip_recipe(name) else {
                return NAV.into();
            };
            // При замене в слоте старый предмет снимается: вычитаем его бонусы.
            let (mut old_atk, mut old_def, mut old_hp) = (0, 0, 0);
            if let Some(old) = game.equipment().worn(recipe.slot) {
                old_atk = old.atk_bonus;
                old_def = old.def_bonus;
                old_hp = old.hp_bonus;
            }
            format!(
                "Надеть {}: атк {}→{}, защ {}→{}, HP {}→{}",
                name,
                atk,
                atk - old_atk + recipe.atk_bonus,
                def,
                def - old_def + recipe.def_bonus,
                hp,
                hp - old_hp + recipe.hp_bonus
            )
        }
        Some(EquipAction::Unequip(slot)) => {
            let Some(r) = game.equipment().worn(*slot) else {
                return NAV.into();
            };
            format!(
                "Снять {}: атк {}→{}, защ {}→{}, HP {}→{}",
                r.name,
                atk,
                atk - r.atk_bonus,
                def,
                def - r.def_bonus,
                hp,
                hp - r.hp_bonus
            )
        }
        _ => NAV.into(),
    }
}

/// Есть ли на экране экипировки с чем interact'иться: надетый предмет или
/// экипируемый предмет в инвентаре. Если нет — открывать экран незачем.
fn has_equipment_options(game: &Game) -> bool {
    !game.equipment().is_empty()
        || game
            .inventory()
            .items()
            .iter()
            .any(|i| game.equip_recipe(&i.name).is_some())
}

/// Собирает экран зелий: меню лечебных стеков из инвентаря.
///
/// Каждый пункт — один лечебный стек: «Выпить: Potion (+5 HP) ×2». В конце —
/// «Закрыть». Индекс пункта в меню соответствует индексу в [`PotionAction`].
fn potion_screen(game: &Game) -> (Menu, Vec<PotionAction>) {
    let mut actions: Vec<PotionAction> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for (name, heal, count) in game.healable_stacks() {
        actions.push(PotionAction::Drink(name.clone()));
        labels.push(format!("Выпить: {} (+{} HP) ×{}", name, heal, count));
    }
    actions.push(PotionAction::Close);
    labels.push("Закрыть".into());

    let menu = Menu::new("Зелья")
        .items(labels)
        .hint("↑↓ — выбор   Enter — выпить   Esc — назад");
    (menu, actions)
}

/// Короткое описание предмета для экрана инвентаря.
///
/// Порядок проверки повторяет приоритет [`InvAction::Use`]: лечебный предмет —
/// «лечебное, +N HP», экипируемый — «<слот>, атк/защ/HP», ключ — «ключ: замок»,
/// прочий — «предмет».
fn item_summary(game: &Game, name: &str) -> String {
    if let Some(heal) = game.healable_stacks().into_iter().find(|(n, _, _)| n == name) {
        return format!("лечебное, +{} HP", heal.1);
    }
    if let Some(effect) = game.scroll_effect(name) {
        return format!("свиток: {}", effect.description());
    }
    if let Some(recipe) = game.equip_recipe(name) {
        let mut parts = Vec::new();
        if recipe.atk_bonus != 0 {
            parts.push(format!("атк +{}", recipe.atk_bonus));
        }
        if recipe.def_bonus != 0 {
            parts.push(format!("защ +{}", recipe.def_bonus));
        }
        if recipe.hp_bonus != 0 {
            parts.push(format!("HP +{}", recipe.hp_bonus));
        }
        let bonuses = if parts.is_empty() {
            "без бонусов".to_string()
        } else {
            parts.join(", ")
        };
        return format!("{}, {}", recipe.slot.title(), bonuses);
    }
    if let Some(lock) = game.key_lock(name) {
        return format!("ключ: замок '{}'", lock);
    }
    "предмет".to_string()
}

/// Быстрые слоты: клавиши `1..9` используют предмет из рюкзака по его позиции.
///
/// Номер слота — индекс стека в инвентаре (порядок задаёт авто-сортировка:
/// лечебное → ключи → экипировка → прочее, внутри группы — алфавит). Действие
/// то же, что `Enter` на экране инвентаря ([`use_item`]); пустой слот — только
/// запись в журнал. Ход не тратится.
fn use_quick_slot(game: &mut Game, slot: usize) {
    // Имя стека копируется до мутации: дальше game нужен как &mut.
    let Some(name) = game.inventory().items().get(slot.saturating_sub(1)).map(|i| i.name.clone()) else {
        game.say(format!("Быстрый слот {} пуст.", slot));
        return;
    };
    game.say(format!("Быстрый слот {}: {}.", slot, name));
    use_item(game, &name);
}

/// Выполняет с предметом основное действие по его типу (экран инвентаря).
///
/// Лечебный предмет пьётся, экипируемый — надевается, прочий — осматривается
/// (краткое описание уходит в журнал партии). Ход не тратится.
fn use_item(game: &mut Game, name: &str) {
    if game.heal_amount(name) > 0 {
        game.drink_potion(name);
        return;
    }
    if game.scroll_effect(name).is_some() {
        game.use_scroll(name);
        return;
    }
    if game.equip_recipe(name).is_some() {
        game.equip_item(name);
        return;
    }
    // Прочий предмет (ключ, золото, прочее) — осмотреть.
    let count = game.inventory().count_of(name);
    game.say(format!(
        "«{}» ×{} — {}. Осмотреть больше нечего.",
        name,
        count,
        item_summary(game, name)
    ));
}

/// Собирает экран инвентаря: меню всех стеков с описанием и действия.
///
/// Каждый пункт — один стек: «Potion ×2 — лечебное, +5 HP». В конце —
/// «Закрыть». Индекс пункта в меню соответствует индексу в [`InvAction`].
fn inventory_screen(game: &Game) -> (Menu, Vec<InvAction>) {
    let mut actions: Vec<InvAction> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for item in game.inventory().items() {
        actions.push(InvAction::Use(item.name.clone()));
        labels.push(format!(
            "{} ×{} — {}",
            item.name,
            item.count,
            item_summary(game, &item.name)
        ));
    }
    actions.push(InvAction::Close);
    labels.push("Закрыть".into());

    let menu = Menu::new("Инвентарь")
        .items(labels)
        .hint("↑↓ — выбор   Enter — использовать   X — выбросить   Esc — назад");
    (menu, actions)
}

/// Собирает экран выброса: меню всех стеков инвентаря.
///
/// Каждый пункт — один стек: «Выбросить: Potion ×2». В конце — «Закрыть».
/// Индекс пункта в меню соответствует индексу в [`DropAction`].
fn drop_screen(game: &Game) -> (Menu, Vec<DropAction>) {
    let mut actions: Vec<DropAction> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for item in game.inventory().items() {
        actions.push(DropAction::Drop(item.name.clone()));
        labels.push(format!("Выбросить: {} ×{}", item.name, item.count));
    }
    actions.push(DropAction::Close);
    labels.push("Закрыть".into());

    let menu = Menu::new("Выброс")
        .items(labels)
        .hint("↑↓ — выбор   Enter — выбросить   Esc — назад");
    (menu, actions)
}

/// Диалог характеристик героя: HP, атака, защита и бонусы экипировки.
///
/// Показывает итоговые значения и разбивку «база + экипировка», а также что
/// надето в каждом слоте.
fn stats_dialog(game: &Game) -> Dialog {
    let p = game.player();
    let eq = game.equipment();
    let atk_bonus = eq.atk_bonus();
    let def_bonus = eq.def_bonus();
    let hp_bonus = eq.hp_bonus();

    let mut dialog = Dialog::new("Характеристики")
        .line(format!("Герой: {}", p.name))
        .line(format!(
            "HP: {}/{} (база {} + {} экип.)",
            p.hp,
            p.max_hp,
            p.max_hp - hp_bonus,
            hp_bonus
        ))
        .line(format!(
            "Атака: {} ({} + {})",
            p.attack,
            p.attack - atk_bonus,
            atk_bonus
        ))
        .line(format!(
            "Защита: {} ({} + {})",
            p.defense,
            p.defense - def_bonus,
            def_bonus
        ))
        .line("Экипировка:");
    for slot in EquipSlot::ALL {
        let line = match eq.worn(slot) {
            Some(r) => format!(
                "  {}: {} (+{} атк, +{} защ, +{} HP)",
                slot.title(),
                r.name,
                r.atk_bonus,
                r.def_bonus,
                r.hp_bonus
            ),
            None => format!("  {}: пусто", slot.title()),
        };
        dialog = dialog.line(line);
    }
    dialog.button("Закрыть")
}

/// Диалог справки по управлению.
fn help_dialog() -> Dialog {
    Dialog::new("Управление")
        .line("Стрелки или h j k l — движение и атака")
        .line("  (толчок в монстра = удар)")
        .line(". или 5 — пропустить ход")
        .line("Esc или q — пауза / меню")
        .line("E — экипировка (надеть/снять предметы)")
        .line("P — зелья (выпить лечебный предмет)")
        .line("D — выбросить предмет из инвентаря")
        .line("C — характеристики героя и экипировки")
        .line("I — инвентарь: осмотреть, надеть, выпить, свиток, выбросить")
        .line("1..9 — быстрые слоты: использовать предмет сразу")
        .line("Enter или пробел — подтвердить выбор")
        .line("1..9 — быстрый выбор пункта меню")
        .line("M — включить/выключить звук")
        .line("- или + — громкость эффектов")
        .line("←→ в паузе — громкость интерфейса и музыки")
        .line("↑↓ в этом окне — прокрутка текста")
        .line("Скрипт: on_start, on_turn, on_move, on_key,")
        .line("  on_pickup, on_attack, on_kill, on_hurt,")
        .line("  on_enter_tile, on_wait, on_despawn, on_end,")
        .line("  on_open_door, on_equip, on_drink, on_drop")
        .button("Назад")
}

/// Диалог окончания партии: победа или поражение.
fn game_over_dialog(game: &Game) -> Dialog {
    if game.won {
        Dialog::new("Победа!")
            .line("Подземелье покорено!")
            .line(format!("Ходов: {}", game.turn))
            .button("Сыграть ещё")
            .button("В меню")
    } else {
        Dialog::new("Поражение")
            .line("Вы пали в бою...")
            .line(format!("Ходов: {}", game.turn))
            .button("Сыграть ещё")
            .button("В меню")
    }
}

/// Звук навигации по меню: сравнение выбранного пункта до и после ввода.
///
/// Перемещение — короткий тик, выбор/отмена — подтверждающий блип.
fn menu_feedback(before: usize, after: usize, result: &MenuResult) {
    match result {
        MenuResult::Selected(_) => sound::play(Sfx::MenuSelect),
        MenuResult::Cancelled => sound::play(Sfx::MenuMove),
        MenuResult::None => {
            if before != after {
                sound::play(Sfx::MenuMove);
            }
        }
    }
}

/// Звук навигации по диалогу: сравнение выбранной кнопки до и после ввода.
fn dialog_feedback(before: usize, after: usize, result: &DialogResult) {
    match result {
        DialogResult::Button(_) => sound::play(Sfx::MenuSelect),
        DialogResult::Cancelled => sound::play(Sfx::MenuMove),
        DialogResult::None => {
            if before != after {
                sound::play(Sfx::MenuMove);
            }
        }
    }
}

/// Обрабатывает один ввод в текущем экране и переключает экраны.
///
/// Вынесено отдельно от [`run`], чтобы всю навигацию по меню можно было
/// тестировать headless, без настоящего терминала.
///
/// `original` — чистое описание игры для перезапуска партии: [`Game`] при
/// игре мутирует свою копию (`def`), поэтому «Начать заново» строит новый
/// [`Game::new`] из исходного описания.
///
/// Размер экрана считается запасным ([`menu_screen_size`]); для отрисовки в
/// реальном терминале используйте [`advance_with_size`](advance_with_size).
#[cfg(test)]
pub(super) fn advance(game: &mut Game, original: &GameDef, screen: &mut Screen, input: Input) -> Flow {
    advance_with_size(game, original, screen, input, None)
}

/// Тот же [`advance`], но с известным размером терминала `(cols, rows)`.
///
/// Размер влияет на высоту диалога справки (сколько строк текста видно и
/// значит, на предел прокрутки). `None` — размер неизвестен, берётся запасной.
pub(super) fn advance_with_size(
    game: &mut Game,
    original: &GameDef,
    screen: &mut Screen,
    input: Input,
    term: Option<(usize, usize)>,
) -> Flow {
    let screen_h = menu_screen_size_with(term, &game.def).1;
    match screen {
        // --- Главное меню ---
        Screen::MainMenu(menu) => {
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            match result {
                // Новая игра.
                MenuResult::Selected(0) => {
                    *game = Game::new(original.clone());
                    *screen = Screen::Playing;
                }
                // Управление.
                MenuResult::Selected(1) => {
                    *screen = Screen::Help {
                        back: HelpBack::MainMenu,
                        dialog: help_dialog(),
                    };
                }
                // «Выход» или Esc — закрыть приложение.
                MenuResult::Selected(_) | MenuResult::Cancelled => return Flow::Exit,
                MenuResult::None => {}
            }
        }

        // --- Справка ---
        Screen::Help { back, dialog } => {
            // ↑↓ — прокрутка текста справки: кнопка здесь одна, поэтому
            // вертикальные клавиши отданы прокрутке, а не выбору кнопки.
            let view_rows = help_view_rows(dialog, screen_h);
            match input {
                Input::Up => {
                    dialog.scroll_by(-1, view_rows);
                    return Flow::Continue;
                }
                Input::Down => {
                    dialog.scroll_by(1, view_rows);
                    return Flow::Continue;
                }
                _ => {}
            }
            let before = dialog.selected;
            let result = dialog.handle_input(input);
            dialog_feedback(before, dialog.selected, &result);
            match result {
                DialogResult::Button(_) | DialogResult::Cancelled => {
                    *screen = match *back {
                        HelpBack::MainMenu => Screen::MainMenu(main_menu()),
                        HelpBack::Paused => Screen::Paused(pause_menu()),
                    };
                }
                DialogResult::None => {}
            }
        }

        // --- Игра ---
        Screen::Playing => {
            // Хук скрипта: `on_key` видит все клавиши, в том числе не
            // тратящие ход (буквы, Enter, Esc) — до остальной обработки.
            game.on_key(input);
            // M — переключение звука на лету.
            if let Input::Char('m' | 'M' | 'ь' | 'Ь') = input {
                let on = sound::toggle();
                game.say(if on { "Звук включён." } else { "Звук выключен." });
                if on {
                    sound::play(Sfx::MenuSelect);
                }
            } else if let Input::Char('-' | '_') = input {
                // Громкость эффектов вниз (шаг 5%).
                let v = sound::set_volume(sound::volume() - 0.05);
                game.say(format!("Громкость эффектов: {}%.", (v * 100.0).round() as u32));
            } else if let Input::Char('+' | '=' | ';') = input {
                // Громкость эффектов вверх (шаг 5%).
                let v = sound::set_volume(sound::volume() + 0.05);
                game.say(format!("Громкость эффектов: {}%.", (v * 100.0).round() as u32));
            } else if matches!(input, Input::Char('e' | 'E' | 'у' | 'У')) {
                // E — экран экипировки: надеть/снять предметы. Открывается,
                // только если есть что надевать или уже что-то надето.
                if has_equipment_options(game) {
                    let (menu, actions) = equipment_screen(game);
                    *screen = Screen::Equipment { menu, actions };
                }
            } else if matches!(input, Input::Char('p' | 'P' | 'з' | 'З')) {
                // P — экран зелий: выпить лечебный предмет из инвентаря.
                // Открывается, только если в инвентаре есть что пить.
                if !game.healable_stacks().is_empty() {
                    let (menu, actions) = potion_screen(game);
                    *screen = Screen::Potions { menu, actions };
                }
            } else if matches!(input, Input::Char('d' | 'D' | 'в' | 'В')) {
                // D — экран выброса: выбросить предмет из инвентаря.
                // Открывается, только если инвентарь не пуст.
                if !game.inventory().is_empty() {
                    let (menu, actions) = drop_screen(game);
                    *screen = Screen::Drop { menu, actions };
                }
            } else if matches!(input, Input::Char('c' | 'C' | 'с' | 'С')) {
                // C — экран характеристик: HP, атака, защита и экипировка.
                *screen = Screen::Stats(stats_dialog(game));
            } else if matches!(input, Input::Char('i' | 'I' | 'ш' | 'Ш')) {
                // I — экран инвентаря: список всех стеков с действиями.
                // Открывается, только если инвентарь не пуст.
                if !game.inventory().is_empty() {
                    let (menu, actions) = inventory_screen(game);
                    *screen = Screen::Inventory { menu, actions };
                }
            } else if let Input::Char(c) = input {
                // 1..9 — быстрые слоты: использовать предмет из рюкзака,
                // не открывая экран инвентаря. Номер слота — позиция стека
                // в инвентаре (порядок уже аккуратный: авто-сортировка).
                if let Some(n) = c.to_digit(10) {
                    use_quick_slot(game, n as usize);
                } else {
                    game.step(input);
                    for sfx in game.drain_sfx() {
                        sound::play(sfx);
                    }
                    if game.over {
                        *screen = Screen::GameOver(game_over_dialog(game));
                    }
                }
            } else if matches!(input, Input::Back | Input::Quit) {
                // Esc/q во время партии открывают паузу, а не выходят сразу.
                *screen = Screen::Paused(pause_menu());
            } else {
                game.step(input);
                // Озвучиваем события шага: шаги, удары, подбор, финал.
                for sfx in game.drain_sfx() {
                    sound::play(sfx);
                }
                if game.over {
                    *screen = Screen::GameOver(game_over_dialog(game));
                }
            }
        }

        // --- Пауза ---
        Screen::Paused(menu) => {
            // ←/→ на пунктах громкости — менять её шагом 5%, не выходя
            // из паузы: меню пересобирается с новым значением.
            if matches!(input, Input::Left | Input::Right) && menu.selected >= PAUSE_UI_VOLUME {
                let delta = if matches!(input, Input::Right) {
                    VOLUME_STEP
                } else {
                    -VOLUME_STEP
                };
                if menu.selected == PAUSE_UI_VOLUME {
                    sound::set_ui_volume(sound::ui_volume() + delta);
                } else {
                    sound::set_music_volume(sound::music_volume() + delta);
                }
                let selected = menu.selected;
                *menu = pause_menu();
                menu.selected = selected;
                sound::play(Sfx::MenuMove);
                return Flow::Continue;
            }
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            match result {
                MenuResult::Selected(0) | MenuResult::Cancelled => *screen = Screen::Playing,
                MenuResult::Selected(1) => {
                    *game = Game::new(original.clone());
                    *screen = Screen::Playing;
                }
                MenuResult::Selected(2) => {
                    *screen = Screen::Help {
                        back: HelpBack::Paused,
                        dialog: help_dialog(),
                    };
                }
                // Пункты громкости настраиваются ←/→; Enter по ним — ничего.
                MenuResult::Selected(PAUSE_UI_VOLUME | PAUSE_MUSIC_VOLUME) => {}
                MenuResult::Selected(_) => *screen = Screen::MainMenu(main_menu()),
                MenuResult::None => {}
            }
        }

        // --- Экипировка ---
        Screen::Equipment { menu, actions } => {
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            // Выбор переместился — обновляем сравнение «до → после» под меню.
            if before != menu.selected {
                menu.hint = Some(equip_compare_hint(game, actions.get(menu.selected)));
            }
            match result {
                MenuResult::Selected(i) => {
                    // Копируем действие, чтобы освободить заимствование списка
                    // и поменять состояние игры, не задевая экран.
                    let action = actions.get(i).cloned();
                    match action {
                        Some(EquipAction::Unequip(slot)) => {
                            game.unequip_slot(slot);
                            let (m, a) = equipment_screen(game);
                            *screen = Screen::Equipment { menu: m, actions: a };
                        }
                        Some(EquipAction::Equip(name)) => {
                            game.equip_item(&name);
                            let (m, a) = equipment_screen(game);
                            *screen = Screen::Equipment { menu: m, actions: a };
                        }
                        // «Закрыть» или unexpected — вернуться к партии.
                        _ => *screen = Screen::Playing,
                    }
                }
                MenuResult::Cancelled => *screen = Screen::Playing,
                MenuResult::None => {}
            }
        }

        // --- Зелья ---
        Screen::Potions { menu, actions } => {
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            match result {
                MenuResult::Selected(i) => {
                    let action = actions.get(i).cloned();
                    match action {
                        Some(PotionAction::Drink(name)) => {
                            game.drink_potion(&name);
                            // Звук выпитого зелья (или отказа) — из очереди игры.
                            for sfx in game.drain_sfx() {
                                sound::play(sfx);
                            }
                            if game.healable_stacks().is_empty() {
                                // Больше нечего пить — закрываем экран.
                                *screen = Screen::Playing;
                            } else {
                                let (m, a) = potion_screen(game);
                                *screen = Screen::Potions { menu: m, actions: a };
                            }
                        }
                        // «Закрыть» или unexpected — вернуться к партии.
                        _ => *screen = Screen::Playing,
                    }
                }
                MenuResult::Cancelled => *screen = Screen::Playing,
                MenuResult::None => {}
            }
        }

        // --- Выброс ---
        Screen::Drop { menu, actions } => {
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            match result {
                MenuResult::Selected(i) => {
                    let action = actions.get(i).cloned();
                    match action {
                        Some(DropAction::Drop(name)) => {
                            // Выбрасываем весь стек предмета.
                            let count = game.inventory().count_of(&name);
                            game.drop_item(&name, count);
                            // Предмета больше нет — закрываем экран.
                            if game.inventory().is_empty() {
                                *screen = Screen::Playing;
                            } else {
                                let (m, a) = drop_screen(game);
                                *screen = Screen::Drop { menu: m, actions: a };
                            }
                        }
                        // «Закрыть» или unexpected — вернуться к партии.
                        _ => *screen = Screen::Playing,
                    }
                }
                MenuResult::Cancelled => *screen = Screen::Playing,
                MenuResult::None => {}
            }
        }

        // --- Инвентарь ---
        Screen::Inventory { menu, actions } => {
            // X на любом пункте стека — выбросить этот стек, не выходя
            // из экрана: инвентарь пересобирается со списком остатков.
            if matches!(input, Input::Char('x' | 'X' | 'ч' | 'Ч')) {
                let name = actions
                    .get(menu.selected)
                    .and_then(|a| match a {
                        InvAction::Use(n) => Some(n.clone()),
                        InvAction::Close => None,
                    });
                if let Some(name) = name {
                    let count = game.inventory().count_of(&name);
                    game.drop_item(&name, count);
                    for sfx in game.drain_sfx() {
                        sound::play(sfx);
                    }
                    if game.inventory().is_empty() {
                        // Рюкзак опустел — возвращаемся к партии.
                        *screen = Screen::Playing;
                        return Flow::Continue;
                    }
                    let selected = menu.selected;
                    let (m, a) = inventory_screen(game);
                    *menu = m;
                    *actions = a;
                    // Выбор держится на том же стеке, если он ещё есть.
                    menu.selected = selected.min(menu.items.len().saturating_sub(1));
                    return Flow::Continue;
                }
            }
            let before = menu.selected;
            let result = menu.handle_input(input);
            menu_feedback(before, menu.selected, &result);
            match result {
                MenuResult::Selected(i) => {
                    let action = actions.get(i).cloned();
                    match action {
                        Some(InvAction::Use(name)) => {
                            use_item(game, &name);
                            if game.inventory().is_empty() {
                                *screen = Screen::Playing;
                            } else {
                                let selected = menu.selected;
                                let (m, a) = inventory_screen(game);
                                *menu = m;
                                *actions = a;
                                menu.selected = selected.min(menu.items.len().saturating_sub(1));
                            }
                        }
                        // «Закрыть» или unexpected — вернуться к партии.
                        _ => *screen = Screen::Playing,
                    }
                }
                MenuResult::Cancelled => *screen = Screen::Playing,
                MenuResult::None => {}
            }
        }

        // --- Характеристики ---
        Screen::Stats(dialog) => {
            let before = dialog.selected;
            let result = dialog.handle_input(input);
            dialog_feedback(before, dialog.selected, &result);
            match result {
                DialogResult::Button(_) | DialogResult::Cancelled => {
                    *screen = Screen::Playing;
                }
                DialogResult::None => {}
            }
        }

        // --- Окончание партии ---
        Screen::GameOver(dialog) => {
            let before = dialog.selected;
            let result = dialog.handle_input(input);
            dialog_feedback(before, dialog.selected, &result);
            match result {
                DialogResult::Button(0) => {
                    *game = Game::new(original.clone());
                    *screen = Screen::Playing;
                }
                DialogResult::Button(_) | DialogResult::Cancelled => {
                    *screen = Screen::MainMenu(main_menu());
                }
                DialogResult::None => {}
            }
        }
    }
    Flow::Continue
}

/// Запасной размер «полноэкранного» буфера для меню и справки.
///
/// Используется, когда размер терминала неизвестен (headless-сборка кадра).
fn menu_screen_size(def: &GameDef) -> (usize, usize) {
    let w = def.width.max(MIN_SCREEN_W);
    let h = (def.height + HUD_H).max(22);
    (w, h)
}

/// Размер «полноэкранного» буфера для меню и справки под терминал.
///
/// Если размер терминала известен — меню занимает весь экран, иначе берётся
/// запасной ([`menu_screen_size`]).
fn menu_screen_size_with(term: Option<(usize, usize)>, def: &GameDef) -> (usize, usize) {
    match term {
        Some((w, h)) if w >= 2 && h >= 2 => (w, h),
        _ => menu_screen_size(def),
    }
}

/// Сколько строк текста видно в диалоге справки при экране высотой `area_h`.
///
/// Соответствует раскладке [`Dialog::render`](ui::Dialog::render): окно
/// ужимается до высоты экрана, из неё вычитаются рамка и строка кнопок.
fn help_view_rows(dialog: &Dialog, area_h: usize) -> usize {
    let (_, want_h) = dialog.desired_size();
    want_h.min(area_h).saturating_sub(3)
}

/// Рисует титульный экран с главным меню.
fn build_menu_screen(game: &Game, menu: &Menu, term: Option<(usize, usize)>) -> ScreenBuffer {
    let (w, h) = menu_screen_size_with(term, &game.def);
    let th = &game.def.theme;
    let mut buf = ScreenBuffer::new(w, h);
    let full = Rect::new(0, 0, w, h);
    ui::clear_rect(&mut buf, full, Some(th.night));
    ui::draw_frame(
        &mut buf,
        full,
        Some(&game.def.name),
        FrameStyle::double(th.gold).with_bg(th.night),
    );

    // Внутренняя область: шапка с названием движка и место под меню.
    let inner = full.inner(2);
    if inner.is_empty() {
        return buf;
    }
    let parts = inner.split_v(&[Size::Fixed(3), Size::Fill]);
    let banner = parts[0];
    let body = parts[1];

    Label::new("· R L - E N G I N E ·")
        .fg(th.gold)
        .bg(th.night)
        .bold()
        .align(Align::Center)
        .render(&mut buf, Rect::new(banner.x, banner.y, banner.w, 1));
    Label::new("текстовый рогалик • ретро-RPG интерфейс")
        .fg(th.stone)
        .bg(th.night)
        .align(Align::Center)
        .render(&mut buf, Rect::new(banner.x, banner.y + 2, banner.w, 1));

    // Меню окрашивается в цвета темы игры.
    let mut menu = menu.clone();
    menu.frame = FrameStyle::double(th.gold);
    menu.bg = Some(th.panel_bg);
    menu.fg = Some(th.parchment);
    menu.selected_fg = Some(th.gold);
    menu.selected_bg = Some(th.highlight_bg);
    menu.disabled_fg = Some(th.stone);
    menu.render_centered(&mut buf, body);
    buf
}

/// Рисует модальный диалог по центру ночного экрана (справка и т.п.).
fn build_modal_screen(game: &Game, dialog: &Dialog, term: Option<(usize, usize)>) -> ScreenBuffer {
    let (w, h) = menu_screen_size_with(term, &game.def);
    let th = &game.def.theme;
    let mut buf = ScreenBuffer::new(w, h);
    ui::clear_rect(&mut buf, Rect::new(0, 0, w, h), Some(th.night));
    // Диалог окрашивается в цвета темы игры.
    let mut dialog = dialog.clone();
    dialog.frame = FrameStyle::double(th.gold);
    dialog.bg = Some(th.panel_bg);
    dialog.fg = Some(th.parchment);
    dialog.button_fg = Some(th.stone);
    dialog.selected_fg = Some(th.gold);
    dialog.selected_bg = Some(th.highlight_bg);
    dialog.render_centered(&mut buf, Rect::new(0, 0, w, h));
    buf
}

/// Рисует партию и накладывает поверх неё меню (пауза).
fn build_game_with_menu(game: &Game, menu: &Menu, term: Option<(usize, usize)>) -> ScreenBuffer {
    let (tw, th) = term.unwrap_or_else(|| game.fallback_screen_size());
    let mut buf = game.build_screen_with(tw, th);
    let area = Rect::new(0, 0, buf.width, buf.height);
    let th = &game.def.theme;
    let mut menu = menu.clone();
    menu.frame = FrameStyle::double(th.gold);
    menu.bg = Some(th.panel_bg);
    menu.fg = Some(th.parchment);
    menu.selected_fg = Some(th.gold);
    menu.selected_bg = Some(th.highlight_bg);
    menu.disabled_fg = Some(th.stone);
    menu.render_centered(&mut buf, area);
    buf
}

/// Рисует партию и накладывает поверх неё диалог (победа/поражение).
fn build_game_with_dialog(game: &Game, dialog: &Dialog, term: Option<(usize, usize)>) -> ScreenBuffer {
    let (tw, th) = term.unwrap_or_else(|| game.fallback_screen_size());
    let mut buf = game.build_screen_with(tw, th);
    let area = Rect::new(0, 0, buf.width, buf.height);
    let th = &game.def.theme;
    let mut dialog = dialog.clone();
    dialog.frame = FrameStyle::double(th.gold);
    dialog.bg = Some(th.panel_bg);
    dialog.fg = Some(th.parchment);
    dialog.button_fg = Some(th.stone);
    dialog.selected_fg = Some(th.gold);
    dialog.selected_bg = Some(th.highlight_bg);
    dialog.render_centered(&mut buf, area);
    buf
}

/// Собирает буфер экрана для текущего состояния приложения.
///
/// Размер экрана берётся запасным; для реального терминала используйте
/// [`build_app_screen_with`](build_app_screen_with).
#[cfg(test)]
pub(super) fn build_app_screen(game: &Game, screen: &Screen) -> ScreenBuffer {
    build_app_screen_with(game, screen, None)
}

/// Собирает буфер экрана ровно под размер терминала `term` (`None` — запасной).
///
/// Все экраны приложения — меню, справка, партия, пауза и финальный диалог —
/// растягиваются на весь терминал: рамка идёт по краю экрана, HUD прижат к
/// низу, а виджеты центрируются в свободной области.
pub(super) fn build_app_screen_with(
    game: &Game,
    screen: &Screen,
    term: Option<(usize, usize)>,
) -> ScreenBuffer {
    match screen {
        Screen::MainMenu(menu) => build_menu_screen(game, menu, term),
        Screen::Help { dialog, .. } => build_modal_screen(game, dialog, term),
        Screen::Playing => match term {
            Some((w, h)) => game.build_screen_with(w, h),
            None => game.build_screen(),
        },
        Screen::Paused(menu) => build_game_with_menu(game, menu, term),
        Screen::Equipment { menu, .. } => build_game_with_menu(game, menu, term),
        Screen::Potions { menu, .. } => build_game_with_menu(game, menu, term),
        Screen::Drop { menu, .. } => build_game_with_menu(game, menu, term),
        Screen::Inventory { menu, .. } => build_game_with_menu(game, menu, term),
        Screen::Stats(dialog) => build_game_with_dialog(game, dialog, term),
        Screen::GameOver(dialog) => build_game_with_dialog(game, dialog, term),
    }
}

/// Запускает игру в терминале до полного завершения.
///
/// Последовательность: захват терминала → цикл (отрисовка текущего экрана →
/// ожидание клавиши → переход состояния) → восстановление терминала.
/// Приложение проходит через главное меню, партию, паузу, справку и диалог
/// окончания игры (победа/поражение).
pub fn run(def: GameDef) -> std::io::Result<()> {
    // Исходное описание сохраняем отдельно: `Game` мутирует свою копию
    // (позиции, здоровье, подобранные предметы), а для «Начать заново» нужно
    // чистое состояние.
    let original = def.clone();
    let mut game = Game::new(def);
    let mut screen = Screen::MainMenu(main_menu());

    let mut term = Terminal::new();
    term.enter()?;
    loop {
        // Размер запрашивается каждый кадр: интерфейс растягивается под окно,
        // а после изменения размера окна кадр перерисовывается сразу.
        let size = term.size();
        let buf = build_app_screen_with(&game, &screen, size);
        let _ = term.draw(&buf);
        let input = term::read_key();
        if advance_with_size(&mut game, &original, &mut screen, input, size) == Flow::Exit {
            break;
        }
    }
    term.leave();
    Ok(())
}

/// Десериализует `.rlpack` и запускает игру, которую он описывает.
///
/// Именно эту функцию вызывает скомпилированная игра (см. [`run`] и
/// сгенерированный `main.rs`).
pub fn run_from_pack(bytes: &[u8]) -> Result<(), String> {
    let def = pack::unpack(bytes)?;
    run(def).map_err(|e| e.to_string())
}

