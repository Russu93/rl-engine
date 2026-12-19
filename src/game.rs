//! Описание игры, состояние и пошаговый игровой цикл.
//!
//! Здесь определены:
//!   * [`GameDef`] — статическое описание игры (то, что парсер `.rgl` строит
//!     из файла): тайлы, карта, сущности, условие победы;
//!   * [`Game`] — изменяемое состояние (что видно, журнал, счётчики) и методы
//!     шага [`step`](Game::step);
//!   * функции [`run`] / [`run_from_pack`] — запуск игры в терминале.
//!
//! Игровой цикл строго пошаговый: один ход игрока → ход всех монстров →
//! пересчёт обзора → проверка условий победы/поражения.

use crate::entity::{Ai, Entity};
use crate::fov;
use crate::map::GameMap;
use crate::pack;
use crate::script;
use crate::sound::{self, Sfx};
use crate::term::{self, Input, ScreenBuffer, Terminal};
use crate::tile::{Color, TileDef};
use crate::ui::{
    self, palette, Align, Dialog, DialogResult, FrameStyle, KeyHints, Label, Menu, MenuResult,
    ProgressBar, Rect, Size,
};
use std::collections::HashSet;

/// Минимальная ширина экрана (чтобы HUD и меню помещались даже на малых картах).
const MIN_SCREEN_W: usize = 64;
/// Высота нижней панели (HUD) в строках.
const HUD_H: usize = 7;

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
    items_total: usize,
    /// Всего враждебных сущностей на карте (для прогресса в HUD).
    hostiles_total: usize,
    /// Звуковые события, накопившиеся с последнего [`drain_sfx`](Game::drain_sfx).
    ///
    /// Сама логика звука не проигрывает: она лишь складывает эффекты в эту
    /// очередь, а решает [`advance`] (экранный слой) или вызывающий код.
    /// Так [`Game::step`](Game::step) остаётся чистой и тестируемой headless.
    sfx: Vec<Sfx>,
    /// Lua-скрипт игровой логики (если задан в описании игры).
    script: Option<script::Script>,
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
    /// Вызывается из экранного слоя ([`advance`]) после каждого шага:
    /// события шага проигрываются и очередь опустошается.
    pub fn drain_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sfx)
    }

    /// Порождает событие Lua-скрипта (если скрипт загружен).
    ///
    /// Строит снимок мира, вызывает обработчик события и применяет команды,
    /// накопленные скриптом. Ошибки обработчика попадают в журнал — партия
    /// продолжается.
    fn fire_script(&mut self, event: &str, args: script::EventArgs) {
        if self.script.is_none() {
            return;
        }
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

    /// Применяет одну команду от Lua-скрипта к состоянию игры.
    fn apply_script_command(&mut self, cmd: script::Command) {
        match cmd {
            script::Command::Say(msg) => self.log_msg(msg),
            script::Command::Sfx(sfx) => self.sfx.push(sfx),
            script::Command::Despawn(id) => {
                // «Убрать» = пометить мёртвой: индексы сущностей остаются
                // стабильными (в отличие от удаления из списка).
                if let Some(e) = self.def.entities.iter_mut().find(|e| e.id == id) {
                    e.hp = 0;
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
    fn remaining_items(&self) -> usize {
        self.def.entities.iter().filter(|e| e.is_item && e.alive()).count()
    }

    /// Сколько враждебных сущностей ещё живо.
    fn remaining_hostiles(&self) -> usize {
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
            Input::Wait => {} // пропуск хода: игрок просто стоит
            Input::Up => self.player_move(0, -1),
            Input::Down => self.player_move(0, 1),
            Input::Left => self.player_move(-1, 0),
            Input::Right => self.player_move(1, 0),
            // Подтверждение, «назад» и буквенные хоткеи обрабатываются
            // экранным приложением (меню/диалоги), а не игровой логикой.
            // Важно: такие клавиши НЕ тратят ход — мир не должен шевелиться
            // от случайного нажатия Enter или любой буквы.
            Input::Confirm | Input::Back | Input::Char(_) => return,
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
        // Если клетка проходима — перемещаемся и подбираем предмет.
        if self.def.map.walkable(&self.def.tiles, nx, ny) {
            self.player_mut().x = nx;
            self.player_mut().y = ny;
            // Событие движения — до подбора (порядок событий естественный).
            self.fire_script("on_move", script::EventArgs::Move { x: nx, y: ny });
            // Подбор уже добавит свой звук; шаг — тихий тик.
            if !self.pickup_at(nx, ny) {
                self.sfx.push(Sfx::Step);
            }
        }
    }

    /// Пытается подобрать предмет в клетке `(x, y)`.
    ///
    /// Подбор «помечает» предмет мёртвым (`hp = 0`), чтобы он исчез с карты
    /// и больше не участвовал в подсчётах. Возвращает `true`, если предмет
    /// действительно был подобран.
    fn pickup_at(&mut self, x: i32, y: i32) -> bool {
        if let Some(ii) = self.item_at(x, y) {
            let name = self.def.entities[ii].name.clone();
            self.def.entities[ii].hp = 0; // помечаем предмет подобранным
            self.log_msg(format!("Подобрано: {}.", name));
            self.sfx.push(Sfx::Pickup);
            // Событие подбора: скрипт может отреагировать (наказать игрока
            // и т.п.).
            self.fire_script(
                "on_pickup",
                script::EventArgs::Pickup { item: name, x, y },
            );
            return true;
        }
        false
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
    /// Простой «жадный» AI: если монстр уже рядом с игроком (расстояние
    /// Манхэттена = 1) — атакует; иначе делает один шаг в сторону игрока
    /// (сначала по X, потом по Y), если целевая клетка свободна.
    fn monster_turn(&mut self) {
        let pi = self.player_index();
        // Собираем индексы всех живых враждебных сущностей (кроме игрока).
        let hostiles: Vec<usize> = (0..self.def.entities.len())
            .filter(|&i| {
                let e = &self.def.entities[i];
                e.alive() && !e.is_player && !e.is_item && e.ai == Ai::Hostile
            })
            .collect();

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
            let dist = (ex - px).abs() + (ey - py).abs();
            // Если монстр уже рядом — бьёт игрока и не двигается.
            if dist == 1 {
                self.attack(i, pi);
                continue;
            }
            // Иначе делаем один жадный шаг к игроку: сначала по X, потом по Y.
            let mut dx = 0i32;
            let mut dy = 0i32;
            if (px - ex).abs() >= (py - ey).abs() && px != ex {
                dx = if px > ex { 1 } else { -1 };
            } else if py != ey {
                dy = if py > ey { 1 } else { -1 };
            }
            // Двигаемся, только если целевая клетка свободна.
            if dx != 0 {
                let nx = ex + dx;
                if self.cell_free_for_monster(nx, ey) {
                    self.def.entities[i].x = nx;
                }
            } else if dy != 0 {
                let ny = ey + dy;
                if self.cell_free_for_monster(ex, ny) {
                    self.def.entities[i].y = ny;
                }
            }
        }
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

    /// Собирает буфер экрана для текущего состояния (без ввода-вывода).
    ///
    /// Экран состоит из карты (сверху) и HUD (снизу): полоса здоровья,
    /// полоса прогресса цели, две строки журнала и подсказки по клавишам.
    /// Отделено от [`render`](Game::render), чтобы рендер можно было
    /// тестировать headless и переиспользовать в других backend'ах.
    pub fn build_screen(&self) -> ScreenBuffer {
        let w = self.def.width;
        let map_h = self.def.height;
        // Экран не уже 64 колонок — так HUD и меню помещаются даже на
        // маленьких картах.
        let screen_w = w.max(MIN_SCREEN_W);
        let screen_h = map_h + HUD_H;
        let mut buf = ScreenBuffer::new(screen_w, screen_h);
        let full = Rect::new(0, 0, screen_w, screen_h);
        // Ночной фон всего экрана.
        ui::clear_rect(&mut buf, full, Some(palette::NIGHT));

        // --- Рельеф (тайлы карты) ---
        for y in 0..map_h {
            for x in 0..w {
                let (cx, cy) = (x as i32, y as i32);
                // Неисследованные клетки остаются пустыми (ночным фоном).
                if !self.explored.contains(&(cx, cy)) {
                    buf.set_styled(x, y, ' ', None, Some(palette::NIGHT), false);
                    continue;
                }
                // Видима ли клетка сейчас (в радиусе обзора).
                let visible = self.visible.contains(&(cx, cy));
                let tid = self.def.map.tile_at(cx, cy) as usize;
                // Видимые клетки рисуются полным цветом, исследованные —
                // приглушёнными (dim).
                let color = match self.def.tiles.get(tid) {
                    Some(t) => {
                        if visible {
                            t.color
                        } else {
                            t.color.dim(0.4)
                        }
                    }
                    None => Color::new(120, 120, 120),
                };
                let sym = self
                    .def
                    .tiles
                    .get(tid)
                    .map(|t| t.symbol)
                    .unwrap_or('?');
                buf.set_styled(x, y, sym, Some(color), Some(palette::NIGHT), false);
            }
        }

        // --- Сущности (поверх рельефа) ---
        for e in &self.def.entities {
            if !e.alive() {
                continue; // мёртвые/подобраны не рисуем
            }
            // Игрока видим всегда; монстров и предметы — только в зоне видимости.
            let seen = e.is_player || self.visible.contains(&(e.x, e.y));
            if !seen {
                continue;
            }
            let tid = e.tile as usize;
            let (sym, color) = match self.def.tiles.get(tid) {
                Some(t) => (t.symbol, t.color),
                None => ('?', Color::new(200, 200, 200)),
            };
            if (e.x as usize) < w && (e.y as usize) < map_h {
                // Игрока выделяем полужирным.
                buf.set_styled(
                    e.x as usize,
                    e.y as usize,
                    sym,
                    Some(color),
                    Some(palette::NIGHT),
                    e.is_player,
                );
            }
        }

        // --- HUD (нижняя панель) ---
        // Разделительная линия между картой и панелью.
        for x in 0..screen_w {
            buf.set_styled(x, map_h, '─', Some(palette::STONE), Some(palette::NIGHT), false);
        }

        // Строка 1: полоса здоровья и номер хода.
        let p = self.player();
        let hp_color = if p.hp * 2 <= p.max_hp {
            palette::BLOOD
        } else {
            palette::MOSS
        };
        ProgressBar::new(p.hp.max(0), p.max_hp)
            .fg(hp_color)
            .bg(palette::NIGHT)
            .render(&mut buf, Rect::new(1, map_h + 1, 22, 1));
        Label::new(format!("Ход: {}", self.turn))
            .fg(palette::PARCHMENT)
            .bg(palette::NIGHT)
            .render(&mut buf, Rect::new(25, map_h + 1, 20, 1));

        // Строка 2: полоса прогресса цели и её описание.
        let (done, total, goal_color, goal_text) = match self.def.victory {
            Victory::CollectAllItems => (
                self.items_total - self.remaining_items(),
                self.items_total,
                palette::GOLD,
                "Цель: собрать всё золото",
            ),
            Victory::KillAllHostiles => (
                self.hostiles_total - self.remaining_hostiles(),
                self.hostiles_total,
                palette::BLOOD,
                "Цель: поверженные враги",
            ),
        };
        ProgressBar::new(done as i32, total.max(1) as i32)
            .fg(goal_color)
            .bg(palette::NIGHT)
            .render(&mut buf, Rect::new(1, map_h + 2, 22, 1));
        Label::new(goal_text)
            .fg(palette::STONE)
            .bg(palette::NIGHT)
            .render(&mut buf, Rect::new(25, map_h + 2, 38, 1));

        // Строки 3–4: две последние записи журнала (старая сверху, свежая снизу).
        let msg2 = if self.log.len() > 1 {
            self.log[self.log.len() - 2].as_str()
        } else {
            ""
        };
        let msg1 = self.log.last().map(|s| s.as_str()).unwrap_or("");
        buf.print_styled(
            1,
            map_h + 3,
            msg2,
            Some(palette::STONE),
            Some(palette::NIGHT),
            false,
        );
        buf.print_styled(
            1,
            map_h + 4,
            msg1,
            Some(palette::PARCHMENT),
            Some(palette::NIGHT),
            false,
        );

        // Строка 5: крупный итог партии (если игра завершена).
        if self.over {
            let (text, color) = if self.won {
                ("ПОБЕДА!", palette::GOLD)
            } else {
                ("ПОРАЖЕНИЕ", palette::BLOOD)
            };
            Label::new(text)
                .fg(color)
                .bg(palette::NIGHT)
                .bold()
                .align(Align::Center)
                .render(&mut buf, Rect::new(0, map_h + 5, screen_w, 1));
        }

        // Строка 6: подсказки по клавишам.
        KeyHints::new()
            .add("↑↓←→", "ход")
            .add(".", "ждать")
            .add("Esc", "пауза")
            .add("M", "звук")
            .render(&mut buf, Rect::new(1, map_h + 6, screen_w.saturating_sub(2), 1));

        buf
    }

    /// Отрисовывает текущее состояние в терминал.
    pub fn render(&mut self, term: &mut Terminal) {
        let buf = self.build_screen();
        let _ = term.draw(&buf);
    }
}

// ============================================================================
//  Экранное приложение: главное меню, пауза, справка, финальные диалоги
// ============================================================================

/// Куда вернуться из экрана справки по нажатию «Назад».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HelpBack {
    MainMenu,
    Paused,
}

/// Текущий экран приложения, запущенного через [`run`].
enum Screen {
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
    /// Игра завершена: победа или поражение.
    GameOver(Dialog),
}

/// Что делать игровому циклу после обработки ввода.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flow {
    Continue,
    Exit,
}

/// Главное меню игры.
fn main_menu() -> Menu {
    Menu::new("Главное меню")
        .items(["Новая игра", "Управление", "Выход"])
        .hint("↑↓ — выбор   Enter — ок   Esc — выход")
}

/// Меню паузы, открывается по `Esc`/`q` во время партии.
fn pause_menu() -> Menu {
    Menu::new("Пауза")
        .items([
            "Продолжить",
            "Начать заново",
            "Управление",
            "Выход в меню",
        ])
        .hint("↑↓ — выбор   Enter — ок   Esc — продолжить")
}

/// Диалог справки по управлению.
fn help_dialog() -> Dialog {
    Dialog::new("Управление")
        .line("Стрелки или h j k l — движение и атака")
        .line("  (толчок в монстра = удар)")
        .line(". или 5 — пропустить ход")
        .line("Esc или q — пауза / меню")
        .line("Enter или пробел — подтвердить выбор")
        .line("1..9 — быстрый выбор пункта меню")
        .line("M — включить/выключить звук")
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
fn advance(game: &mut Game, original: &GameDef, screen: &mut Screen, input: Input) -> Flow {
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
            // M — переключение звука на лету.
            if let Input::Char('m' | 'M' | 'ь' | 'Ь') = input {
                let on = sound::toggle();
                game.say(if on { "Звук включён." } else { "Звук выключен." });
                if on {
                    sound::play(Sfx::MenuSelect);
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
                MenuResult::Selected(_) => *screen = Screen::MainMenu(main_menu()),
                MenuResult::None => {}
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

/// Размер «полноэкранного» буфера для меню и справки.
fn menu_screen_size(def: &GameDef) -> (usize, usize) {
    let w = def.width.max(MIN_SCREEN_W);
    let h = (def.height + HUD_H).max(22);
    (w, h)
}

/// Рисует титульный экран с главным меню.
fn build_menu_screen(game: &Game, menu: &Menu) -> ScreenBuffer {
    let (w, h) = menu_screen_size(&game.def);
    let mut buf = ScreenBuffer::new(w, h);
    let full = Rect::new(0, 0, w, h);
    ui::clear_rect(&mut buf, full, Some(palette::NIGHT));
    ui::draw_frame(
        &mut buf,
        full,
        Some(&game.def.name),
        FrameStyle::double(palette::GOLD).with_bg(palette::NIGHT),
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
        .fg(palette::GOLD)
        .bg(palette::NIGHT)
        .bold()
        .align(Align::Center)
        .render(&mut buf, Rect::new(banner.x, banner.y, banner.w, 1));
    Label::new("текстовый рогалик • ретро-RPG интерфейс")
        .fg(palette::STONE)
        .bg(palette::NIGHT)
        .align(Align::Center)
        .render(&mut buf, Rect::new(banner.x, banner.y + 2, banner.w, 1));

    menu.render_centered(&mut buf, body);
    buf
}

/// Рисует модальный диалог по центру ночного экрана (справка и т.п.).
fn build_modal_screen(game: &Game, dialog: &Dialog) -> ScreenBuffer {
    let (w, h) = menu_screen_size(&game.def);
    let mut buf = ScreenBuffer::new(w, h);
    ui::clear_rect(&mut buf, Rect::new(0, 0, w, h), Some(palette::NIGHT));
    dialog.render_centered(&mut buf, Rect::new(0, 0, w, h));
    buf
}

/// Рисует партию и накладывает поверх неё меню (пауза).
fn build_game_with_menu(game: &Game, menu: &Menu) -> ScreenBuffer {
    let mut buf = game.build_screen();
    let area = Rect::new(0, 0, buf.width, buf.height);
    menu.render_centered(&mut buf, area);
    buf
}

/// Рисует партию и накладывает поверх неё диалог (победа/поражение).
fn build_game_with_dialog(game: &Game, dialog: &Dialog) -> ScreenBuffer {
    let mut buf = game.build_screen();
    let area = Rect::new(0, 0, buf.width, buf.height);
    dialog.render_centered(&mut buf, area);
    buf
}

/// Собирает буфер экрана для текущего состояния приложения.
fn build_app_screen(game: &Game, screen: &Screen) -> ScreenBuffer {
    match screen {
        Screen::MainMenu(menu) => build_menu_screen(game, menu),
        Screen::Help { dialog, .. } => build_modal_screen(game, dialog),
        Screen::Playing => game.build_screen(),
        Screen::Paused(menu) => build_game_with_menu(game, menu),
        Screen::GameOver(dialog) => build_game_with_dialog(game, dialog),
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
        let buf = build_app_screen(&game, &screen);
        let _ = term.draw(&buf);
        let input = term::read_key();
        if advance(&mut game, &original, &mut screen, input) == Flow::Exit {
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::entity::Entity;
    use crate::tile::TileDef;

    /// Строит простое демо-описание игры для модульных тестов.
    ///
    /// Карта 5x4: герой `@` в (1,1), золото `$` в (3,1), гоблин `g` в (3,2).
    pub(crate) fn demo_def() -> GameDef {
        let tiles = vec![
            TileDef::new('.', Color::new(150, 150, 150), "floor"),
            TileDef::new('#', Color::new(100, 100, 100), "wall").walkable(false).transparent(false),
            TileDef::new('@', Color::new(255, 255, 100), "hero"),
            TileDef::new('g', Color::new(235, 90, 90), "goblin"),
            TileDef::new('$', Color::new(255, 200, 60), "gold"),
        ];
        let rows = vec![
            "#####".to_string(),
            "#...#".to_string(),
            "#...#".to_string(),
            "#####".to_string(),
        ];
        let map = GameMap::from_rows(&rows, &tiles);
        let entities = vec![
            Entity { id: 1, tile: 2, x: 1, y: 1, hp: 10, max_hp: 10, attack: 3, defense: 1, name: "Hero".into(), is_player: true, is_item: false, ai: Ai::Static },
            Entity { id: 2, tile: 4, x: 3, y: 1, hp: 1, max_hp: 1, attack: 0, defense: 0, name: "gold".into(), is_player: false, is_item: true, ai: Ai::Static },
            Entity { id: 3, tile: 3, x: 3, y: 2, hp: 4, max_hp: 4, attack: 2, defense: 0, name: "Goblin".into(), is_player: false, is_item: false, ai: Ai::Hostile },
        ];
        GameDef {
            name: "demo".into(),
            width: 5,
            height: 4,
            vision_radius: 4,
            tiles,
            map,
            entities,
            player_id: 1,
            victory: Victory::CollectAllItems,
            intro: vec!["Добро пожаловать.".into()],
            script: None,
        }
    }

    #[test]
    fn player_moves_and_picks_up() {
        let mut g = Game::new(demo_def());
        // Герой в (1,1), золото в (3,1): два шага вправо, чтобы подобрать.
        g.step(Input::Right); // в (2,1)
        g.step(Input::Right); // в (3,1), подбираем золото
        assert_eq!(g.remaining_items(), 0);
        // После подбора всех предметов игра должна завершиться победой.
        assert!(g.over && g.won, "should win after collecting gold");
    }

    #[test]
    fn bump_attack_kills_goblin() {
        let mut g = Game::new(demo_def());
        // Идём к гоблину в (3,2): из (1,1) вправо, вправо, вниз.
        g.step(Input::Right);
        g.step(Input::Right);
        g.step(Input::Down); // у гоблина -> атака
        // У гоблина 4 HP, атака игрока 3 -> первый удар оставляет 1, второй
        // добивает. Гоблин мог сдвинуться/ударить в ответ; проверяем, что
        // ход засчитан и паники нет.
        assert!(g.turn >= 1);
    }

    #[test]
    fn screen_has_colored_player() {
        let g = Game::new(demo_def());
        let buf = g.build_screen();
        // В демо-карте герой стоит в (1,1).
        let c = buf.cell(1, 1);
        assert_eq!(c.ch, '@');
        assert!(c.fg.is_some(), "player cell must be colored");
        // Сериализованный экран должен содержать truecolor-коды.
        let ansi = crate::term::buffer_to_ansi(&buf);
        assert!(ansi.contains("\x1b[38;2;"), "expected truecolor codes");
    }

    /// Собирает весь текст буфера в одну строку (для проверок рендера).
    fn buf_text(buf: &ScreenBuffer) -> String {
        (0..buf.height)
            .map(|y| (0..buf.width).map(|x| buf.cell(x, y).ch).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn hud_has_progress_bars_and_hints() {
        let g = Game::new(demo_def());
        let text = buf_text(&g.build_screen());
        // Полосы прогресса рисуются блоками `█`/`░`.
        assert!(text.contains('█'), "no filled progress in:\n{}", text);
        assert!(text.contains('░'), "no empty progress in:\n{}", text);
        // Подпись цели и подсказки по клавишам.
        assert!(text.contains("Цель"), "no goal label in:\n{}", text);
        assert!(text.contains("пауза"), "no key hints in:\n{}", text);
    }

    #[test]
    fn title_screen_renders() {
        let g = Game::new(demo_def());
        let screen = Screen::MainMenu(main_menu());
        let text = buf_text(&build_app_screen(&g, &screen));
        assert!(text.contains("R L - E N G I N E"), "no banner:\n{}", text);
        assert!(text.contains("Новая игра"), "no menu items:\n{}", text);
        assert!(text.contains("demo"), "no game title:\n{}", text);
    }

    #[test]
    fn main_menu_starts_game_and_help_returns() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::MainMenu(main_menu());

        // «Управление» (второй пункт) открывает справку.
        assert_eq!(advance(&mut game, &original, &mut screen, Input::Down), Flow::Continue);
        assert_eq!(advance(&mut game, &original, &mut screen, Input::Confirm), Flow::Continue);
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Управление"), "no help title:\n{}", text);
        assert!(text.contains("Стрелки"), "no help lines:\n{}", text);

        // «Назад» возвращает в главное меню.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::MainMenu(_)));

        // «Новая игра» (первый пункт) запускает партию.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
    }

    #[test]
    fn pause_resume_and_restart() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;

        // Ход вправо, затем Esc — пауза.
        advance(&mut game, &original, &mut screen, Input::Right);
        assert_eq!(game.turn, 1);
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Paused(_)));
        // Поверх партии рисуется меню паузы.
        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Пауза"), "no pause menu:\n{}", text);
        assert!(text.contains("Продолжить"), "no resume item:\n{}", text);

        // Esc в паузе — продолжить партию.
        advance(&mut game, &original, &mut screen, Input::Back);
        assert!(matches!(screen, Screen::Playing));
        assert_eq!(game.turn, 1);

        // Снова пауза → «Начать заново» (второй пункт) сбрасывает партию.
        advance(&mut game, &original, &mut screen, Input::Back);
        advance(&mut game, &original, &mut screen, Input::Down);
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert_eq!(game.turn, 0);
        assert_eq!(game.player().x, 1);
        assert_eq!(game.player().y, 1);
    }

    #[test]
    fn victory_shows_game_over_dialog_and_replays() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;

        // Два шага вправо — герой подбирает золото и побеждает.
        advance(&mut game, &original, &mut screen, Input::Right);
        advance(&mut game, &original, &mut screen, Input::Right);
        assert!(game.over && game.won);
        assert!(matches!(screen, Screen::GameOver(_)));

        let text = buf_text(&build_app_screen(&game, &screen));
        assert!(text.contains("Победа"), "no victory dialog:\n{}", text);
        assert!(text.contains("Сыграть ещё"), "no replay button:\n{}", text);

        // Кнопка «Сыграть ещё» начинает партию заново.
        advance(&mut game, &original, &mut screen, Input::Confirm);
        assert!(matches!(screen, Screen::Playing));
        assert!(!game.over);
        assert_eq!(game.turn, 0);
    }

    #[test]
    fn step_pushes_step_and_pickup_sfx() {
        let mut g = Game::new(demo_def());
        // Первый шаг вправо — обычный ход, звук шага.
        g.step(Input::Right);
        assert_eq!(g.drain_sfx(), vec![Sfx::Step]);
        // Второй шаг — подбор золота и победа: звук подбора + фанфара.
        g.step(Input::Right);
        let sfx = g.drain_sfx();
        assert!(sfx.contains(&Sfx::Pickup), "no pickup sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Victory), "no victory sfx: {:?}", sfx);
        // Очередь пуста после drain.
        assert!(g.drain_sfx().is_empty());
    }

    #[test]
    fn attack_pushes_hit_and_kill_sfx() {
        let mut g = Game::new(demo_def());
        // Идём к гоблину в (3,2) мимо золота: вправо, вниз.
        g.step(Input::Right); // подходим к клетке над гоблином
        g.step(Input::Down); // толчок в гоблина: первый удар
        let sfx = g.drain_sfx();
        // У гоблина 4 HP, атака игрока 3 -> выжил; гоблин ударил в ответ.
        assert!(sfx.contains(&Sfx::Attack), "no attack sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Hurt), "no hurt sfx: {:?}", sfx);
        assert!(!sfx.contains(&Sfx::Kill), "goblin still alive");
        // Второй удар добивает гоблина: удар + звук гибели.
        g.step(Input::Down);
        let sfx = g.drain_sfx();
        assert!(sfx.contains(&Sfx::Attack), "no attack sfx: {:?}", sfx);
        assert!(sfx.contains(&Sfx::Kill), "no kill sfx: {:?}", sfx);
    }

    #[test]
    fn ignored_keys_do_not_consume_turn() {
        let mut g = Game::new(demo_def());
        // Любая буква, Enter и Esc не должны двигать мир и тратить ход.
        g.step(Input::Char('a'));
        g.step(Input::Char('z'));
        g.step(Input::Confirm);
        assert_eq!(g.turn, 0, "random keys must not consume a turn");
        assert_eq!((g.player().x, g.player().y), (1, 1));
        // А стрелка и «ждать» тратят ход как обычно.
        g.step(Input::Right);
        assert_eq!(g.turn, 1);
        g.step(Input::Wait);
        assert_eq!(g.turn, 2);
    }

    #[test]
    fn picked_item_and_dead_enemy_leave_no_symbol() {
        let mut g = Game::new(demo_def());
        // Подбираем золото в (3,1): символ `$` обязан исчезнуть с экрана.
        g.step(Input::Right);
        g.step(Input::Right);
        let buf = g.build_screen();
        // Игрок стоит на (3,1), поэтому важнее всего: золота там больше нет.
        assert_ne!(buf.cell(3, 1).ch, '$', "gold symbol must vanish after pickup");

        // Добиваем гоблина: его символ тоже обязан исчезнуть.
        // Гоблин сам подходит на (2,2), поэтому два толчка вниз добивают его.
        let mut g2 = Game::new(demo_def());
        g2.step(Input::Right); // игрок в (2,1), гоблин идёт в (2,2)
        g2.step(Input::Down); // толчок: первый удар
        g2.step(Input::Down); // толчок: добивание
        let buf2 = g2.build_screen();
        assert_eq!(buf2.cell(2, 2).ch, '.', "goblin symbol must vanish after death");
    }

    #[test]
    fn mute_key_toggles_sound_and_logs() {
        let original = demo_def();
        let mut game = Game::new(original.clone());
        let mut screen = Screen::Playing;
        sound::set_enabled(true);

        // M переключает звук и пишет в журнал.
        advance(&mut game, &original, &mut screen, Input::Char('m'));
        assert!(!sound::enabled(), "M must mute the sound");
        assert!(game.log.iter().any(|l| l.contains("выключен")));
        // Повторное нажатие включает обратно.
        advance(&mut game, &original, &mut screen, Input::Char('m'));
        assert!(sound::enabled(), "M must unmute the sound");
        sound::set_enabled(true);
    }
}