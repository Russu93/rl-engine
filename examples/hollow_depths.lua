-- hollow_depths.lua — игровая логика «Полых Глубин».
--
-- Что здесь происходит:
--   * пять зон с собственными правилами: лава жжёт, алтари лечат;
--   * заклинание «огненный шар» (клавиша f) с восстановимыми зарядами;
--   * босс «Владыка Бездны» с двумя фазами: на половине здоровья он
--     впадает в ярость (+сила атаки) и призывает подмогу раз в 10 ходов;
--   * за каждую поднятую реликвию подземелье посылает волну врагов;
--   * каждые 10 убийств Глубины даруют герою +1 к силе;
--   * справка по клавишам на `h`.
--
-- Стиль: состояние партии и помощники — локальные, глобальны только
-- обработчики событий (их ищет VM).

-- ============================================================================
--  Состояние партии
-- ============================================================================

local state = {
    kills = 0,          -- всего убито (в том числе от заклинания)
    spell_charges = 3,  -- заряды огненного шара
    spell_max = 3,
    spell_cost = 3,     -- зарядов на каст
    lord_id = nil,      -- id Владыки Бездны (ищется в on_start)
    lord_fury = false,  -- включена ли вторая фаза
    zone = nil,         -- имя текущей зоны (для сообщений о переходе)
    altars = {},        -- уже использованные алтари: "x,y" -> true
    relics_taken = 0,   -- сколько реликвий поднято (триггер волн)
    gift_at = 0,        -- сколько убийств было при последней награде
}

-- Радиус и урон огненного шара.
local SPELL_RADIUS = 2
local SPELL_DAMAGE = 7

-- ============================================================================
--  Зоны: координатные прямоугольники из hollow_depths.rgl
-- ============================================================================

local ZONES = {
    { name = "Лагерь разведки",        x0 = 2,  y0 = 2,  x1 = 24, y1 = 16 },
    { name = "Лавовые недра",          x0 = 30, y0 = 2,  x1 = 60, y1 = 16 },
    { name = "Тронная зала Владыки",   x0 = 66, y0 = 2,  x1 = 93, y1 = 20 },
    { name = "Затопленные катакомбы",  x0 = 2,  y0 = 24, x1 = 24, y1 = 41 },
    { name = "Мшистая пещера",         x0 = 30, y0 = 24, x1 = 93, y1 = 41 },
}

-- ============================================================================
--  Помощники (локальные — событиями не являются)
-- ============================================================================

-- Имя зоны, в которой находится точка, или nil.
local function zone_at(x, y)
    for i = 1, #ZONES do
        local z = ZONES[i]
        if x >= z.x0 and x <= z.x1 and y >= z.y0 and y <= z.y1 then
            return z.name
        end
    end
    return nil
end

-- Найти сущность по имени в снимке мира.
local function find_by_name(world, name)
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.name == name then
            return e
        end
    end
    return nil
end

-- Первая свободная соседняя клетка (в радиусе 1..2) — для спавна подмоги.
local function free_neighbour(world, cx, cy)
    for r = 1, 2 do
        for dy = -r, r do
            for dx = -r, r do
                local nx, ny = cx + dx, cy + dy
                if world.walkable(nx, ny) then
                    local busy = false
                    for i = 1, #world.entities do
                        local e = world.entities[i]
                        if e.x == nx and e.y == ny then
                            busy = true
                            break
                        end
                    end
                    if not busy then
                        return nx, ny
                    end
                end
            end
        end
    end
    return nil
end

-- Сколько записей в таблице-множестве (для итогов).
local function count_entries(set)
    local n = 0
    for _ in pairs(set) do
        n = n + 1
    end
    return n
end

-- Наборы подкреплений: кого посылает каждая зона.
local REINFORCEMENTS = {
    ["Лагерь разведки"]        = { tile = "rat",      name = "GiantRat",  hp = 6,  attack = 3, defense = 0 },
    ["Лавовые недра"]          = { tile = "imp",      name = "LavaImp",   hp = 10, attack = 5, defense = 1 },
    ["Тронная зала Владыки"]   = { tile = "guard",    name = "TombGuard", hp = 18, attack = 6, defense = 3 },
    ["Затопленные катакомбы"]  = { tile = "drowned",  name = "Drowned",   hp = 12, attack = 4, defense = 1 },
    ["Мшистая пещера"]         = { tile = "skeleton", name = "Skeleton",  hp = 11, attack = 5, defense = 2 },
}

-- ============================================================================
--  Событие: начало партии
-- ============================================================================

function on_start(world)
    -- Запоминаем id босса: он понадобится для смены силы во второй фазе.
    local lord = find_by_name(world, "AbyssLord")
    if lord then
        state.lord_id = lord.id
    end
    state.zone = zone_at(world.player.x, world.player.y)

    world.say("Полые Глубины принимают вас. Спуск начат.")
    world.say("Предметов осталось: " .. world.items_left ..
              ". Врагов вокруг: " .. world.hostiles_left .. ".")
    world.say("f — огненный шар (" .. state.spell_charges .. "/" ..
              state.spell_max .. "), h — справка.")
end

-- ============================================================================
--  Событие: нажатие клавиши (не тратит ход)
-- ============================================================================

function on_key(world, key)
    if key == "char:h" then
        world.say("— Справка —")
        world.say("Стрелки или hjkl — ход и атака (толчок в врага = удар).")
        world.say("f — огненный шар: " .. SPELL_DAMAGE .. " урона в радиусе " ..
                  SPELL_RADIUS .. ", заряды " .. state.spell_charges .. "/" ..
                  state.spell_max .. " (восстанавливается со временем).")
        world.say("+ — алтарь лечит вас один раз; % — лава жжёт каждый шаг.")
        world.say("Esc — пауза, M — звук, . — пропустить ход.")
        world.sfx("menu_move")
        return
    end

    if key == "char:f" then
        if state.spell_charges < state.spell_cost then
            world.say("Зарядов не хватает (" .. state.spell_charges .. "/" ..
                      state.spell_cost .. "). Ждите — часть восстановится.")
            world.sfx("menu_move")
            return
        end
        state.spell_charges = state.spell_charges - state.spell_cost
        world.sfx("spell")
        world.say("Огненный шар вспыхивает вокруг вас!")

        -- Бьём всех врагов в радиусе: движок применяет команды после
        -- обработчика, поэтому hp читаем из снимка мира.
        local px, py = world.player.x, world.player.y
        local hit = 0
        for i = 1, #world.entities do
            local e = world.entities[i]
            if e.hostile then
                local dx, dy = e.x - px, e.y - py
                if dx * dx + dy * dy <= SPELL_RADIUS * SPELL_RADIUS then
                    world.set_hp(e.id, e.hp - SPELL_DAMAGE)
                    hit = hit + 1
                    if e.hp - SPELL_DAMAGE <= 0 then
                        -- Прямое попадание убивает: считаем и озвучиваем сами
                        -- (on_kill приходит только от удара в бою).
                        state.kills = state.kills + 1
                        world.say("  " .. e.name .. " сгорает дотла!")
                    end
                end
            end
        end
        if hit == 0 then
            world.say("  Шар проходит сквозь пустоту...")
        else
            world.say("  Пламенем охвачено врагов: " .. hit .. ".")
        end
    end
end

-- ============================================================================
--  Событие: игрок сдвинулся (переход между зонами)
-- ============================================================================

function on_move(world, x, y)
    local z = zone_at(x, y)
    if z and z ~= state.zone then
        state.zone = z
        world.say("— Вы входите в зону: " .. z .. " —")
        world.sfx("menu_move")
    end
end

-- ============================================================================
--  Событие: игрок вступил на клетку (лава, алтарь)
-- ============================================================================

function on_enter_tile(world, tile, x, y)
    -- Лава жжёт каждый шаг: снимаем по 2 здоровья (но не убиваем на месте).
    if tile == "lava" then
        local p = world.player
        if p.hp > 3 then
            world.set_hp(p.id, p.hp - 2)
            world.say("Лава обжигает ноги: -2 здоровья.")
            world.sfx("hurt")
        end
        return
    end

    -- Алтарь лечит один раз: дальше клетка остаётся просто полом.
    if tile == "altar" then
        local key = x .. "," .. y
        if state.altars[key] then
            return
        end
        state.altars[key] = true
        local p = world.player
        local healed = math.min(8, p.max_hp - p.hp)
        if healed > 0 then
            world.set_hp(p.id, p.hp + healed)
            world.say("Алтарь льёт на вас свет: +" .. healed .. " здоровья.")
        else
            world.say("Алтарь отзывается теплом, но раны уже затянуты.")
        end
        world.sfx("victory")
    end
end

-- ============================================================================
--  Событие: подобран предмет (реликвии вызывают волну врагов)
-- ============================================================================

function on_pickup(world, item, x, y)
    if item == "Relic" then
        state.relics_taken = state.relics_taken + 1
        world.say("Реликвия (" .. state.relics_taken ..
                  ") в котомке. Глубины присылают кару!")
        world.sfx("kill")
        -- Волна: два существа рядом с героем, тип зависит от зоны.
        local zone = zone_at(world.player.x, world.player.y)
        local spec = REINFORCEMENTS[zone] or REINFORCEMENTS["Мшистая пещера"]
        for _ = 1, 2 do
            local nx, ny = free_neighbour(world, world.player.x, world.player.y)
            if nx then
                world.spawn({
                    tile = spec.tile, x = nx, y = ny, name = spec.name,
                    hp = spec.hp, attack = spec.attack, defense = spec.defense,
                    hostile = true,
                })
            end
        end
        return
    end

    if item == "Potion" then
        local p = world.player
        world.set_hp(p.id, p.hp + 4)
        world.say("Зелье в котомке — тепло разливается по жилам (+4).")
    elseif item == "Crown" or item == "Amulet" or item == "Chalice" then
        world.say("Древний артефакт «" .. item .. "» отзывается в котомке!")
        world.sfx("victory")
    end
end

-- ============================================================================
--  Событие: сущность погибла в бою
-- ============================================================================

function on_kill(world, victim, x, y)
    state.kills = state.kills + 1
    world.say(victim .. " повержен! Всего убито: " .. state.kills .. ".")

    -- Каждые 10 убийств Глубины даруют +1 к силе героя.
    if state.kills - state.gift_at >= 10 then
        state.gift_at = state.kills
        world.set_attack(world.player.id, world.player.attack + 1)
        world.say("Кровь Глубин: ваша сила растёт (" ..
                  (world.player.attack + 1) .. ").")
        world.sfx("victory")
    end
end

-- ============================================================================
--  Событие: герой получил урон
-- ============================================================================

function on_hurt(world, damage, attacker)
    local p = world.player
    if p.hp > 0 and p.hp <= p.max_hp / 4 then
        world.say("Раны глубоки (" .. p.hp .. "/" .. p.max_hp ..
                  ") — ищите алтарь (+) или отступайте.")
    end
end

-- ============================================================================
--  Событие: конец хода (босс, заряды, подмога)
-- ============================================================================

function on_turn(world)
    -- Заряды заклинания восстанавливаются каждые 12 ходов.
    if world.turn % 12 == 0 and state.spell_charges < state.spell_max then
        state.spell_charges = state.spell_charges + 1
        world.say("Тепло Глубин вернуло заряд (" .. state.spell_charges ..
                  "/" .. state.spell_max .. ").")
    end

    -- Босс: вторая фаза на половине здоровья.
    if not state.lord_id then
        return
    end
    local lord = nil
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.id == state.lord_id then
            lord = e
            break
        end
    end
    if not lord then
        return -- босс погиб, фаза не нужна
    end

    if not state.lord_fury and lord.hp * 2 <= lord.max_hp then
        state.lord_fury = true
        world.set_attack(lord.id, lord.attack + 4)
        world.say("Владыка Бездны впадает в ЯРОСТЬ! Его сила растёт.")
        world.sfx("kill")
        return
    end

    -- Во второй фазе раз в 10 ходов босс призывает нетопыря.
    if state.lord_fury and world.turn % 10 == 0 then
        local nx, ny = free_neighbour(world, lord.x, lord.y)
        if nx then
            world.spawn({
                tile = "bat", x = nx, y = ny, name = "VoidBat",
                hp = 7, attack = 5, defense = 0, hostile = true,
            })
            world.say("Владыка взывает к тьме — из пролома вылетает нетопырь.")
            world.sfx("spell")
        end
    end
end

-- ============================================================================
--  Событие: партия окончена
-- ============================================================================

function on_end(world, won)
    local items = 27 - world.items_left
    if won then
        world.say("ПОБЕДА! Все предметы собраны. Убито: " .. state.kills ..
                  ". Ходов: " .. world.turn .. ".")
        world.say("Реликвий поднято: " .. state.relics_taken ..
                  ". Алтарей освещено: " .. count_entries(state.altars) .. ".")
        world.sfx("victory")
    else
        world.say("ПОРАЖЕНИЕ. Убито: " .. state.kills ..
                  ". Собрано предметов: " .. items .. " из 27.")
        world.sfx("defeat")
    end
end
