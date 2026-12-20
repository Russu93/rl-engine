# 🛠 Мастерская интерфейсов — модуль `ui`

> 📜 Страница вики `rl-engine`. Назад на [главную](../README.md) ·
> Соседи: [Гримуар рантайма](runtime-api.md) · [Первый квест](first-project-guide.md)

Модуль `rl_engine::ui` — набор строительных блоков для ретро-RPG интерфейсов:
компоновка, рамки, лейблы, меню, диалоги, полосы прогресса, подсказки
клавиш и цветовые темы. Все виджеты рисуют в `ScreenBuffer`, не зависят от
терминала и от его размера: размер приходит только через `Rect` области.
Поэтому один и тот же экран легко растянуть на любое окно и проверить
headless — так устроено встроенное приложение движка
(меню, пауза, справка, финальные диалоги).

---

## 🎨 Палитра `ui::palette`

Цвета по умолчанию для ретро-RPG стиля:

| Константа | RGB | Для чего |
|---|---|---|
| `GOLD` | `(255, 200, 60)` | заголовки, курсоры, акценты |
| `PARCHMENT` | `(230, 220, 180)` | основной текст |
| `STONE` | `(140, 140, 150)` | неактивные элементы, подсказки |
| `BLOOD` | `(210, 70, 70)` | опасность, поражение |
| `MOSS` | `(110, 190, 110)` | здоровье, успех |
| `MANA` | `(100, 150, 230)` | магия, информация |
| `NIGHT` | `(10, 10, 22)` | фон всего экрана |
| `PANEL_BG` | `(24, 22, 44)` | фон панелей и меню |
| `HIGHLIGHT_BG` | `(64, 52, 120)` | фон выделенного пункта |

Любой цвет можно заменить полями виджета (`fg`, `bg`, `selected_fg`, …).

---

## 🌗 Цветовые темы: `ui::Theme`

`Theme` — именованный набор цветов интерфейса: фон экрана, панели,
выделенный пункт меню, «золото», текст, «камень» и акценты (кровь / мох /
мана). Встроенные пресеты задаются директивой `theme <имя>` в `.rgl` и
окрашивают всё экранное приложение (игровой экран, меню, диалоги):

| Тема | Настроение |
|---|---|
| `night` | тёмно-синяя ночь — цвета [`palette`](#палитра-ui-palette) (по умолчанию) |
| `day` | светлый пергамент, тёмные «чернила» |
| `inferno` | тёмно-багровая, огненные акценты |

```rust
use rl_engine::ui::Theme;

let theme = Theme::by_name("inferno").unwrap_or_default();
// theme.night, theme.panel_bg, theme.gold, theme.parchment, ...

let label = Label::new("Пепельный Склеп").fg(theme.gold);
// вместо Label::new("...").fg(palette::GOLD)
```

Поля темы открыты: можно собрать свою тему и подставить её во все виджеты,
не вытаскивая цвета из `palette` по отдельности. Имена встроенных тем —
в `Theme::NAMES`; разбор по имени — `Theme::by_name` (регистронезависимо).

---

## 📐 Компоновка: `Rect` и `Size`

### `Rect` — прямоугольная область

| Поле / метод | Смысл |
|---|---|
| `x`, `y` | левый верхний угол |
| `w`, `h` | ширина и высота в символах |
| `new(x, y, w, h)` | создать область |
| `right()` / `bottom()` | координата сразу за краем |
| `is_empty()` | пуста ли область |
| `inner(pad)` | внутренняя область с отступами |
| `centered(w, h)` | центрировать размер `w×h` в области |
| `contains(x, y)` | попадает ли точка в область |
| `split_v(&[Size])` | деление по вертикали (сверху вниз) |
| `split_h(&[Size])` | деление по горизонтали (слева направо) |

### `Size` — доля в компоновке

| Вариант | Смысл |
|---|---|
| `Size::Fixed(n)` | ровно `n` символов/строк |
| `Size::Fill` | всё оставшееся место (делится между `Fill`) |
| `Size::Percent(p)` | `p` процентов от общего размера |

```rust
use rl_engine::{Rect, Size};

let screen = Rect::new(0, 0, 80, 24);
let parts = screen.split_v(&[
    Size::Fixed(1),  // строка заголовка
    Size::Fill,      // всё остальное — игровое поле
    Size::Fixed(3),  // три строки футера
]);
// parts[0] = 80x1 сверху, parts[1] = 80x20 в центре, parts[2] = 80x3 снизу
```

### `Align` — выравнивание текста

`Align::Left` (по умолчанию), `Align::Center`, `Align::Right`.

---

## 🖼 Рамки: `FrameStyle` и `draw_frame`

```rust
use rl_engine::{draw_frame, FrameStyle, palette, Rect};

let mut buf = /* ScreenBuffer */;
let style = FrameStyle::double(palette::GOLD)   // ╔═╗║╚╝, полужирно
    .with_bg(palette::NIGHT);
draw_frame(&mut buf, Rect::new(0, 0, 40, 10), Some("Таверна"), style);
```

| Конструктор / функция | Смысл |
|---|---|
| `FrameStyle::single(fg)` | одинарные линии `┌─┐│└┘` |
| `FrameStyle::double(fg)` | двойные линии `╔═╗║╚╝`, полужирно |
| `.with_bg(bg)` | цвет фона клеток рамки |
| `.bold(v)` | полужирное начертание |
| `draw_frame(buf, rect, title, style)` | рамка + заголовок `[ ... ]` по центру верхней линии |
| `fill_rect(buf, rect, ch, fg, bg, bold)` | заливка области |
| `clear_rect(buf, rect, bg)` | очистка области (пробелы с фоном) |

---

## 🏷 `Label` — текстовый лейбл

```rust
use rl_engine::{Align, Label, palette, Rect};

Label::new("Золото: 3/6")
    .fg(palette::GOLD)
    .bold()
    .align(Align::Center)
    .render(&mut buf, Rect::new(0, 0, 20, 1));
```

Билдеры: `.fg(color)`, `.bg(color)`, `.bold()`, `.align(Align)`.
Текст автоматически обрезается по ширине области.

---

## 📋 `Menu` — меню выбора

Меню с навигацией, прокруткой, неактивными пунктами и цифровыми хоткеями.

```rust
use rl_engine::{Menu, MenuResult, Rect};
use rl_engine::term::Input;

let mut menu = Menu::new("Главное меню")
    .items(["Новая игра", "Управление", "Выход"])
    .hint("↑↓ — выбор   Enter — ок   Esc — выход");

loop {
    menu.render_centered(&mut buf, Rect::new(0, 0, 64, 22));
    match menu.handle_input(read_key()) {
        MenuResult::Selected(0) => break,        // «Новая игра»
        MenuResult::Selected(1) => { /* справка */ }
        MenuResult::Selected(_) => break,        // «Выход»
        MenuResult::Cancelled => break,          // Esc
        MenuResult::None => {}                   // навигация
    }
}
```

| Метод / поле | Смысл |
|---|---|
| `Menu::new(title)` | меню с заголовком и ретро-стилем |
| `.item(label)` | активный пункт |
| `.item_disabled(label)` | неактивный пункт (навигация его пропускает) |
| `.items(iter)` | несколько активных пунктов |
| `.hint(text)` / `.without_hint()` | подсказка внизу окна |
| `.selected(i)` | стартовый выбор |
| `handle_input(input)` | `MenuResult::None` / `Selected(i)` / `Cancelled` |
| `desired_size()` | минимальный размер окна |
| `render(buf, rect)` / `render_centered(buf, area)` | отрисовка |

Управление: `↑↓` (`k`/`j`) — пункты, `Enter`/`пробел` — выбор,
`1`…`9` — быстрый выбор, `Esc`/`q` — отмена.

---

## 💬 `Dialog` — модальное окно

```rust
use rl_engine::{Dialog, DialogResult};

let mut dlg = Dialog::new("Вопрос")
    .line("Сразиться с костяным стражем?")
    .button("Да")
    .button("Нет");

match dlg.handle_input(input) {
    DialogResult::Button(0) => { /* «Да» */ }
    DialogResult::Button(1) => { /* «Нет» */ }
    DialogResult::Cancelled => { /* Esc */ }
    DialogResult::None => {}
}
```

| Метод | Смысл |
|---|---|
| `Dialog::new(title)` | пустое окно |
| `.line(text)` | строка текста |
| `.button(text)` | кнопка |
| `Dialog::message(title, lines)` | простое окно с одной кнопкой `OK` |
| `handle_input(input)` | `DialogResult::None` / `Button(i)` / `Cancelled` |
| `desired_size()` | минимальный размер окна |
| `render` / `render_centered` | отрисовка |

Управление: `←→` (`↑↓`) — кнопки, `Enter`/`пробел` — нажать,
`1`…`9` — мгновенно, `Esc`/`q` — отмена.

---

## 📊 `ProgressBar` — полоса прогресса

Рисует `[██████░░░░] 6/10` в стиле ретро-RPG.

```rust
use rl_engine::{palette, ProgressBar, Rect};

ProgressBar::new(hp, max_hp)
    .fg(palette::MOSS)                 // заполненная часть
    .empty_fg(palette::STONE)          // пустая часть
    .bg(palette::NIGHT)                // фон
    .show_numbers(true)                // числа справа
    .render(&mut buf, Rect::new(1, 0, 22, 1));
```

При `value = 0` и `max = 0` деления на ноль не происходит (max трактуется
как 1). Цвет заполнения можно менять динамически (например, краснеть при
низком HP).

---

## ⌨️ `KeyHints` — подсказки клавиш

```rust
use rl_engine::{KeyHints, Rect};

KeyHints::new()
    .add("↑↓←→", "ход")
    .add(".", "ждать")
    .add("Esc", "пауза")
    .colors(gold, parchment)          // цвета клавиш и подписей (по умолчанию — ретро-палитра)
    .render(&mut buf, Rect::new(1, 23, 60, 1));
```

Клавиши рисуются золотым полужирным (`[Enter]`), действия — цветом
пергамента. Лишние подсказки обрезаются по правому краю области.

---

## 🧩 Сборка экрана из виджетов

Типичный паттерн: один `ScreenBuffer` на кадр, компоновка через `split_v`,
виджеты рисуют в свои `Rect`:

```rust
use rl_engine::{
    clear_rect, draw_frame, Align, FrameStyle, KeyHints, Label,
    palette, Rect, Size,
};

let area = Rect::new(0, 0, 64, 20);
clear_rect(&mut buf, area, Some(palette::NIGHT));

// Три полосы: заголовок / контент / футер.
let parts = area.split_v(&[Size::Fixed(2), Size::Fill, Size::Fixed(2)]);

draw_frame(&mut buf, parts[0], Some("Склеп"), FrameStyle::double(palette::GOLD));
draw_frame(&mut buf, parts[1], None, FrameStyle::single(palette::STONE));

Label::new("Ход 12 · HP 9/14")
    .fg(palette::PARCHMENT)
    .align(Align::Center)
    .render(&mut buf, parts[0].inner(1));

KeyHints::new().add("Esc", "пауза").render(&mut buf, parts[2].inner(1));
```

---

## 🎮 Как это уже используется

Встроенное приложение движка (`rl_engine::run`) целиком собрано на `ui`:
`Menu` (главное меню и пауза), `Dialog` (справка, победа/поражение),
`ProgressBar` и `KeyHints` в HUD партии, лейблы-баннеры в меню.
Каждый экран — это `Rect`, посчитанный от размера терминала: приложение
пересобирает кадр под новое окно (`Input::Resize`), HUD держится у нижнего
края, а меню и диалоги центрируются в доступной области. Как устроена
экранная машина — в [Чердаках башни](architecture.md#-экранная-машина-игрового-цикла).

Если вам нужен **свой** экран (инвентарь, магазин, экран уровней) —
используйте те же виджеты: создайте свой `ScreenBuffer`, разложите его
через `split_v`/`split_h` и нарисуйте `Menu`/`Dialog`/`Label`.

---

## 💡 Советы мастерской

* **Центрирование:** `Rect::centered(w, h)` или `render_centered` — не
  считайте координаты вручную.
* **Прокрутка меню** уже встроена: выбранный пункт всегда виден.
* **Неактивные пункты** (`item_disabled`) удобны для «заблокированных»
  действий — навигация их пропускает.
* **Тестируемость:** любой виджет рисуется в `ScreenBuffer`, а результат
  можно проверить без терминала (см. тесты в `src/ui/tests.rs`).

---

## ➡️ Куда дальше

* [🗺 Первый квест](first-project-guide.md) — свой интерфейс в своей игре.
* [🏰 Чердаки башни](architecture.md) — как устроены `ScreenBuffer` и рендер.