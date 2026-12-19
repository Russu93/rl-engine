# 🚪 Зал Входа — быстрый старт

> 📜 Страница вики `rl-engine`. Назад на [главную](../README.md) ·
> Дальше: [Кодекс подземелий](rgl-language.md)

Этот свиток проведёт вас от пустой папки до первой запущенной игры
за несколько минут. Мы соберём движок, изучим компилятор `rlc` и запустим
готовый пример [`examples/tiny_dungeon.rgl`](../examples/tiny_dungeon.rgl).

---

## 📦 Что понадобится

| Артефакт | Требование |
|---|---|
| Rust (rustup + cargo) | любой свежий (проверено на 1.100) |
| Терминал | настоящий TTY (iTerm, Terminal.app, kitty, alacritty…) |
| ОС | macOS / Linux / Windows (в терминале с ANSI truecolor) |

> 💡 **Подсказка гильдии:** если команда `cargo` не найдена, добавьте
> `~/.cargo/bin` в `PATH` и откройте новый терминал.

---

## 🛠 Шаг 1. Собрать движок и компилятор

Из корня проекта `rl-engine`:

```bash
cargo build --release
```

Появятся два артефакта:

```text
target/release/rl-engine   # библиотека (используется при сборке игр)
target/release/rlc         # компилятор рогаликов
```

---

## 🧰 Шаг 2. Команды компилятора `rlc`

| Команда | Что делает |
|---|---|
| `rlc new <name> [DIR]` | создаёт скелет нового проекта (`.rgl` + `.lua`) |
| `rlc check <game.rgl>` | проверяет синтаксис и печатает сводку (размер, тайлы, сущности) |
| `rlc run <game.rgl>` | разбирает, упаковывает и **сразу запускает** игру (без бинарника) |
| `rlc pack <game.rgl> -o OUT.rlpack` | только собирает бинарный архив ресурсов |
| `rlc build <game.rgl> [-o OUT]` | полный конвейер: ресурсы + **нативный бинарник** |
| `rlc help` | краткая справка |

Ключ `-o` (`--output`) задаёт путь результата: для `build` — имя бинарника,
для `pack` — имя `.rlpack`.

---

## 🎲 Шаг 3. Первая игра

Проверьте пример:

```bash
./target/release/rlc check examples/tiny_dungeon.rgl
# ok: 'Tiny Dungeon' — 40x15, 5 tiles, 11 entities, victory=CollectAllItems, script=none
```

Запустите без компиляции — быстрый способ поиграть и посмотреть интерфейс:

```bash
./target/release/rlc run examples/tiny_dungeon.rgl
```

Скомпилируйте в нативный бинарник:

```bash
./target/release/rlc build examples/tiny_dungeon.rgl -o tiny_dungeon
# built: tiny_dungeon (assets: tiny_dungeon.rlpack)
# run it with: ./tiny_dungeon
```

Запустите получившийся бинарник:

```bash
./tiny_dungeon
```

Хотите сразу **свой** проект? `rlc new` раскладывает готовый скелет —
рабочий `.rgl` с комнатой и сущностями, `game.lua` с примерами обработчиков
событий и `README.md` с инструкцией. Занятую папку не затирает:

```bash
./target/release/rlc new mygame mygame/
./target/release/rlc run mygame/mygame.rgl
```

---

## ⚙️ Что делает `rlc build` под капотом

1. **Парсит** `.rgl` → структура `GameDef` (тайлы, карта, сущности).
2. **Пакует** ресурсы в бинарный `.rlpack` (магия `RLPK`, little-endian).
3. **Генерирует** временный cargo-крейт в системной temp-папке, который
   вшивает `.rlpack` через `include_bytes!` и вызывает `rl_engine::run_from_pack`.
4. **Собирает** крейт через `cargo build --release` и копирует бинарник
   в `-o OUT` (рядом кладётся копия `OUT.rlpack` для отладки).

Временный крейт не засоряет исходники проекта. Подробности —
[🏰 Чердаки башни](architecture.md).

---

## 🩹 Частые проблемы

| Симптом | Причина и решение |
|---|---|
| `cargo: command not found` | Rust не установлен или `PATH` не содержит `~/.cargo/bin` |
| Игра не запускается, экран мигает | запуск без TTY (например, `./tiny_dungeon < /dev/null`); нужен интерактивный терминал |
| `unknown directive '...'` | опечатка в директиве; допустимы: `game`, `size`, `vision`, `victory`, `theme`, `msg`, `tile`, `map`, `entity`, `script` |
| `tile: unknown color '...'` | неизвестное имя цвета; список — в [Кодексе](rgl-language.md#доступные-цвета) |
| `missing 'size' directive` / `missing 'map' block` | не хватает обязательных директив |
| `no entity marked 'player'` | ровно одна сущность должна иметь флаг `player` |
| Цвета не видны | терминал без поддержки truecolor; включите truecolor или другой терминал |

---

## ➡️ Куда дальше

* [📜 Кодекс подземелий](rgl-language.md) — синтаксис `.rgl` во всех деталях.
* [🔮 Книга заклинаний](scripting.md) — Lua-скрипты: своя игровая логика.
* [🗺 Первый квест](first-project-guide.md) — соберите свою игру с нуля.
* [🛠 Мастерская интерфейсов](ui-toolkit.md) — меню, диалоги, полосы прогресса.