# 🚪 Зал Входа — быстрый старт

> 📜 Страница вики `rl-engine`. Назад на [главную](../README.md) ·
> Дальше: [🗺 Первый квест](first-project-guide.md) · [Кодекс подземелий](rgl-language.md)

От пустой папки до запущенной игры — за пару минут.

---

## 📦 Что понадобится

| Артефакт | Требование |
|---|---|
| Rust (rustup + cargo) | свежий; проверено на 1.100 — **только для сборки** |
| Терминал | настоящий TTY (iTerm, Terminal.app, kitty, alacritty…) |
| ОС | macOS / Linux / Windows (терминал с ANSI truecolor) |

> 💡 `cargo` не найден — добавьте `~/.cargo/bin` в `PATH` и откройте новый
> терминал. **Windows без Rust:** возьмите готовые
> [`bin/windows/rl-launcher.exe`](../bin/windows/rl-launcher.exe) и
> [`bin/windows/rlc.exe`](../bin/windows/rlc.exe) — команды `check`, `run`,
> `pack` и запуск готовых игр работают без сборки.

---

## 🛠 Шаг 1. Собрать движок

Из корня `rl-engine`:

```bash
cargo build --release
```

Появятся компилятор `target/release/rlc` и лаунчер `target/release/rl-launcher`
(библиотека `rl_engine` используется при сборке игр через `rlc build`).

---

## 🧰 Шаг 2. `rlc` — компилятор игр

| Команда | Что делает |
|---|---|
| `rlc new <name> [DIR] [--template T]` | скелет проекта: `.rgl`, `.lua` и `README.md` (занятую папку не затирает); шаблоны: `basic`, `arena`, `dark` |
| `rlc check <game.rgl>` | проверяет синтаксис и печатает сводку |
| `rlc run <game.rgl>` | разбирает, упаковывает и сразу запускает игру |
| `rlc pack <game.rgl> -o OUT.rlpack` | только бинарный архив ресурсов |
| `rlc build <game.rgl> [-o OUT]` | полный конвейер: ресурсы + нативный бинарник |

Ключ `-o` (`--output`) задаёт путь результата. Если его нет, имя берётся из
названия игры (латиницей; кириллица даёт `roguelike`). Как устроен
`rlc build` — в [Чердаках башни](architecture.md#-пайплайн-rlc-build).

---

## 🚀 Шаг 3. Первая игра за пять минут

**Готовый пример:**

```bash
./target/release/rlc check examples/tiny_dungeon.rgl
# ok: 'Tiny Dungeon' — 40x15, 5 tiles, 11 entities, victory=CollectAllItems, script=none
./target/release/rlc run   examples/tiny_dungeon.rgl      # поиграть без сборки
./target/release/rlc build examples/tiny_dungeon.rgl -o tiny_dungeon
./tiny_dungeon                                            # самодостаточный бинарник
```

**Свой проект:** `rlc new` раскладывает рабочий скелет — `.rgl` с комнатой
и сущностями, Lua-скрипт с примерами обработчиков и `README.md`. Флаг
`--template` (или `-t`) выбирает один из трёх шаблонов:

| Шаблон | Что внутри |
|---|---|
| `basic` (по умолчанию) | комната с золотом и гоблином, победа — собрать золото |
| `arena` | арена с волнами гоблинов, победа — перебить всех (`victory kill`) |
| `dark` | тёмная пещера: ключ, запертая дверь, тема `inferno` |

```bash
./target/release/rlc new mygame mygame/
./target/release/rlc new arena arena --template arena
./target/release/rlc run mygame/mygame.rgl
```

Дальше — [🗺 Первый квест](first-project-guide.md): подробный гайд первой
игры с темами, поверхностями, инвентарём, Lua и адаптивным экраном.

---

## 🧭 Шаг 4. `rl-launcher` — основной лаунчер

Определяет ОС, проверяет зависимости (`cargo`/`rustc`/`git`/`rlc`),
спрашивает каталог установки, сверяет версию с репозиторием, ставит,
обновляет и запускает игры:

```bash
./target/release/rl-launcher                    # интерактивное меню
./target/release/rl-launcher check              # ОС и зависимости
./target/release/rl-launcher install            # собрать и установить rlc
./target/release/rl-launcher update             # проверить обновления
./target/release/rl-launcher run examples/script_demo.rgl
```

На Windows вместо сборки запускайте `bin/windows/rl-launcher.exe`.

---

## 🩹 Частые проблемы

| Симптом | Решение |
|---|---|
| `cargo: command not found` | `~/.cargo/bin` в `PATH`, затем новый терминал |
| Игра мигает и сразу закрывается | запуск без TTY (`< /dev/null`); нужен настоящий терминал |
| `unknown directive` / `tile: unknown color` / `entity: unknown tile` | опечатка в `.rgl` — разбор ошибок в [Кодексе](rgl-language.md#-типичные-ошибки-парсера) |
| `missing 'size' directive` / `missing 'map' block` | не хватает обязательных директив |
| `no entity marked 'player'` | ровно одна сущность должна иметь флаг `player` |
| Цвета не видны | терминал без truecolor — включите 24-битный цвет |
| `script: cannot read script '...'` | путь в `script` считается от каталога `.rgl` |

---

## ➡️ Куда дальше

* [🗺 Первый квест](first-project-guide.md) — своя игра с нуля на всех новых возможностях.
* [📜 Кодекс подземелий](rgl-language.md) — синтаксис `.rgl` во всех деталях.
* [🔮 Книга заклинаний](scripting.md) — Lua-скрипты: события и API мира.
* [🎁 Примеры](../examples/) — от `tiny_dungeon` до `hollow_depths`.
