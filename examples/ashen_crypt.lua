-- ashen_crypt.lua — сложная игровая логика на Lua для rl_engine.
--
-- Демонстрирует ВСЕ события и весь API мира движка:
--   события:  on_start, on_turn, on_move, on_enter_tile, on_wait, on_key,
--             on_pickup, on_attack, on_kill, on_despawn, on_hurt, on_end;
--   API:      world.tile / walkable / say / sfx / spawn / despawn /
--             set_hp / set_attack / set_defense.
--
-- Скрипт написан в «модульном» стиле (пункт дорожной карты 22): состояние
-- партии — локальная таблица, вспомогательные функции — локальные, ничего
-- не засоряет глобальную область VM.

-- ============================================================================
-- Состояние партии (живёт всю игру; обнуляется при старте новой партии).
-- ============================================================================
local state = {
    kills = 0,           -- убито врагов
    steps = 0,           -- сделано шагов
    spell_charges = 3,   -- заряды заклинания «пепельный огонь»
    boss_enraged = false,-- босс впадает в ярость на половине HP
}

-- ============================================================================
-- Вспомогательные функции (модульность Lua: локальные, не глобальные).
-- ============================================================================

-- Найти первую живую сущность с данным именем (или nil).
local function find_entity(world, name)
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.name == name then
            return e
        end
    end
    return nil
end

-- Свободна ли клетка (на ней нет ни одной сущности).
local function cell_free(world, x, y)
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.x == x and e.y == y then
            return false
        end
    end
    return true
end

-- Заспавнить врага на первую свободную проходимую клетку рядом с игроком.
-- Использует world.walkable + world.spawn (API мира).
local function spawn_near(world, tile, hp, attack, defense)
    for dx = -1, 1 do
        for dy = -1, 1 do
            if dx ~= 0 or dy ~= 0 then
                local nx, ny = world.player.x + dx, world.player.y + dy
                if world.walkable(nx, ny) and cell_free(world, nx, ny) then
                    world.spawn({
                        tile = tile, x = nx, y = ny,
                        hp = hp, attack = attack, defense = defense,
                        hostile = true,
                    })
                    return true
                end
            end
        end
    end
    return false
end

-- ============================================================================
-- Собственно обработчики событий. Имена функций = имена событий движка.
-- ============================================================================

-- Начало партии.
function on_start(world)
    world.say("Пепельный Склеп пробуждается. Ход: " .. world.turn)
    world.say("Реликвий: " .. world.items_left .. ". Врагов: " .. world.hostiles_left)
    world.say("Клавиши: h — подсказка, f — заклинание, i — статус.")
end

-- Хук ввода: видит ВСЕ клавиши (пункт дорожной карты 24). Буквенные команды
-- не тратят ход, поэтому здесь безопасны подсказки/заклинание/статус.
-- Клавиши движения (up/down/...) и wait обрабатывает движок — их игнорируем.
function on_key(world, key)
    if key == "char:h" then
        world.say("Цель: собрать все реликвии (*). Лава жжёт, вода лечит, святилище исцеляет.")

    elseif key == "char:i" then
        -- Статус: демонстрируем world.tile (имя тайла под игроком).
        local p = world.player
        world.say(string.format(
            "HP %d/%d · атака %d · защита %d · реликвий %d · врагов %d",
            p.hp, p.max_hp, p.attack, p.defense, world.items_left, world.hostiles_left))
        world.say("Вы стоите на: " .. tostring(world.tile(p.x, p.y)))
        world.say("Зарядов заклинания: " .. state.spell_charges)

    elseif key == "char:f" then
        -- Заклинание «пепельный огонь»: урон первому врагу, лимит зарядов.
        if state.spell_charges <= 0 then
            world.say("Заряды заклинания кончились.")
            return
        end
        local target = nil
        for i = 1, #world.entities do
            local e = world.entities[i]
            if e.hostile then target = e; break end
        end
        if not target then
            world.say("Вокруг нет врагов — заклинание рассеивается.")
            return
        end
        state.spell_charges = state.spell_charges - 1
        world.sfx("spell")
        world.say("Пепельный огонь опаливает " .. target.name .. " (-5 HP)!")
        world.set_hp(target.id, target.hp - 5)
    end
    -- Прочие клавиши (движение, wait, m, -, +, Esc) не трогаем.
end

-- Игрок сдвинулся: считаем шаги.
function on_move(world, x, y)
    state.steps = state.steps + 1
end

-- Игрок вступил на клетку (пункт дорожной карты 18): реакция на поверхность.
-- Звуки шага (step/step_soft/step_wet) движок играет сам по Surface тайла.
function on_enter_tile(world, tile, x, y)
    local p = world.player
    if tile == "water" then
        if p.hp < p.max_hp then
            world.set_hp(p.id, p.hp + 1)
            world.say("Холодная вода исцеляет вас на 1 HP.")
        end
    elseif tile == "lava" then
        world.set_hp(p.id, p.hp - 2)
        world.say("Лава обжигает ноги! -2 HP.")
        world.sfx("hurt")
    elseif tile == "shrine" then
        world.set_hp(p.id, p.max_hp)
        world.say("Святилище полностью восстанавливает ваше здоровье.")
        world.sfx("spell")
    elseif tile == "moss" then
        -- Периодическая атмосферная реплика (мох — тихий шаг).
        if state.steps % 7 == 0 then
            world.say("Вы бесшумно скользите по мху...")
        end
    end
end

-- Игрок пропустил ход (пункт дорожной карты 18).
function on_wait(world)
    world.sfx("wait")
    world.say("Вы замираете и прислушиваетесь к тишине склепа...")
end

-- Подобран предмет: Склеп мстит за каждую реликвию — спавнит гоблина.
function on_pickup(world, item, x, y)
    if item ~= "Relic" then
        return
    end
    world.say("Реликвия подобрана! Тьма гневается... Осталось: " .. world.items_left)
    world.sfx("pickup")
    spawn_near(world, "goblin", 6, 3, 1)
end

-- Атака: краткие боевые реплики (атакующий/цель — имена, урон — число).
function on_attack(world, attacker, target, damage)
    if attacker == "Hero" then
        world.say("Вы поражаете " .. target .. " на " .. damage .. ".")
    elseif target == "Hero" then
        world.say(attacker .. " бьёт вас!")
    end
end

-- Гибель сущности: счётчик убийств; смерть босса рассеивает его слуг.
function on_kill(world, victim, x, y)
    if victim == "Goblin" or victim == "Wraith" then
        state.kills = state.kills + 1
        world.say(victim .. " повержен! Всего убито: " .. state.kills)
        world.sfx("kill")
    elseif victim == "AshenLord" then
        world.say("Пепельный Призрак пал! Его слуги растворяются в пепле...")
        world.sfx("victory")
        -- despawn помечает сущность мёртвой и шлёт событие on_despawn.
        for i = 1, #world.entities do
            local e = world.entities[i]
            if e.name == "Wraith" then
                world.despawn(e.id)
            end
        end
    end
end

-- Сущность убрана скриптом (пункт дорожной карты 18).
function on_despawn(world, id, name)
    world.say(name .. " исчезает из мира.")
end

-- Игрок получил урон: реагируем на сильные удары.
function on_hurt(world, damage, attacker)
    if damage >= 5 then
        world.say("Мощный удар (" .. attacker .. ")! -" .. damage .. " HP.")
    end
end

-- Конец полного хода: ярость босса и периодическая атмосфера.
function on_turn(world)
    if not state.boss_enraged then
        local boss = find_entity(world, "AshenLord")
        if boss and boss.hp <= boss.max_hp // 2 then
            state.boss_enraged = true
            world.say("Пепельный Призрак впадает в ЯРОСТЬ! (атака удвоена)")
            world.sfx("spell")
            -- Меняем характеристики босса и зовём подкрепление.
            world.set_attack(boss.id, boss.attack * 2)
            world.set_defense(boss.id, boss.defense + 1)
            spawn_near(world, "wraith", 8, 4, 1)
            spawn_near(world, "wraith", 8, 4, 1)
        end
    end
    if world.turn % 15 == 0 then
        world.say("Ход " .. world.turn .. ". Реликвий: " .. world.items_left ..
                 ", врагов: " .. world.hostiles_left)
    end
end

-- Конец игры: финальное слово по исходу.
function on_end(world, won)
    if won then
        world.say("ПОБЕДА! Все реликвии собраны. Убито врагов: " .. state.kills)
        world.sfx("victory")
    else
        world.say("Поражение... Склеп поглотил вас. Убито врагов: " .. state.kills)
        world.sfx("defeat")
    end
end