-- script_demo.lua — пример игровой логики на Lua для rl_engine.
--
-- Движок порождает события и вызывает одноимённые функции этого файла,
-- передавая им таблицу `world` (состояние игры + API действий). Здесь
-- показаны все основные события и приёмы: условия, циклы, функции,
-- чтение сущностей, спавн, изменение характеристик, сообщения и звуки.

-- Счётчик убийств — обычная переменная модуля Lua (живёт всю партию).
local kills = 0

-- Вспомогательная функция: свободна ли клетка (на ней нет сущностей).
-- Проходит по списку живых сущностей из world.entities.
local function cell_free(world, x, y)
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.x == x and e.y == y then
            return false
        end
    end
    return true
end

-- Начало игры: стартовое сообщение.
function on_start(world)
    world.say("Скрипт активен. Ход: " .. world.turn)
    world.say("Цель: собрать золото. Осталось: " .. world.items_left)
end

-- Подбор предмета: за золото подземелье «мстит» — спавнит гоблина рядом
-- с игроком на первую свободную проходимую клетку.
function on_pickup(world, item, x, y)
    if item ~= "Gold" then
        return
    end
    world.say("Золотая лихорадка! Из тени появляется гоблин...")
    world.sfx("kill")
    for dx = -1, 1 do
        for dy = -1, 1 do
            if (dx ~= 0 or dy ~= 0) then
                local nx, ny = world.player.x + dx, world.player.y + dy
                if world.walkable(nx, ny) and cell_free(world, nx, ny) then
                    world.spawn({
                        tile = "goblin",
                        x = nx, y = ny,
                        hp = 3, attack = 2, defense = 0,
                        hostile = true,
                    })
                    return -- достаточно одного гоблина
                end
            end
        end
    end
end

-- Гибель сущности: считаем убийства гоблинов.
function on_kill(world, victim, x, y)
    if victim == "Goblin" then
        kills = kills + 1
        world.say("Гоблин повержен! Всего убито: " .. kills)
    end
end

-- Конец полного хода: каждые 10 ходов напоминаем, сколько золота осталось.
function on_turn(world)
    if world.turn % 10 == 0 then
        world.say("Ход " .. world.turn .. ". Золота осталось: " .. world.items_left)
    end
end

-- Конец игры: финальное слово в зависимости от исхода.
function on_end(world, won)
    if won then
        world.say("Победа! Убито гоблинов: " .. kills)
        world.sfx("victory")
    else
        world.say("Поражение... Убито гоблинов: " .. kills)
        world.sfx("defeat")
    end
end