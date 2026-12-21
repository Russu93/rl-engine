-- inventory_script_demo.lua — скрипт, управляющий рюкзаком героя.
--
-- Показывает API инвентаря, экипировки и зелий из Lua (волна 2, пункт 19):
-- чтение состояния (world.inventory / world.equipment / world.potions) и
-- действия через очередь команд (world.equip / world.unequip / world.drink /
-- world.give / world.take / world.open_door).
--
-- Все действия — команды: они применяются движком после возврата обработчика,
-- поэтому состояние игры остаётся согласованным даже при ошибке скрипта.

-- Печатает содержимое рюкзака в игровой журнал.
local function inv_report(world)
    if world.inventory.used == 0 then
        world.say("Рюкзак пуст.")
        return
    end
    local parts = {}
    for i = 1, #world.inventory.items do
        local it = world.inventory.items[i]
        parts[#parts + 1] = it.name .. " x" .. it.count
    end
    world.say(
        "Рюкзак (" .. world.inventory.used .. "/" .. world.inventory.capacity ..
        "): " .. table.concat(parts, ", ")
    )
end

function on_start(world)
    world.say("Скрипт активен. [i] — рюкзак, [o] — открыть дверь справа, [u] — снять оружие.")
    inv_report(world)
end

-- Подбор предмета: показываем рюкзак, меч надеваем сами, ключом помечаем дверь.
function on_pickup(world, item, x, y)
    inv_report(world)
    if item == "Sword" then
        -- Команда equip применяется движком после обработчика, поэтому бонус
        -- атаки в этом же снимке ещё не виден — покажем его в on_turn.
        world.equip("Sword")
        world.say("Меч надет.")
    elseif item == "RedKey" or item == "BlueKey" then
        world.say("Ключ «" .. item .. "» у тебя — подойди к двери и жми [o].")
    end
end

-- Получен урон: на малом HP скрипт сам выпивает первое зелье из world.potions.
function on_hurt(world, damage, attacker)
    if world.player.hp <= 5 and #world.potions > 0 then
        local p = world.potions[1]
        world.say("Мало HP! Пью " .. p.name .. " (+" .. p.heal .. " HP)")
        world.drink(p.name)
    end
end

-- Убийство: за скелета скрипт выдаёт кость — предмет появляется в рюкзаке.
function on_kill(world, victim, x, y)
    if victim == "Skeleton" then
        world.give("Bone", 1)
        world.say("Кость добавлена в рюкзак.")
    end
end

-- Клавиши: [i] рюкзак, [o] открыть дверь справа, [u] снять оружие.
function on_key(world, key)
    if key == "char:i" then
        inv_report(world)
    elseif key == "char:o" then
        local x, y = world.player.x + 1, world.player.y
        world.say("Пробую открыть дверь в " .. x .. "," .. y)
        world.open_door(x, y)
    elseif key == "char:u" then
        if world.equipment.weapon then
            world.unequip("weapon")
            world.say("Оружие снято.")
        else
            world.say("Оружие не надето.")
        end
    end
end

-- Конец полного хода: снимок свежий, команды уже применены — можно печатать
-- текущие характеристики и бонусы экипировки.
function on_turn(world)
    if world.turn % 10 == 0 then
        world.say(
            "Ход " .. world.turn .. ". Атака: " .. world.player.attack ..
            " (бонус экипировки +" .. world.equipment.atk_bonus ..
            "), зелий: " .. #world.potions
        )
    end
end

-- Конец игры: итог и содержимое рюкзака.
function on_end(world, won)
    if won then
        world.say("Победа!")
        world.sfx("victory")
    else
        world.say("Поражение...")
        world.sfx("defeat")
    end
    inv_report(world)
end
