-- bone_king.lua — логика «Склепа Костяного Короля» из гайда первого проекта.
--
-- Обработчики событий — глобальные функции, всё остальное — local.
-- Скрипт не меняет мир напрямую: world.say / world.spawn / world.set_hp
-- складывают команды в очередь, движок применяет их после возврата.

local state = {
    gold = 0,
    healed = 0,
    kills = 0,
    saw_moss = false,
    saw_water = false,
    relic_taken = false,
}

-- Свободна ли клетка: в пределах карты, проходима и никем не занята.
local function cell_free(world, x, y)
    if not world.walkable(x, y) then
        return false
    end
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.x == x and e.y == y then
            return false
        end
    end
    return true
end

function on_start(world)
    world.say("Склеп Костяного Короля открывает двери. Удачи!")
end

-- Первый шаг по новой поверхности — короткая подсказка и её звук.
-- Дальше по этой поверхности герой идёт молча (журнал не засоряется).
function on_enter_tile(world, tile, x, y)
    if tile == "moss" and not state.saw_moss then
        state.saw_moss = true
        world.say("Мягкий мох глушит шаги.")
        world.sfx("step_soft")
    elseif tile == "water" and not state.saw_water then
        state.saw_water = true
        world.say("Ледяная вода хлюпает под сапогами.")
        world.sfx("step_wet")
    end
end

function on_pickup(world, item, x, y)
    if item == "Gold" then
        state.gold = state.gold + 1
        world.say("Золото взято (всего: " .. state.gold .. ").")
    elseif item == "Potion" then
        state.healed = state.healed + 1
        world.set_hp(world.player.id, world.player.hp + 4)
        world.say("Зелье шипит и затягивает раны: +4 здоровья.")
        world.sfx("pickup")
    elseif item == "Relic" then
        state.relic_taken = true
        world.say("Реликвия взята! Склеп в ярости — стражи уже рядом.")
        world.sfx("kill")
        -- Из тени выходят два стража: спавним в соседних свободных клетках.
        local spawned = 0
        for _, d in ipairs({ {1, 0}, {-1, 0}, {0, 1}, {0, -1}, {1, 1}, {-1, 1}, {1, -1}, {-1, -1} }) do
            if spawned >= 2 then break end
            local nx, ny = world.player.x + d[1], world.player.y + d[2]
            if cell_free(world, nx, ny) then
                world.spawn({
                    tile = "skeleton", name = "Skeleton",
                    x = nx, y = ny,
                    hp = 4, attack = 2, defense = 0, hostile = true,
                })
                spawned = spawned + 1
            end
        end
    end
end

function on_kill(world, victim, x, y)
    if victim == "Skeleton" then
        state.kills = state.kills + 1
        world.say("Скелет рассыпался. Повержено: " .. state.kills .. ".")
        if state.kills == 3 then
            world.set_attack(world.player.id, world.player.attack + 1)
            world.say("Ярость боя: атака героя выросла!")
        end
    end
end

-- Буквенные команды: char:h не двигает героя и не тратит ход.
function on_key(world, key)
    if key == "char:h" then
        world.say("Подсказка: толкай скелета, чтобы бить; «.» — пропуск хода; Esc — пауза.")
    end
end

function on_end(world, won)
    if won then
        world.say("Победа! Золото: " .. state.gold .. ", зелий: " .. state.healed .. ".")
        world.sfx("victory")
    else
        world.say("Поражение... Склеп остался при своём золоте.")
        world.sfx("defeat")
    end
end
