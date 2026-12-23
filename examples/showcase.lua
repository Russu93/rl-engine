-- showcase.lua — игровая логика «Витрины возможностей».
--
-- Показательный пример: здесь используются ВСЕ 17 событий движка:
--   on_start, on_key, on_move, on_enter_tile, on_wait, on_pickup, on_attack,
--   on_kill, on_despawn, on_hurt, on_open_door, on_equip, on_drink, on_drop,
--   on_use_scroll, on_turn, on_end.
--
-- Стиль: состояние и помощники — локальные, глобальны только обработчики
-- (их ищет VM).

local state = {
    kills = 0,    -- сколько врагов повержено
    scrolls = 0,  -- сколько свитков прочитано
    items = 0,    -- сколько предметов подобрано
    steps = 0,    -- сколько шагов сделано
}

-- Событие 1: старт партии.
function on_start(world)
    state.kills = 0
    state.scrolls = 0
    state.items = 0
    state.steps = 0
    world.say("Витрина возможностей открыта. Врагов: " .. world.hostiles_left .. ".")
    world.say("Справка по управлению — клавиша h.")
end

-- Событие 2: любая клавиша (справка на h).
function on_key(world, key)
    if key == "char:h" then
        world.say("— Справка —")
        world.say("Стрелки/hjkl — ход и удар, 1..9 — быстрые слоты.")
        world.say("I — инвентарь, E — экипировка, P — зелья, D — выброс, C — характеристики.")
        world.say("Свитки: огненный шар, лечение, телепорт — из инвентаря или 1..9.")
    end
end

-- Событие 3: шаг игрока.
function on_move(world, x, y)
    state.steps = state.steps + 1
end

-- Событие 4: игрок вступил на клетку — поверхности звучат по-разному.
function on_enter_tile(world, tile, x, y)
    if tile == "water" then
        world.say("Вода хлюпает под ногами.")
        world.sfx("step_wet")
    elseif tile == "grass" then
        world.sfx("step_soft")
    end
end

-- Событие 5: пропуск хода.
function on_wait(world)
    world.say("Вы ждёте. Идёт ход " .. world.turn .. ".")
end

-- Событие 6: подбор предмета.
function on_pickup(world, item, x, y)
    state.items = state.items + 1
    world.say("Подобрано: " .. item .. " (всего " .. state.items .. ").")
end

-- Событие 7: атака (виден и удар героя, и удар монстра).
function on_attack(world, attacker, target, damage)
    if attacker == "Hero" then
        world.say("Удар по " .. target .. ": " .. damage .. " урона.")
    end
end

-- Событие 8: гибель сущности.
function on_kill(world, victim, x, y)
    state.kills = state.kills + 1
    world.say("Повержен " .. victim .. "! Всего убито: " .. state.kills .. ".")
    if state.kills == 3 then
        world.say("Три победы — подземелье дарует вам силу!")
        world.sfx("victory")
    end
end

-- Событие 9: сущность убрана скриптом (здесь не вызывается — для полноты API).
function on_despawn(world, id, name)
    world.say("Сущность " .. name .. " (#" .. id .. ") исчезла.")
end

-- Событие 10: игрок получил урон.
function on_hurt(world, damage, attacker)
    world.say(attacker .. " ранит вас на " .. damage .. ".")
end

-- Событие 11: открыта запертая дверь.
function on_open_door(world, lock, x, y)
    world.say("Замок «" .. lock .. "» открыт в (" .. x .. ", " .. y .. ").")
end

-- Событие 12: предмет надет.
function on_equip(world, item, slot)
    world.say("Надето: " .. item .. " (" .. slot .. ").")
end

-- Событие 13: зелье выпито.
function on_drink(world, item, heal)
    world.say("Выпито: " .. item .. " (+" .. heal .. " HP).")
end

-- Событие 14: предмет выброшен.
function on_drop(world, item, count, x, y)
    world.say("Выброшено: " .. item .. " ×" .. count .. " в (" .. x .. ", " .. y .. ").")
end

-- Событие 15: свиток-заклинание использовано.
function on_use_scroll(world, item, effect)
    state.scrolls = state.scrolls + 1
    world.say("Свиток «" .. item .. "»: " .. effect .. ".")
end

-- Событие 16: конец полного хода — раз в 10 ходов сводка.
function on_turn(world)
    if world.turn % 10 == 0 then
        world.say("Ход " .. world.turn .. ": врагов осталось " .. world.hostiles_left ..
            ", предметов: " .. world.items_left .. ".")
    end
end

-- Событие 17: конец партии.
function on_end(world, won)
    if won then
        world.say("Победа! Убито: " .. state.kills .. ", свитков прочитано: " ..
            state.scrolls .. ", предметов собрано: " .. state.items .. ".")
    else
        world.say("Поражение. Убито: " .. state.kills .. ".")
    end
end
