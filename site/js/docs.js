/* Сгенерировано site/tools/build_docs.py — не править вручную. */
const DOCS_PAGES = [
  {
    id: "getting-started",
    icon: "🚪",
    title: "Зал Входа",
    subtitle: "быстрый старт",
    html: `
      <p>От пустой папки до запущенной игры — за пару минут.</p>
      <h2>📦 Что понадобится</h2>
      <div class="table-wrap"><table>
<tr><th>Артефакт</th><th>Требование</th></tr>
<tr><td>Rust (rustup + cargo)</td><td>свежий; проверено на 1.100 — <strong>только для сборки</strong></td></tr>
<tr><td>Терминал</td><td>настоящий TTY (iTerm, Terminal.app, kitty, alacritty…)</td></tr>
<tr><td>ОС</td><td>macOS / Linux / Windows (терминал с ANSI truecolor)</td></tr>
</table></div>
      <div class="callout gold"><div class="callout-icon">💡</div><p><code>cargo</code> не найден — добавьте <code>~/.cargo/bin</code> в <code>PATH</code> и откройте новый терминал. <strong>Windows без Rust:</strong> возьмите готовые <code>bin/windows/rl-launcher.exe</code> и <code>bin/windows/rlc.exe</code> — команды <code>check</code>, <code>run</code>, <code>pack</code> и запуск готовых игр работают без сборки.</p></div>
      <h2>🛠 Шаг 1. Собрать движок</h2>
      <p>Из корня <code>rl-engine</code>:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>cargo build --release</code></pre></div>
      <p>Появятся компилятор <code>target/release/rlc</code> и лаунчер <code>target/release/rl-launcher</code> (библиотека <code>rl_engine</code> используется при сборке игр через <code>rlc build</code>).</p>
      <h2>🧰 Шаг 2. <code>rlc</code> — компилятор игр</h2>
      <div class="table-wrap"><table>
<tr><th>Команда</th><th>Что делает</th></tr>
<tr><td><code>rlc new &lt;name&gt; [DIR] [--template T]</code></td><td>скелет проекта: <code>.rgl</code>, <code>.lua</code> и <code>README.md</code> (занятую папку не затирает); шаблоны: <code>basic</code>, <code>arena</code>, <code>dark</code></td></tr>
<tr><td><code>rlc check &lt;game.rgl&gt;</code></td><td>проверяет синтаксис и печатает сводку</td></tr>
<tr><td><code>rlc run &lt;game.rgl&gt;</code></td><td>разбирает, упаковывает и сразу запускает игру</td></tr>
<tr><td><code>rlc pack &lt;game.rgl&gt; -o OUT.rlpack</code></td><td>только бинарный архив ресурсов</td></tr>
<tr><td><code>rlc build &lt;game.rgl&gt; [-o OUT]</code></td><td>полный конвейер: ресурсы + нативный бинарник</td></tr>
</table></div>
      <p>Ключ <code>-o</code> (<code>--output</code>) задаёт путь результата. Если его нет, имя берётся из названия игры (латиницей; кириллица даёт <code>roguelike</code>). Как устроен <code>rlc build</code> — в <a href="#/architecture">Чердаках башни</a>.</p>
      <h2>🚀 Шаг 3. Первая игра за пять минут</h2>
      <p><strong>Готовый пример:</strong></p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc check examples/tiny_dungeon.rgl
# ok: 'Tiny Dungeon' — 40x15, 5 tiles, 11 entities, victory=CollectAllItems, script=none
./target/release/rlc run   examples/tiny_dungeon.rgl      # поиграть без сборки
./target/release/rlc build examples/tiny_dungeon.rgl -o tiny_dungeon
./tiny_dungeon                                            # самодостаточный бинарник</code></pre></div>
      <p><strong>Свой проект:</strong> <code>rlc new</code> раскладывает рабочий скелет — <code>.rgl</code> с комнатой и сущностями, Lua-скрипт с примерами обработчиков и <code>README.md</code>. Флаг <code>--template</code> (или <code>-t</code>) выбирает один из трёх шаблонов:</p>
      <div class="table-wrap"><table>
<tr><th>Шаблон</th><th>Что внутри</th></tr>
<tr><td><code>basic</code> (по умолчанию)</td><td>комната с золотом и гоблином, победа — собрать золото</td></tr>
<tr><td><code>arena</code></td><td>арена с волнами гоблинов, победа — перебить всех (<code>victory kill</code>)</td></tr>
<tr><td><code>dark</code></td><td>тёмная пещера: ключ, запертая дверь, тема <code>inferno</code></td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc new mygame mygame/
./target/release/rlc new arena arena --template arena
./target/release/rlc run mygame/mygame.rgl</code></pre></div>
      <p>Дальше — <a href="#/first-project-guide">🗺 Первый квест</a>: подробный гайд первой игры с темами, поверхностями, инвентарём, Lua и адаптивным экраном.</p>
      <h2>🧭 Шаг 4. <code>rl-launcher</code> — основной лаунчер</h2>
      <p>Определяет ОС, проверяет зависимости (<code>cargo</code>/<code>rustc</code>/<code>git</code>/<code>rlc</code>), спрашивает каталог установки, сверяет версию с репозиторием, ставит, обновляет и запускает игры:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rl-launcher                    # интерактивное меню
./target/release/rl-launcher check              # ОС и зависимости
./target/release/rl-launcher install            # собрать и установить rlc
./target/release/rl-launcher update             # проверить обновления
./target/release/rl-launcher run examples/script_demo.rgl</code></pre></div>
      <p>На Windows вместо сборки запускайте <code>bin/windows/rl-launcher.exe</code>.</p>
      <h2>🩹 Частые проблемы</h2>
      <div class="table-wrap"><table>
<tr><th>Симптом</th><th>Решение</th></tr>
<tr><td><code>cargo: command not found</code></td><td><code>~/.cargo/bin</code> в <code>PATH</code>, затем новый терминал</td></tr>
<tr><td>Игра мигает и сразу закрывается</td><td>запуск без TTY (<code>&lt; /dev/null</code>); нужен настоящий терминал</td></tr>
<tr><td><code>unknown directive</code> / <code>tile: unknown color</code> / <code>entity: unknown tile</code></td><td>опечатка в <code>.rgl</code> — разбор ошибок в <a href="#/rgl-language">Кодексе</a></td></tr>
<tr><td><code>missing 'size' directive</code> / <code>missing 'map' block</code></td><td>не хватает обязательных директив</td></tr>
<tr><td><code>no entity marked 'player'</code></td><td>ровно одна сущность должна иметь флаг <code>player</code></td></tr>
<tr><td>Цвета не видны</td><td>терминал без truecolor — включите 24-битный цвет</td></tr>
<tr><td><code>script: cannot read script '...'</code></td><td>путь в <code>script</code> считается от каталога <code>.rgl</code></td></tr>
</table></div>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/first-project-guide">🗺 Первый квест</a> — своя игра с нуля на всех новых возможностях.</li><li><a href="#/rgl-language">📜 Кодекс подземелий</a> — синтаксис <code>.rgl</code> во всех деталях.</li><li><a href="#/scripting">🔮 Книга заклинаний</a> — Lua-скрипты: события и API мира.</li><li>🎁 Примеры — от <code>tiny_dungeon</code> до <code>hollow_depths</code>.</li></ul>
    `
  },
  {
    id: "first-project-guide",
    icon: "🗺",
    title: "Первый квест",
    subtitle: "гайд первой игры",
    html: `
      <h2>⚔️ Цель квеста</h2>
      <p>Мы построим <strong>«Склеп Костяного Короля»</strong> (<code>examples/bone_king.rgl</code>): герой спускается в склеп, сражается с костяными стражами, собирает золото, зелья и реликвию. По ходу дела вы увидите, как каждая директива <code>.rgl</code> превращается в мир игры, как работают инвентарь и Lua-логика, и как игра подстраивается под любое окно терминала.</p>
      <p>Весь готовый код — <code>examples/bone_king.rgl</code> + <code>examples/bone_king.lua</code>. В конце можно сразу сыграть: <code>rlc run examples/bone_king.rgl</code>.</p>
      <p>Квест займёт 20–30 минут. Все команды — из корня проекта <code>rl-engine</code>.</p>
      <h2>🎒 Шаг 0. Снаряжение</h2>
      <p>Соберите движок и компилятор (или возьмите готовые <code>.exe</code> на Windows):</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>cargo build --release
# Windows без Rust: bin/windows/rl-launcher.exe + bin/windows/rlc.exe</code></pre></div>
      <p>Должны появиться <code>target/release/rlc</code> и <code>target/release/rl-launcher</code>. Если <code>cargo</code> не найден — добавьте <code>~/.cargo/bin</code> в <code>PATH</code>.</p>
      <h2>📜 Шаг 1. Свиток игры</h2>
      <p>Создайте файл <code>bone_king.rgl</code> (в гайде — тот же файл, что лежит в <code>examples/</code>). Начнём со «скелета»:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code># bone_king.rgl — Склеп Костяного Короля
# my first rl-engine game</code></pre></div>
      <p>Строки с <code>#</code> — комментарии. Держите их: они объясняют будущему себе, что к чему.</p>
      <h2>🌍 Шаг 2. Объявляем мир</h2>
      <p>Правила вселенной игры — шесть директив:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>game "Bone King"
size 34 16
vision 7
victory collect
theme inferno</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Директива</th><th>Что делает</th><th>Почему так</th></tr>
<tr><td><code>game "Bone King"</code></td><td>название игры</td><td>заголовок + имя бинарника (латиницей)</td></tr>
<tr><td><code>size 34 16</code></td><td>карта 34×16 клеток</td><td>компактно, но есть где развернуться</td></tr>
<tr><td><code>vision 7</code></td><td>радиус обзора 7</td><td>видно несколько зон, но не всё</td></tr>
<tr><td><code>victory collect</code></td><td>победа = собрать <strong>все</strong> предметы</td><td>с <code>kill</code> побеждают за убийства</td></tr>
<tr><td><code>theme inferno</code></td><td>тёмно-багровая тема интерфейса</td><td>настроение склепа; есть <code>night</code> и <code>day</code></td></tr>
</table></div>
      <div class="callout gold"><div class="callout-icon">💡</div><p><strong>Имя бинарника.</strong> <code>rlc</code> превращает название в <em>slug</em>: латиница и цифры, пробелы → <code>_</code>. <code>"Bone King"</code> → <code>bone_king</code>. На кириллице slug пустеет — задавайте имя через <code>-o</code>.</p></div>
      <p>Таблица всех цветов, поверхностей и точные правила директив — в <a href="#/rgl-language">Кодексе подземелий</a>; здесь разбираем только «своё».</p>
      <h2>📖 Шаг 3. Стартовый журнал</h2>
      <p>Строки, которые игрок увидит внизу экрана при запуске партии:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>msg "Ты входишь в склеп Костяного Короля."
msg "Собери всё золото, зелья и реликвию — и выберись живым."</code></pre></div>
      <h2>🧱 Шаг 4. Тайлы и поверхности</h2>
      <p>Тайл — «кирпичик» подземелья: символ, цвет и поведение. Объявим пол, мшистый пол, воду, стены и всё, что на них живёт:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>tile floor    .  gray       walk see  stone
tile moss     ,  green      walk see  soft
tile water    ~  blue       walk see  wet
tile wall     #  dark_gray  solid opaque
tile hero     @  yellow     walk see
tile skeleton s  red        walk see
tile gold     $  gold       walk see
tile potion   !  magenta    walk see
tile relic    *  cyan       walk see</code></pre></div>
      <p>Флаги <code>walk/solid</code> и <code>see/opaque</code> уже знакомы по старым играм. Новое — <strong>поверхность</strong> (<code>stone</code> / <code>soft</code> / <code>wet</code>): от неё зависит звук шага. Герой, крадущийся по мху, и чавкающий по воде — это разные звуки (<code>StepSoft</code>, <code>StepWet</code>), и Lua-скрипт может реагировать на смену поверхности (шаг 8).</p>
      <div class="callout gold"><div class="callout-icon">💡</div><p>У стен <code>solid opaque</code>, у пола <code>walk see</code>: игрок ходит по полу и видит за стенами только сами стены. Попробуйте убрать <code>opaque</code> у стены — обзор «просветит» насквозь (полезный эксперимент!).</p></div>
      <h2>🗺 Шаг 5. Чертим карту</h2>
      <p>Блок <code>map</code> — ASCII-арт подземелья: три зоны (зал, мшистая галерея, затопленная часовня) и колонны:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>map {
"##################################"
"#................,,,,,,,,........#"
"#................,,,,,,,,........#"
"#................,,,,,,,,........#"
"#...##...........,,,,,,,,........#"
"#...##...........,,,,,,,,........#"
"#................,,,,,,,,........#"
"#................,,,,,,,,........#"
"#................,,,,,,,,........#"
"#................~~~~~~~~........#"
"#..........##....~~~~~~~~....##..#"
"#..........##....~~~~~~~~....##..#"
"#................~~~~~~~~........#"
"#................~~~~~~~~........#"
"#................~~~~~~~~........#"
"##################################"
}</code></pre></div>
      <p>Правила — коротко (подробности и разбор ошибок — в <a href="#/rgl-language">Кодексе</a>):</p>
      <ul><li><strong>Символ = тайл</strong>: каждый символ ищется по совпадению с символом тайла;</li><li><strong>В карте — только пол и стены</strong>: символы сущностей (<code>@</code>, <code>s</code>, <code>$</code>) движок рисует поверх; вписанные в карту они оставят «призраков»;</li><li>строки <strong>короче</strong> <code>size</code> добиваются первым проходимым тайлом, <strong>длиннее</strong> — обрезаются; координата <code>(0, 0)</code> — левый верхний угол.</li></ul>
      <div class="callout gold"><div class="callout-icon">💡</div><p><strong>Совет чертёжника.</strong> Сначала нарисуйте зоны прямоугольниками, потом «прорежьте» колонны и ниши. Так проще держать ширину строк ровной.</p></div>
      <h2>👤 Шаг 6. Сущности и баланс</h2>
      <p>Сущности — то, что <em>действует</em> на карте. Координаты <code>(x y)</code>, отсчёт с 0:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>entity hero     Hero     2 2   hp 14 atk 4 def 1 player
entity skeleton Skeleton 14 12 hp 5  atk 2 def 0 hostile
entity skeleton Skeleton 20 4  hp 5  atk 2 def 0 hostile
entity skeleton Skeleton 28 3  hp 5  atk 2 def 0 hostile
entity gold     Gold     8 8   item
entity gold     Gold     19 13 item
entity gold     Gold     12 1  item
entity potion   Potion   6 12  item
entity potion   Potion   22 10 item
entity relic    Relic    31 12 item</code></pre></div>
      <p><strong>Баланс боя.</strong> Урон = <code>atk − def</code>, минимум 1. Герой (<code>atk 4</code>) бьёт стража (<code>def 0</code>) на 4 — страж с 5 HP умирает с двух ударов. Страж (<code>atk 2</code>) бьёт героя (<code>def 1</code>) на 1 — за весь бой герой теряет несколько HP. Честно и наглядно.</p>
      <p><strong>Инвентарь и победа.</strong> На карте 6 предметов, но в инвентаре они займут <strong>3 слота</strong> из 10: <code>Gold</code> ×3 и <code>Potion</code> ×2 складываются в стеки, <code>Relic</code> ×1 — отдельный слот. Победа (<code>victory collect</code>) наступает, когда подобраны <strong>все</strong> предметы. Если бы уникальных имён было 11+, одиннадцатый остался бы на карте (журнал сказал бы «Инвентарь полон»).</p>
      <h2>🎮 Шаг 7. Испытываем партию</h2>
      <p>Запустите игру <strong>без компиляции</strong> — быстрый способ поиграть:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc run examples/bone_king.rgl</code></pre></div>
      <p>Что вы увидите и как это устроено:</p>
      <ul><li><strong>Карта</strong> сверху; исследованные, но не видимые клетки приглушены.</li><li><strong>HUD внизу</strong> (прижат к нижнему краю окна):</li><li>полоса <strong>здоровья</strong> (краснеет на низком HP);</li><li>полоса <strong>прогресса цели</strong> — сколько предметов собрано;</li><li>две строки <strong>журнала</strong>;</li><li><strong>подсказки клавиш</strong>.</li><li><strong>Подбор и инвентарь.</strong> Шагните на <code>$</code>, <code>!</code> или <code>*</code>: журнал покажет «Подобрано: «Gold» (в инвентаре: 2)». Зелье лечит, реликвия злит склеп — это Lua (шаг 8).</li><li><strong>Адаптивность.</strong> Потяните за край окна: карта перерисуется под новый размер — HUD останется внизу, полосы подтянутся, камера пойдёт за героем, если карта не влезает. <strong>Изменение размера не тратит ход.</strong> В меню и диалогах (Esc) фрейм занимает всё доступное окно.</li><li><strong>Управление</strong>: <code>←↑→↓</code> или <code>hjkl</code> — движение, толчок в стража = атака; <code>.</code> или <code>5</code> — пропуск хода; <code>Esc</code>/<code>q</code> — пауза; <code>M</code> — звук; <code>-</code>/<code>+</code> — громкость эффектов; <code>E</code> — экипировка; <code>P</code> — зелья; <code>D</code> — выброс предмета; <code>C</code> — характеристики героя и экипировки.</li><li><strong>Пауза</strong> (<code>Esc</code>): продолжить / заново / управление / выход.</li><li><strong>Победа</strong>: все предметы собраны → диалог «Победа!» с кнопками <em>Сыграть ещё</em> / <em>В меню</em>.</li></ul>
      <h2>🔮 Шаг 8. Lua-скрипт игровой логики</h2>
      <p>Подключаем скрипт в конце <code>.rgl</code>:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>script "bone_king.lua"</code></pre></div>
      <p>Файл читается <strong>относительно каталога <code>.rgl</code></strong> и вшивается в бинарник. Обработчики — глобальные Lua-функции; состояние партии — <code>local</code>-таблица:</p>
      <div class="code-block"><div class="code-head"><span>lua</span><button class="code-copy" type="button">копировать</button></div><pre><code>local state = { gold = 0, healed = 0, kills = 0, saw_moss = false, saw_water = false }

function on_start(world)
    world.say("Склеп Костяного Короля открывает двери. Удачи!")
end

-- Первый шаг по новой поверхности — подсказка и её звук.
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

-- Подбор: золото считается, зелье лечит, реликвия злит склеп.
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
        world.say("Реликвия взята! Склеп в ярости — стражи уже рядом.")
        world.sfx("kill")
        world.spawn({ tile = "skeleton", name = "Skeleton",
                      x = world.player.x + 1, y = world.player.y,
                      hp = 4, attack = 2, defense = 0, hostile = true })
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
end</code></pre></div>
      <p>Ключевые моменты:</p>
      <ul><li><strong>Командный паттерн.</strong> <code>world.say</code>, <code>world.spawn</code>, <code>world.set_hp</code> не меняют мир сразу — команды применяются движком после возврата обработчика. Ошибки скрипта не ломают партию: сообщение уходит в журнал.</li><li><strong>Песочница.</strong> Скрипту закрыты <code>io</code>/<code>os</code>/<code>debug</code>, <code>require</code>, <code>load</code>; бесконечные циклы прерываются, память ограничена 16 МиБ.</li><li><strong><code>on_key</code></strong> видит все клавиши до остальной обработки — на <code>char:&lt;буква&gt;</code> вешают команды (<code>char:h</code> — подсказка, <code>char:f</code> — огненный шар, см. <code>hollow_depths.lua</code>).</li><li>Полный список из 17 событий и весь API <code>world</code> — в <a href="#/scripting">🔮 Книге заклинаний</a>.</li></ul>
      <h2>✅ Шаг 9. Проверяем и играем ещё раз</h2>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc check examples/bone_king.rgl
# ok: 'Bone King' — 34x16, 9 tiles, 10 entities, victory=CollectAllItems, script=lua</code></pre></div>
      <p><code>check</code> парсит <code>.rgl</code>, читает Lua и печатает сводку. Дальше — <code>rlc run</code> и проверяем всё, что добавили: подсказки о поверхностях, лечение зельем, ярость после третьего стража, <code>char:h</code>.</p>
      <h2>📦 Шаг 10. Куём нативный бинарник</h2>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc build examples/bone_king.rgl -o bone_king
./bone_king</code></pre></div>
      <p>Под капотом (подробнее — <a href="#/architecture">Чердаки башни</a>):</p>
      <ol><li><code>.rgl</code> разбирается в <code>GameDef</code>;</li><li>ресурсы упаковываются в бинарный <code>.rlpack</code> (скрипт вшивается внутрь);</li><li>генерируется временный крейт с <code>include_bytes!</code> и <code>rl_engine::run_from_pack</code>;</li><li><code>cargo build --release</code> собирает бинарник, который копируется в <code>-o bone_king</code> (рядом кладётся копия <code>.rlpack</code> для отладки).</li></ol>
      <p>Бинарник <strong>самодостаточен</strong>: ресурсы и Lua внутри, отдельный файл не нужен.</p>
      <p>Через лаунчер — тоже самое, с проверкой системы:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rl-launcher run examples/bone_king.rgl
# Windows: bin\rl-launcher.exe run examples\bone_king.rgl</code></pre></div>
      <h2>🧪 Шаг 11. Тест без терминала</h2>
      <p>Логика движка не зависит от TTY — игру можно гонять в тестах и балансировать:</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::game::Game;
use rl_engine::rlc::parser;
use rl_engine::term::Input;

#[test]
fn bone_king_is_winnable() {
    let src = std::fs::read_to_string("examples/bone_king.rgl").unwrap();
    let def = parser::parse_with_base(&amp;src, Some(std::path::Path::new("examples"))).unwrap();
    let mut game = Game::new(def);

    while !game.over {
        game.step(Input::Right); // или свой бот / BFS-путь
    }
    assert!(game.won);
    // Инвентарь: Gold ×3 и Potion ×2 стекнулись, Relic — третий слот.
    assert_eq!(game.inventory().len(), 3);
    assert_eq!(game.inventory().count_of("Gold"), 3);
}</code></pre></div>
      <p>Рендер тоже проверяется без терминала — <code>Game::build_screen_with(w, h)</code> строит кадр под любой размер окна, а <code>game::simulate(&amp;def, bot, max_turns)</code> прогоняет целую партию. Больше о headless — в <a href="#/runtime-api">Гримуаре рантайма</a>.</p>
      <h2>🧭 Шаг 12. Куда расти</h2>
      <div class="table-wrap"><table>
<tr><th>Возможность</th><th>Где почитать</th><th>Статус в квесте</th></tr>
<tr><td>Директивы <code>.rgl</code>, цвета, ошибки парсера</td><td><a href="#/rgl-language">Кодекс</a></td><td>✅ шаги 2–6</td></tr>
<tr><td>Темы и поверхности</td><td><a href="#/rgl-language">Кодекс</a></td><td>✅ шаги 2, 4</td></tr>
<tr><td>Инвентарь: слоты, стеки, переполнение</td><td><a href="#/runtime-api">Гримуар</a></td><td>✅ шаги 6–7</td></tr>
<tr><td>Экипировка (<code>E</code>) и зелья (<code>P</code>)</td><td><a href="#/runtime-api">Гримуар</a></td><td>→ <code>equip_demo</code></td></tr>
<tr><td>Lua: 17 событий, <code>world</code>-API, песочница</td><td><a href="#/scripting">Книга заклинаний</a></td><td>✅ шаг 8</td></tr>
<tr><td>Адаптивный экран (resize, камера, HUD)</td><td><a href="#/architecture">Чердаки</a></td><td>✅ шаг 7</td></tr>
<tr><td>Свой интерфейс из виджетов</td><td><a href="#/ui-toolkit">Мастерская</a></td><td>→ следующий квест</td></tr>
<tr><td>Headless-тесты и симуляция</td><td><a href="#/runtime-api">Гримуар</a></td><td>✅ шаг 11</td></tr>
<tr><td>Большие примеры: <code>hollow_depths</code>, <code>ashen_crypt</code></td><td><code>examples/</code></td><td>на досуге</td></tr>
</table></div>
      <h2>🏆 Награда</h2>
      <p>Поздравляю, искатель приключений! У вас есть:</p>
      <ul><li><strong>собственная игра</strong> на <code>.rgl</code>: мир, карта, сущности, победа за сбор;</li><li><strong>тема и поверхности</strong>: интерфейс в тёмно-багровых красках, а шаги звучат по-разному на камне, мху и воде;</li><li><strong>инвентарь</strong>: 6 предметов в 3 слотах, стеки Gold и Potion;</li><li><strong>Lua-скрипт</strong>: лечение зельем, ярость склепа, подсказка по <code>char:h</code>;</li><li><strong>адаптивный экран</strong>, который подстраивается под любое окно;</li><li><strong>нативный бинарник</strong> с вшитыми ресурсами и скриптом;</li><li><strong>headless-тест</strong>, гоняющий партию без терминала.</li></ul>
      <p>Возвращайтесь к <a href="#/rgl-language">Кодексу подземелий</a> за новыми директивами, к <a href="#/scripting">Книге заклинаний</a> — за сложной логикой, а к <code>examples/hollow_depths.rgl</code> — за тем, как из таких же кирпичиков собирается большая игра. Путь героя только начинается. ⚔️</p>
    `
  },
  {
    id: "rgl-language",
    icon: "📜",
    title: "Кодекс подземелий",
    subtitle: "язык описания игр `.rgl`",
    html: `
      <p><code>.rgl</code> (roguelike game) — простой построчный язык описания игры. Один файл полностью задаёт мир: какие бывают клетки, как выглядит карта, кто на ней стоит и когда игра заканчивается. Из этого файла компилятор <code>rlc</code> собирает артефакт <code>.rlpack</code> и нативный бинарник.</p>
      <h2>🧾 Правила письма</h2>
      <ul><li>Каждая <strong>директива</strong> начинается с ключевого слова: <code>game</code>, <code>size</code>, <code>tile</code>, <code>map</code>, <code>entity</code> и т.д.</li><li>Строки, начинающиеся с <code>#</code>, — <strong>комментарии</strong> (игнорируются).</li><li>Пустые строки игнорируются.</li><li>Значения с пробелами берите в <strong>двойные кавычки</strong>: <code>game "Моя игра"</code>.</li><li>Файл в UTF-8; пробелы между токенами произвольные.</li></ul>
      <h2>🗂 Все директивы</h2>
      <div class="table-wrap"><table>
<tr><th>Директива</th><th>Назначение</th><th>Обязательна</th></tr>
<tr><td><code>game "&lt;название&gt;"</code></td><td>название игры (заголовок + имя бинарника)</td><td>нет (по умолчанию <code>Untitled</code>)</td></tr>
<tr><td><code>size &lt;ширина&gt; &lt;высота&gt;</code></td><td>размер карты в клетках</td><td><strong>да</strong></td></tr>
<tr><td><code>vision &lt;радиус&gt;</code></td><td>радиус обзора игрока</td><td>нет (по умолчанию <code>6</code>)</td></tr>
<tr><td><code>victory collect | kill</code></td><td>условие победы</td><td>нет (по умолчанию <code>collect</code>)</td></tr>
<tr><td><code>theme &lt;night|day|inferno&gt;</code></td><td>цветовая тема интерфейса</td><td>нет (по умолчанию <code>night</code>)</td></tr>
<tr><td><code>msg "&lt;текст&gt;"</code></td><td>строка стартового журнала (можно несколько)</td><td>нет</td></tr>
<tr><td><code>tile &lt;id&gt; &lt;символ&gt; &lt;цвет&gt; [walk|solid] [see|opaque] [stone|soft|wet]</code></td><td>тип клетки</td><td><strong>да</strong> (хотя бы один)</td></tr>
<tr><td><code>map { ... }</code></td><td>блок с картой</td><td><strong>да</strong></td></tr>
<tr><td><code>entity &lt;тайл&gt; &lt;имя&gt; &lt;x&gt; &lt;y&gt; [флаги]</code></td><td>сущность на карте</td><td><strong>да</strong> (хотя бы игрок)</td></tr>
<tr><td><code>door &lt;замок&gt; &lt;тайл&gt; &lt;открытый-тайл&gt;</code></td><td>запертая дверь</td><td>нет</td></tr>
<tr><td><code>script "&lt;файл.lua&gt;"</code></td><td>Lua-скрипт игровой логики</td><td>нет</td></tr>
</table></div>
      <h2>🌍 Мир: <code>game</code>, <code>size</code>, <code>vision</code>, <code>victory</code>, <code>theme</code>, <code>msg</code></h2>
      <h3><code>game "&lt;название&gt;"</code></h3>
      <p>Название используется в заголовке окна и для имени бинарника (латиницей; <code>rlc</code> превращает его в slug: пробелы → <code>_</code>, нелатинские символы отбрасываются).</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>game "Tiny Dungeon"</code></pre></div>
      <h3><code>size &lt;ширина&gt; &lt;высота&gt;</code></h3>
      <p>Размер карты в клетках. Строки блока <code>map</code> короче <code>size</code> добиваются первым проходимым тайлом (обычно полом).</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>size 40 15</code></pre></div>
      <h3><code>vision &lt;радиус&gt;</code></h3>
      <p>Радиус обзора игрока в клетках. Клетки дальше радиуса не видны; за стенами (непрозрачные тайлы) видно только саму стену.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>vision 6</code></pre></div>
      <h3><code>victory collect | kill</code></h3>
      <p>Условие победы:</p>
      <ul><li><code>collect</code> — собрать <strong>все предметы</strong> (<code>item</code>) на карте;</li><li><code>kill</code> — уничтожить <strong>всех враждебных</strong> сущностей (<code>hostile</code>).</li></ul>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>victory collect</code></pre></div>
      <h3><code>theme &lt;night|day|inferno&gt;</code></h3>
      <p>Цветовая тема интерфейса: фон игрового экрана, меню и диалогов, цвет «золота» (рамки, заголовки) и «камня» (разделители HUD). Встроенные пресеты:</p>
      <div class="table-wrap"><table>
<tr><th>Тема</th><th>Настроение</th></tr>
<tr><td><code>night</code></td><td>тёмно-синяя ночь (по умолчанию)</td></tr>
<tr><td><code>day</code></td><td>светлый пергамент</td></tr>
<tr><td><code>inferno</code></td><td>тёмно-багровая «преисподняя»</td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>theme inferno</code></pre></div>
      <p>Неизвестное имя — ошибка компиляции со списком допустимых тем.</p>
      <h3><code>msg "&lt;текст&gt;"</code></h3>
      <p>Строки стартового журнала — показываются внизу экрана при запуске партии. Может быть сколько угодно.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>msg "Вы спускаетесь в крошечное подземелье."
msg "Соберите всё золото и останьтесь живы."</code></pre></div>
      <h2>🧱 Тайлы: <code>tile</code></h2>
      <p>Тайл — «кирпичик» подземелья: как клетка выглядит и как себя ведёт.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>tile &lt;id&gt; &lt;символ&gt; &lt;цвет&gt; [walk|solid] [see|opaque] [stone|soft|wet]</code></pre></div>
      <ul><li><code>&lt;id&gt;</code> — имя тайла; используется в <code>entity</code> и для поиска символа на карте;</li><li><code>&lt;символ&gt;</code> — <strong>один</strong> печатный символ, который рисуется;</li><li><code>&lt;цвет&gt;</code> — имя цвета из таблицы ниже;</li><li><code>walk</code> / <code>solid</code> — проходимость (по умолчанию <code>walk</code>);</li><li><code>see</code> / <code>opaque</code> — прозрачность для обзора (по умолчанию <code>see</code>);</li><li><code>stone</code> / <code>soft</code> / <code>wet</code> — <strong>поверхность</strong> клетки: от неё зависит звук шага игрока (по умолчанию <code>stone</code>).</li></ul>
      <p>Флаги можно перечислять в любом порядке.</p>
      <div class="table-wrap"><table>
<tr><th>Поверхность</th><th>Звук шага</th><th>Примеры</th></tr>
<tr><td><code>stone</code></td><td>обычный «тук»</td><td>камень, плитка, земля</td></tr>
<tr><td><code>soft</code></td><td>приглушённый</td><td>мох, песок, трава</td></tr>
<tr><td><code>wet</code></td><td>«мокрый»/чавкающий</td><td>вода, грязь, лава</td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>tile floor   .  gray       walk see  stone
tile wall    #  dark_gray  solid opaque
tile moss    ,  green      walk see  soft
tile water   ~  blue       walk see  wet
tile hero    @  yellow     walk see
tile goblin  g  red        walk see
tile gold    $  gold       walk see</code></pre></div>
      <div class="callout gold"><div class="callout-icon">💡</div><p><strong>Подсказка гильдии:</strong> символ тайла — это «ключ» карты. В блоке <code>map</code> каждый символ ищется по совпадению с символом тайла. Неизвестный символ превращается в тайл с id 0 (обычно пол) — лучше держите символы согласованными.</p></div>
      <h3>Доступные цвета</h3>
      <div class="table-wrap"><table>
<tr><th>Имя</th><th>Оттенок</th><th>Имя</th><th>Оттенок</th></tr>
<tr><td><code>black</code></td><td>чёрный</td><td><code>gold</code></td><td>золото</td></tr>
<tr><td><code>white</code></td><td>белый</td><td><code>orange</code></td><td>оранжевый</td></tr>
<tr><td><code>red</code></td><td>красный</td><td><code>brown</code></td><td>коричневый</td></tr>
<tr><td><code>green</code></td><td>зелёный</td><td><code>gray</code> / <code>grey</code></td><td>серый</td></tr>
<tr><td><code>blue</code></td><td>синий</td><td><code>dark_gray</code> / <code>darkgrey</code></td><td>тёмно-серый</td></tr>
<tr><td><code>yellow</code></td><td>жёлтый</td><td><code>light_gray</code> / <code>lightgrey</code></td><td>светло-серый</td></tr>
<tr><td><code>cyan</code></td><td>голубой</td><td><code>magenta</code></td><td>пурпурный</td></tr>
</table></div>
      <p>Имена регистронезависимы.</p>
      <h2>🗺 Карта: <code>map { ... }</code></h2>
      <p>Блок карты: каждая строка — в двойных кавычках; символы соответствуют символам тайлов.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>map {
"########################################"
"#......................................#"
"########################################"
}</code></pre></div>
      <div class="callout blood"><div class="callout-icon">⚠</div><p><strong>Призрачные символы.</strong> В карте должны быть только пол и стены. Символы сущностей (<code>@</code>, <code>g</code>, <code>$</code>) движок рисует поверх клетки из тайла самой сущности. Если вписать их прямо в карту, после гибели врага или подбора предмета на клетке останется «призрак»-символ.</p></div>
      <p>Правила:</p>
      <ul><li>строки могут быть <strong>короче</strong> <code>size</code> — хвост добивается первым проходимым тайлом (обычно полом);</li><li>строки <strong>длиннее</strong> <code>size</code> обрезаются по <code>size</code>;</li><li>пустые строки и комментарии внутри блока игнорируются;</li><li>координаты <code>(0, 0)</code> — левый верхний угол; X — столбец, Y — строка.</li></ul>
      <h2>👤 Сущности: <code>entity</code></h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>entity &lt;тайл&gt; &lt;имя&gt; &lt;x&gt; &lt;y&gt; [hp N] [max_hp N] [atk N] [def N] [player] [item] [hostile]
       [heal N] [key &lt;замок&gt;] [scroll &lt;heal|fireball|teleport&gt; [N]] [equip slot &lt;weapon|armor|trinket&gt;]</code></pre></div>
      <ul><li><code>&lt;тайл&gt;</code> — имя тайла (или его числовой индекс) — задаёт символ и цвет;</li><li><code>&lt;имя&gt;</code> — отображаемое имя в игровом журнале;</li><li><code>&lt;x&gt; &lt;y&gt;</code> — координаты (0-based);</li><li><code>hp N</code> — здоровье (равно <code>max_hp</code>, если <code>max_hp</code> не задан);</li><li><code>max_hp N</code> — максимум здоровья;</li><li><code>atk N</code> — сила атаки;</li><li><code>def N</code> — защита (вычитается из входящего урона, минимум 1);</li><li><code>player</code> — игровой персонаж (<strong>ровно один</strong> на карту);</li><li><code>item</code> — подбираемый предмет: при наступании героя попадает в <strong>инвентарь</strong> (10 слотов, одинаковые имена складываются в стеки). Если все слоты заняты, предмет остаётся на карте — см. <a href="#/runtime-api">Гримуар рантайма</a>;</li><li><code>hostile</code> — враг: идёт к герою в обход стен и бьёт вблизи;</li><li><code>heal N</code> — лечебный предмет (только вместе с <code>item</code>): при употреблении восстанавливает <code>N</code> HP; экран зелий открывается по <code>P</code>;</li><li><code>key &lt;замок&gt;</code> — ключ от запертой двери (только вместе с <code>item</code>): подходит к двери с тем же замком и расходуется при открытии;</li><li><code>scroll &lt;эффект&gt; [N]</code> — свиток-заклинание (только вместе с <code>item</code>): одноразовый предмет, который расходуется при использовании. Эффекты: <code>heal N</code> — восстановить <code>N</code> HP (как зелье, но тратится всегда), <code>fireball N</code> — поджечь всех врагов в радиусе <code>N</code> клеток от героя (урон <code>N + 1</code>, игнорирует защиту), <code>teleport</code> — перенести героя в случайную свободную клетку. Свитки используются из инвентаря (<code>I</code>) или быстрым слотом (<code>1..9</code>);</li><li><code>equip slot &lt;weapon|armor|trinket&gt;</code> — экипируемый предмет: надеть можно клавишей <code>E</code>. У такого предмета <code>atk</code>/<code>def</code>/<code>hp</code> — это <strong>бонусы</strong> к характеристикам героя, а не его собственные (экран экипировки — <code>E</code>).</li></ul>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>entity hero   Hero   3 2   hp 14 atk 4 def 1 player
entity goblin Goblin 24 2  hp 4  atk 2 def 0 hostile
entity gold   Gold   21 3  item
entity potion Potion 19 5  item heal 5
entity sword  Sword  12 3  item equip slot weapon atk 2
entity key    RedKey 5 4   item key red
entity scroll FireScroll 8 6  item scroll fireball 2
entity scroll WarpScroll 9 6  item scroll teleport</code></pre></div>
      <p>Идентификаторы сущностей присваиваются по порядку (1, 2, 3, …); игрок находится по <code>GameDef.player_id</code>.</p>
      <h2>🔑 Ключи и двери: <code>door</code></h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>door &lt;замок&gt; &lt;тайл&gt; &lt;открытый-тайл&gt;</code></pre></div>
      <p>Дверь — это обычные тайлы карты: <strong>закрытый</strong> должен быть непроходимым (<code>solid</code>), <strong>открытый</strong> — проходимым. Директива связывает тайл с замком и говорит движку, во что клетка превратится после открытия.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>tile door  +  brown      solid opaque
tile door_b /  light_gray walk see

door red  door  door_b
door blue door2 door_b</code></pre></div>
      <p>Как это играет:</p>
      <ul><li>упор в запертую дверь <strong>тратит ход</strong>, герой остаётся на месте;</li><li>если в инвентаре есть ключ от этого замка — клетка становится тайлом открытой двери, ключ расходуется (одна штука из стека), в журнал пишется «Дверь открыта ключом …», звучит засов (<code>Sfx::Door</code>);</li><li>если ключа нет — «Дверь заперта. Нужен ключ «…».»;</li><li>один тайл не может быть дверью двух дверей, а закрытый и открытый тайлы должны различаться — иначе ошибка компиляции;</li><li>монстры запертую дверь не открывают: она остаётся для них стеной.</li></ul>
      <p>Пример целиком — <code>examples/door_demo.rgl</code> (цепочка RedKey → BlueKey → склеп) и <code>examples/inventory_script_demo.rgl</code> (двери открывает Lua-скрипт).</p>
      <h2>💾 Скрипт игровой логики: <code>script</code></h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>script "&lt;файл.lua&gt;"</code></pre></div>
      <p>Подключает <strong>Lua-скрипт</strong> с игровой логикой: обработчики событий (<code>on_turn</code>, <code>on_pickup</code>, <code>on_kill</code>, …), свои правила, спавн сущностей, сообщения и звуки. Скрипт исполняется во встроенной VM Lua 5.4 — установленный Lua не нужен.</p>
      <ul><li>путь разрешается относительно каталога, где лежит <code>.rgl</code>;</li><li>допустима ровно одна директива <code>script</code> на игру;</li><li>скрипт вшивается в <code>.rlpack</code> (формат v2+) и в нативный бинарник.</li></ul>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>script "logic.lua"</code></pre></div>
      <p>Полное описание событий, таблицы <code>world</code> и API — в отдельной странице <a href="#/scripting">🔮 Книга заклинаний</a>. Рабочий пример — <code>examples/script_demo.rgl</code> + <code>examples/script_demo.lua</code>.</p>
      <h2>🧩 Мини-пример</h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code># mini.rgl — комната, страж и золото на мшистом полу
game "Mini"
size 20 7
vision 6
victory kill
theme night

msg "Найди и повергни стража."

tile floor  .  gray       walk see stone
tile moss   ,  green      walk see soft
tile wall   #  dark_gray  solid opaque
tile hero   @  yellow     walk see
tile guard  g  red        walk see
tile gold   $  gold       walk see

map {
"####################"
"#..................#"
"#..,,,,,,,,,,,,....#"
"#..,,,,,,,,,,,,....#"
"#..................#"
"#..................#"
"####################"
}

entity hero  Hero  2 2 hp 12 atk 4 def 1 player
entity guard Guard 15 4 hp 5 atk 2 def 0 hostile
entity gold  Gold  17 2 item</code></pre></div>
      <p>Целиком готовые игры для запуска и разбора:</p>
      <div class="table-wrap"><table>
<tr><th>Пример</th><th>Что показывает</th></tr>
<tr><td><code>examples/tiny_dungeon.rgl</code></td><td>минимальная игра на <code>collect</code></td></tr>
<tr><td><code>examples/inventory_demo.rgl</code></td><td>стеки и лимит слотов инвентаря</td></tr>
<tr><td><code>examples/equip_demo.rgl</code></td><td>экипировка (<code>E</code>) и зелья (<code>P</code>)</td></tr>
<tr><td><code>examples/door_demo.rgl</code></td><td>ключи и двери: цепочка из двух замков</td></tr>
<tr><td><code>examples/inventory_script_demo.rgl</code></td><td>Lua управляет рюкзаком и дверями</td></tr>
<tr><td><code>examples/script_demo.rgl</code></td><td>Lua: подземелье мстит за золото</td></tr>
<tr><td><code>examples/ashen_crypt.rgl</code></td><td><code>theme inferno</code>, поверхности, 12 событий Lua</td></tr>
<tr><td><code>examples/hollow_depths.rgl</code></td><td>большая игра: 5 зон, 27 предметов, 22 врага, босс</td></tr>
<tr><td><code>examples/bone_king.rgl</code></td><td>итог <a href="#/first-project-guide">гайда первого проекта</a></td></tr>
</table></div>
      <h2>🩹 Типичные ошибки парсера</h2>
      <div class="table-wrap"><table>
<tr><th>Сообщение</th><th>Причина</th></tr>
<tr><td><code>expected: game "&lt;name&gt;"</code></td><td>после <code>game</code> нет названия</td></tr>
<tr><td><code>size: width/height must be integers</code></td><td><code>size</code> с нечисловыми значениями</td></tr>
<tr><td><code>victory: expected 'collect' or 'kill'</code></td><td>неизвестное условие победы</td></tr>
<tr><td><code>expected: theme &lt;night|day|inferno&gt;</code></td><td>после <code>theme</code> нет имени темы</td></tr>
<tr><td><code>theme: unknown theme '...'</code></td><td>неизвестное имя темы</td></tr>
<tr><td><code>tile: expected: tile &lt;id&gt; ...</code></td><td>слишком мало токенов в <code>tile</code></td></tr>
<tr><td><code>tile: unknown flag '...'</code></td><td>опечатка во флаге тайла</td></tr>
<tr><td><code>entity: unknown tile '...'</code></td><td>тайл с таким именем не объявлен</td></tr>
<tr><td><code>entity: unknown flag '...'</code></td><td>опечатка во флаге сущности</td></tr>
<tr><td><code>entity: 'heal' requires the 'item' flag</code></td><td><code>heal N</code> без <code>item</code></td></tr>
<tr><td><code>entity: heal must not be negative</code></td><td><code>heal</code> с отрицательным числом</td></tr>
<tr><td><code>entity: equip requires 'slot &lt;weapon|armor|trinket&gt;'</code></td><td><code>equip</code> без слота</td></tr>
<tr><td><code>entity: 'slot' requires the 'equip' flag</code></td><td><code>slot</code> без <code>equip</code></td></tr>
<tr><td><code>entity: unknown slot '...'</code></td><td>неизвестный слот (только <code>weapon</code>/<code>armor</code>/<code>trinket</code>)</td></tr>
<tr><td><code>entity: 'key' requires the 'item' flag</code></td><td><code>key &lt;замок&gt;</code> без <code>item</code></td></tr>
<tr><td><code>entity: key needs a lock name</code></td><td><code>key</code> без имени замка</td></tr>
<tr><td><code>entity: 'scroll' requires the 'item' flag</code></td><td><code>scroll &lt;эффект&gt;</code> без <code>item</code></td></tr>
<tr><td><code>entity: unknown scroll effect '...'</code></td><td>неизвестный эффект (только <code>heal</code>/<code>fireball</code>/<code>teleport</code>)</td></tr>
<tr><td><code>entity: scroll '...' needs a power value</code></td><td><code>heal</code>/<code>fireball</code> без числа силы</td></tr>
<tr><td><code>door: expected: door &lt;lock&gt; &lt;tile&gt; &lt;open-tile&gt;</code></td><td>слишком мало токенов в <code>door</code></td></tr>
<tr><td><code>door: unknown tile '...'</code></td><td>тайл двери не объявлен</td></tr>
<tr><td><code>door: tile '...' must be solid</code></td><td>закрытая дверь проходима</td></tr>
<tr><td><code>door: open tile '...' must be walkable</code></td><td>открытая дверь непроходима</td></tr>
<tr><td><code>door: tile and open-tile must differ</code></td><td>закрытый и открытый тайлы совпадают</td></tr>
<tr><td><code>door: tile '...' is already a door</code></td><td>один тайл объявлен дверью дважды</td></tr>
<tr><td><code>unterminated map block</code></td><td>не хватает <code>}</code> у блока <code>map</code></td></tr>
<tr><td><code>expected: script "&lt;file.lua&gt;"</code></td><td>после <code>script</code> нет имени файла</td></tr>
<tr><td><code>only one 'script' directive allowed</code></td><td>в файле две директивы <code>script</code></td></tr>
<tr><td><code>cannot read script '...'</code></td><td>файл скрипта не найден или не читается</td></tr>
</table></div>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/scripting">🔮 Книга заклинаний</a> — Lua-скрипты: события, <code>world</code>, API.</li><li><a href="#/runtime-api">🧙 Гримуар рантайма</a> — как читать <code>.rgl</code> из Rust-кода.</li><li><a href="#/first-project-guide">🗺 Первый квест</a> — пошаговая сборка своей игры.</li></ul>
    `
  },
  {
    id: "runtime-api",
    icon: "🧙",
    title: "Гримуар рантайма",
    subtitle: "API библиотеки `rl_engine`",
    html: `
      <p>Движок можно использовать не только через <code>rlc</code>, но и как обычную Rust-библиотеку: собрать <code>GameDef</code> в коде, прогнать партию headless или встроить в своё приложение. Здесь — публичные типы и функции рантайма.</p>
      <h2>📦 Реэкспорты из корня крейта</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{
    run, run_from_pack, Game, GameDef,       // игровой цикл и описание
    Color, Surface, TileDef,                 // тайлы, цвета, поверхности
    GameMap,                                 // сетка подземелья
    Ai, Entity,                              // сущности и поведение
    Inventory, Item,                         // инвентарь игрока
    EquipSlot, EquipRecipe, Equipment,       // экипировка героя
    DoorDef, KeyDef,                         // запертые двери и ключи
    Input, ScreenBuffer,                     // ввод и буфер экрана
    draw_frame, Align, Dialog, DialogResult, // UI: рамки, диалоги
    FrameStyle, KeyHints, Label, Menu,       // UI: меню, лейблы
    MenuResult, ProgressBar, Rect, Size,     // UI: компоновка
    Theme, Sfx, version,                     // UI: темы, звук, версия
};</code></pre></div>
      <p>Модули: <code>tile</code>, <code>map</code>, <code>entity</code>, <code>fov</code>, <code>term</code>, <code>ui</code>, <code>game</code>, <code>sound</code>, <code>script</code>, <code>pack</code>, <code>inventory</code>, <code>equipment</code>, <code>doors</code>, <code>rlc</code>, <code>launcher</code>. Устройство слоёв — в <a href="#/architecture">Чердаках башни</a>.</p>
      <h2>🗺 <code>GameDef</code> — статическое описание игры</h2>
      <p>Результат разбора <code>.rgl</code> (или ручная сборка в коде). Полностью описывает мир до начала партии.</p>
      <div class="table-wrap"><table>
<tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
<tr><td><code>name</code></td><td><code>String</code></td><td>название игры</td></tr>
<tr><td><code>width</code>, <code>height</code></td><td><code>usize</code></td><td>размер карты в клетках</td></tr>
<tr><td><code>vision_radius</code></td><td><code>i32</code></td><td>радиус обзора игрока</td></tr>
<tr><td><code>tiles</code></td><td><code>Vec&lt;TileDef&gt;</code></td><td>все типы клеток (индексируются по id)</td></tr>
<tr><td><code>map</code></td><td><code>GameMap</code></td><td>сетка подземелья</td></tr>
<tr><td><code>entities</code></td><td><code>Vec&lt;Entity&gt;</code></td><td>игрок, монстры, предметы</td></tr>
<tr><td><code>player_id</code></td><td><code>u32</code></td><td>id сущности-игрока</td></tr>
<tr><td><code>victory</code></td><td><code>Victory</code></td><td>условие победы: <code>CollectAllItems</code> или <code>KillAllHostiles</code></td></tr>
<tr><td><code>intro</code></td><td><code>Vec&lt;String&gt;</code></td><td>стартовые строки журнала</td></tr>
<tr><td><code>script</code></td><td><code>Option&lt;String&gt;</code></td><td>исходник Lua-скрипта (директива <code>script</code>)</td></tr>
<tr><td><code>theme</code></td><td><code>ui::Theme</code></td><td>цветовая тема интерфейса (<code>Theme</code> — в <a href="#/ui-toolkit">Мастерской</a>)</td></tr>
<tr><td><code>equip</code></td><td><code>Vec&lt;EquipRecipe&gt;</code></td><td>рецепты экипируемых предметов (флаги <code>equip slot …</code>)</td></tr>
<tr><td><code>keys</code></td><td><code>Vec&lt;KeyDef&gt;</code></td><td>предметы-ключи и их замки (флаг <code>key &lt;замок&gt;</code>)</td></tr>
<tr><td><code>doors</code></td><td><code>Vec&lt;DoorDef&gt;</code></td><td>запертые двери (директива <code>door …</code>)</td></tr>
</table></div>
      <h2>🧱 <code>TileDef</code>, <code>Surface</code>, <code>Color</code></h2>
      <p><code>TileDef</code> — тип клетки: <code>symbol: char</code>, <code>color: Color</code>, <code>walkable: bool</code>, <code>transparent: bool</code>, <code>surface: Surface</code>, <code>name: String</code>. Собирается через <code>TileDef::new(symbol, color, name)</code> и билдеры <code>.walkable(false)</code>, <code>.transparent(false)</code>, <code>.surface(Surface::Soft)</code>.</p>
      <div class="table-wrap"><table>
<tr><th><code>Surface</code></th><th><code>.rgl</code>-флаг</th><th>Звук шага</th></tr>
<tr><td><code>Stone</code> (по умолчанию)</td><td><code>stone</code></td><td><code>Sfx::Step</code></td></tr>
<tr><td><code>Soft</code></td><td><code>soft</code></td><td><code>Sfx::StepSoft</code></td></tr>
<tr><td><code>Wet</code></td><td><code>wet</code></td><td><code>Sfx::StepWet</code></td></tr>
</table></div>
      <p><code>Color { r, g, b }</code> — <code>Color::new(r, g, b)</code> и <code>Color::dim(factor)</code> (затемнение исследованных клеток). Имена цветов разбирает <code>tile::color_by_name</code> (<code>black</code>, <code>white</code>, <code>red</code>, <code>green</code>, <code>blue</code>, <code>yellow</code>, <code>cyan</code>, <code>magenta</code>, <code>gold</code>, <code>orange</code>, <code>brown</code>, <code>gray</code>/<code>grey</code>, <code>dark_gray</code>, <code>light_gray</code>).</p>
      <h2>🗺 <code>GameMap</code> — сетка подземелья</h2>
      <p>Плоский <code>Vec&lt;u16&gt;</code> (row-major), где каждая ячейка — индекс тайла.</p>
      <div class="table-wrap"><table>
<tr><th>Метод</th><th>Назначение</th></tr>
<tr><td><code>new(width, height, fill)</code></td><td>карта заданного размера, все клетки = <code>fill</code></td></tr>
<tr><td><code>from_rows(rows, tiles)</code></td><td>карта из ASCII-строк (символ ищется по тайлам)</td></tr>
<tr><td><code>in_bounds(x, y)</code></td><td>внутри ли клетка границ</td></tr>
<tr><td><code>tile_at(x, y)</code></td><td>id тайла в клетке (вне границ — 0)</td></tr>
<tr><td><code>set(x, y, id)</code></td><td>поставить тайл</td></tr>
<tr><td><code>walkable(tiles, x, y)</code> / <code>transparent(tiles, x, y)</code></td><td>проходимость и прозрачность</td></tr>
</table></div>
      <h2>👤 <code>Entity</code> и <code>Ai</code></h2>
      <div class="table-wrap"><table>
<tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
<tr><td><code>id</code></td><td><code>u32</code></td><td>уникальный идентификатор</td></tr>
<tr><td><code>tile</code></td><td><code>u16</code></td><td>индекс тайла (символ + цвет)</td></tr>
<tr><td><code>x</code>, <code>y</code></td><td><code>i32</code></td><td>координаты (0-based)</td></tr>
<tr><td><code>hp</code>, <code>max_hp</code></td><td><code>i32</code></td><td>здоровье и максимум</td></tr>
<tr><td><code>attack</code>, <code>defense</code></td><td><code>i32</code></td><td>сила атаки и защита</td></tr>
<tr><td><code>name</code></td><td><code>String</code></td><td>имя в журнале</td></tr>
<tr><td><code>is_player</code>, <code>is_item</code></td><td><code>bool</code></td><td>роли сущности</td></tr>
<tr><td><code>heal</code></td><td><code>i32</code></td><td>сколько HP лечит предмет при употреблении (0 — не лечебный; флаг <code>heal N</code>)</td></tr>
<tr><td><code>ai</code></td><td><code>Ai</code></td><td><code>Static</code> (предметы, декор) или <code>Hostile</code> (враг)</td></tr>
</table></div>
      <p>Методы: <code>alive()</code> — <code>hp &gt; 0</code>; <code>damage_from(attacker_attack)</code> — урон с учётом защиты, <strong>минимум 1</strong>. <code>Ai::Hostile</code> идёт к игроку по полю расстояний (в обход стен) и атакует на расстоянии 1.</p>
      <h2>🎒 Инвентарь</h2>
      <p>Рантайм-состояние партии (<code>src/inventory.rs</code>): в <code>.rlpack</code> не сериализуется, при новой партии создаётся заново.</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>pub const DEFAULT_SLOTS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item { pub name: String, pub tile: u16, pub count: u32 }

#[derive(Clone, Debug)]
pub struct Inventory { /* ... */ }</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Метод <code>Inventory</code></th><th>Смысл</th></tr>
<tr><td><code>new(capacity)</code></td><td>пустой инвентарь на <code>capacity</code> слотов</td></tr>
<tr><td><code>capacity()</code> / <code>len()</code> / <code>is_empty()</code> / <code>is_full()</code></td><td>размер и заполненность</td></tr>
<tr><td><code>items() -&gt; &amp;[Item]</code></td><td>список стеков (имя, тайл, количество)</td></tr>
<tr><td><code>count_of(name)</code> / <code>has(name)</code></td><td>сколько предметов с таким именем</td></tr>
<tr><td><code>add(name, tile, count) -&gt; u32</code></td><td>положить предметы: <strong>0</strong>, если нужен новый слот и инвентарь полон</td></tr>
<tr><td><code>remove(name, count) -&gt; u32</code></td><td>забрать предметы; опустевший стек удаляется</td></tr>
</table></div>
      <p>Как это работает в партии:</p>
      <ul><li>подбор (<code>is_item</code>) наступанием кладёт предмет в инвентарь; одинаковые <strong>имена</strong> складываются в один стек (<code>Gold</code> ×2 — один слот);</li><li>при полном инвентаре предмет остаётся на карте, в журнале — «Инвентарь полон: «…» не подобрать.», событие <code>on_pickup</code> не срабатывает;</li><li>при успехе — «Подобрано: «…» (в инвентаре: N).», звук <code>Pickup</code>, <code>on_pickup</code>;</li><li><code>Game::inventory()</code> даёт <code>&amp;Inventory</code> только для чтения.</li></ul>
      <h2>🛡 Экипировка и зелья</h2>
      <p>Рантайм-состояние партии (<code>src/equipment.rs</code>, <code>src/game/state.rs</code>): надетые предметы и выпитые зелья в <code>.rlpack</code> не сериализуются.</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>pub enum EquipSlot { Weapon, Armor, Trinket }          // три фиксированных слота
pub struct EquipRecipe { pub name: String, pub tile: u16, pub slot: EquipSlot,
                         pub atk_bonus: i32, pub def_bonus: i32, pub hp_bonus: i32 }
pub struct Equipment { /* worn: [Option&lt;EquipRecipe&gt;; 3] */ }</code></pre></div>
      <p>Рецепт привязан к <strong>имени</strong> предмета: надеть можно любой предмет с этим именем из инвентаря. В <code>.rgl</code> предмет становится экипируемым флагами <code>equip slot &lt;weapon|armor|trinket&gt;</code>; у него <code>atk</code>/<code>def</code>/<code>hp</code> — это бонусы рецепта, а не характеристики сущности.</p>
      <div class="table-wrap"><table>
<tr><th>Метод <code>Game</code></th><th>Смысл</th></tr>
<tr><td><code>game.equipment()</code></td><td>надетые предметы (<code>&amp;Equipment</code>)</td></tr>
<tr><td><code>game.equip_recipe(name)</code></td><td>рецепт экипируемого предмета по имени (<code>Option&lt;&amp;EquipRecipe&gt;</code>)</td></tr>
<tr><td><code>game.equip_item(name) -&gt; bool</code></td><td>надеть предмет из инвентаря; старый из слота возвращается</td></tr>
<tr><td><code>game.unequip_slot(slot) -&gt; bool</code></td><td>снять надетое, вернув предмет в инвентарь</td></tr>
<tr><td><code>game.heal_amount(name) -&gt; i32</code></td><td>сколько HP лечит предмет (<code>0</code> — не лечебный)</td></tr>
<tr><td><code>game.healable_stacks() -&gt; Vec&lt;(String, i32, u32)&gt;</code></td><td>лечебные стеки: имя, лечение, количество</td></tr>
<tr><td><code>game.drink_potion(name) -&gt; bool</code></td><td>выпить: +HP (не выше максимума), −1 из стека</td></tr>
<tr><td><code>game.scroll_effect(name) -&gt; Option&lt;ScrollEffect&gt;</code></td><td>эффект свитка-заклинания по имени предмета</td></tr>
<tr><td><code>game.scroll_stacks() -&gt; Vec&lt;(String, String, u32)&gt;</code></td><td>свитковые стеки: имя, описание эффекта, количество</td></tr>
<tr><td><code>game.use_scroll(name) -&gt; bool</code></td><td>использовать свиток: −1 из стека, срабатывает эффект (<code>heal</code>/<code>fireball</code>/<code>teleport</code>)</td></tr>
<tr><td><code>game.drop_item(name, count) -&gt; bool</code></td><td>выбросить <code>count</code> предметов на свободную клетку рядом с героем</td></tr>
</table></div>
      <p>Как это работает в партии:</p>
      <ul><li>надевание/снятие, выброс и экран характеристик <strong>не тратят ход</strong> (клавиши <code>E</code>, <code>P</code>, <code>D</code>, <code>C</code> обрабатываются экранным слоем); при замене в слоте старый предмет возвращается в инвентарь, а его бонусы снимаются;</li><li>выброшенный предмет снова лежит на карте сущностью-предметом (лечебный сохраняет <code>heal</code>) и подбирается при входе на клетку; если все соседние клетки заняты или непроходимы — выброс отклоняется;</li><li>экран характеристик (<code>C</code>) показывает итоговые HP/атаку/защиту, разбивку «база + экипировка» и содержимое слотов;</li><li><code>heal N</code> имеет смысл только у предметов (<code>item</code>): зелье лечит, но при полном здоровье не тратится; звук глотка — <code>Spell</code>;</li><li>бонусы <code>hp_bonus</code> при надевании сразу добавляются к текущему HP, при снятии HP не превышает уменьшившийся максимум;</li><li>свитки (<code>scroll &lt;эффект&gt;</code> у <code>item</code>) — одноразовые предметы: <code>use_scroll</code> тратит одну штуку из стека и применяет эффект. <code>heal N</code> лечит (на полном здоровье не тратится), <code>fireball N</code> бьёт по всем врагам в радиусе <code>N</code> клеток от героя (урон <code>N + 1</code>, игнорирует защиту), <code>teleport</code> переносит героя в случайную свободную клетку; звук — <code>Spell</code>; после срабатывания проверяется конец игры (огненный шар может добить последнего врага).</li></ul>
      <div class="callout gold"><div class="callout-icon">💡</div><p>Экран инвентаря (<code>I</code>) показывает все стеки с описаниями по типу: лечебное, свиток, ключ, экипировка, прочее. <code>Enter</code> использует предмет (выпить / надеть / сработать свитком), <code>X</code> выбрасывает стек. Быстрые слоты <code>1..9</code> используют предмет из рюкзака без открытия экрана.</p></div>
      <h2>🔑 Ключи и двери</h2>
      <p>Статические описания (<code>src/doors.rs</code>) и рантайм-логика открытия (<code>src/game/state.rs</code>). Состояние открытых дверей живёт в карте партии: клетка превращается в тайл открытой двери, поэтому отдельно сериализовать нечего.</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>pub struct DoorDef { pub lock: String, pub tile: u16, pub open_tile: u16 }
pub struct KeyDef  { pub name: String, pub lock: String }</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Метод <code>Game</code></th><th>Смысл</th></tr>
<tr><td><code>game.door_at(x, y) -&gt; Option&lt;&amp;DoorDef&gt;</code></td><td>запертая дверь в клетке (<code>None</code> — не дверь или уже открыта)</td></tr>
<tr><td><code>game.key_lock(name) -&gt; Option&lt;&amp;str&gt;</code></td><td>замок, который открывает предмет с именем <code>name</code></td></tr>
<tr><td><code>game.has_key_for(lock) -&gt; bool</code></td><td>есть ли в инвентаре ключ от замка</td></tr>
<tr><td><code>game.open_door(x, y) -&gt; bool</code></td><td>открыть дверь ключом: −1 ключ, клетка → <code>open_tile</code></td></tr>
</table></div>
      <p>Как это работает в партии:</p>
      <ul><li>упор в запертую дверь <strong>тратит ход</strong>, герой остаётся на месте;</li><li>ключ ищется по <strong>имени предмета</strong> в инвентаре и расходуется (одна штука из стека); при открытии звучит <code>Sfx::Door</code>;</li><li>без ключа в журнал пишется «Дверь заперта. Нужен ключ «…».»;</li><li>закрытый тайл двери должен быть <code>solid</code>, открытый — <code>walkable</code>; иначе ошибка компиляции <code>.rgl</code>;</li><li>монстры двери не открывают: для них она остаётся стеной;</li><li>из Lua дверь открывается командой <code>world.open_door(x, y)</code> и читается через <code>world.walkable(x, y)</code>.</li></ul>
      <h2>🎮 <code>Game</code> — состояние и цикл партии</h2>
      <div class="table-wrap"><table>
<tr><th>Поле / метод</th><th>Смысл</th></tr>
<tr><td><code>Game::new(def)</code></td><td>создать состояние из описания</td></tr>
<tr><td><code>game.def</code></td><td>статическое описание (мутируется во время игры)</td></tr>
<tr><td><code>game.visible</code> / <code>game.explored</code></td><td>видимые и исследованные клетки</td></tr>
<tr><td><code>game.log</code></td><td>журнал событий (<code>Vec&lt;String&gt;</code>)</td></tr>
<tr><td><code>game.turn</code></td><td>номер текущего хода</td></tr>
<tr><td><code>game.over</code> / <code>game.won</code></td><td>игра завершена / победой</td></tr>
<tr><td><code>game.player()</code></td><td>ссылка на сущность игрока</td></tr>
<tr><td><code>game.inventory()</code></td><td>инвентарь игрока (<code>&amp;Inventory</code>)</td></tr>
<tr><td><code>game.equipment()</code></td><td>экипировка игрока (<code>&amp;Equipment</code>)</td></tr>
<tr><td><code>game.step(input)</code></td><td>один полный ход (игрок → монстры → обзор → итог)</td></tr>
<tr><td><code>game.on_key(input)</code></td><td>хук ввода: породить событие скрипта <code>on_key</code></td></tr>
<tr><td><code>game.drain_sfx()</code></td><td>забрать и очистить очередь звуков шага</td></tr>
<tr><td><code>game.say(msg)</code></td><td>добавить сообщение в журнал</td></tr>
<tr><td><code>game.build_screen()</code></td><td><code>ScreenBuffer</code> запасного размера (headless)</td></tr>
<tr><td><code>game.build_screen_with(w, h)</code></td><td><code>ScreenBuffer</code> ровно <code>w×h</code> под окно терминала</td></tr>
<tr><td><code>game.fallback_screen_size()</code></td><td>запасной размер: <code>max(64, ширина карты) × (высота карты + 7)</code></td></tr>
<tr><td><code>game.render(term)</code></td><td>нарисовать кадр в <code>Terminal</code> (берёт его размер)</td></tr>
</table></div>
      <h3>Порядок <code>step</code></h3>
      <ol><li>Действие игрока (движение / bump-to-attack / подбор / пропуск) — события <code>on_move</code>, <code>on_enter_tile</code>, <code>on_pickup</code>, <code>on_attack</code>, <code>on_kill</code>, <code>on_hurt</code>, <code>on_wait</code>, <code>on_open_door</code>. Действия без хода (надеть, выпить, выбросить, использовать свиток) порождают <code>on_equip</code>, <code>on_drink</code>, <code>on_drop</code>, <code>on_use_scroll</code>.</li><li>Если игра не закончилась — ход всех <code>Hostile</code>-сущностей.</li><li>Пересчёт обзора от новой позиции игрока.</li><li>Проверка победы/поражения — событие <code>on_end</code>.</li><li><code>turn += 1</code>, затем событие <code>on_turn</code> (если игра продолжается).</li></ol>
      <p><code>Confirm</code>, <code>Back</code>, <code>Char(_)</code> и <code>Resize</code> ход <strong>не тратят</strong>: <code>step</code> их игнорирует, а <code>on_key</code> дёргается отдельно через <code>Game::on_key</code>.</p>
      <h2>⌨️ <code>Input</code> — действие из клавиши</h2>
      <div class="table-wrap"><table>
<tr><th>Вариант</th><th>Откуда</th></tr>
<tr><td><code>Up</code> / <code>Down</code> / <code>Left</code> / <code>Right</code></td><td>стрелки или <code>hjkl</code></td></tr>
<tr><td><code>Wait</code></td><td><code>.</code> или <code>5</code></td></tr>
<tr><td><code>Quit</code></td><td><code>q</code> или <code>Ctrl-C</code></td></tr>
<tr><td><code>Confirm</code></td><td><code>Enter</code> или пробел</td></tr>
<tr><td><code>Back</code></td><td><code>Esc</code> или <code>Backspace</code></td></tr>
<tr><td><code>Char(c)</code></td><td>любой другой печатный символ</td></tr>
<tr><td><code>Resize</code></td><td>терминал изменил размер (<code>crossterm::Event::Resize</code>)</td></tr>
</table></div>
      <h2>🖥 <code>term</code> — рендер, ввод и размер окна</h2>
      <div class="table-wrap"><table>
<tr><th>Тип / функция</th><th>Назначение</th></tr>
<tr><td><code>Cell</code></td><td>клетка: <code>ch</code>, <code>fg</code>, <code>bg</code>, <code>bold</code></td></tr>
<tr><td><code>ScreenBuffer</code></td><td>двойной буфер: <code>new</code>, <code>clear</code>, <code>set</code>, <code>set_styled</code>, <code>print</code>, <code>print_styled</code>, <code>fill</code>, <code>blit</code>, <code>cell</code></td></tr>
<tr><td><code>buffer_to_ansi(buf)</code></td><td>сериализация буфера в ANSI truecolor-строку</td></tr>
<tr><td><code>Terminal</code></td><td>raw-режим и альтернативный экран: <code>enter</code>, <code>draw</code>, <code>leave</code>, <code>size()</code></td></tr>
<tr><td><code>terminal_size()</code></td><td>текущий размер терминала <code>Option&lt;(cols, rows)&gt;</code></td></tr>
<tr><td><code>read_key()</code></td><td>блокирующее чтение: клавиша → <code>Input</code>, изменение размера → <code>Input::Resize</code></td></tr>
</table></div>
      <p><code>Terminal::draw</code> при смене размера окна очищает экран (<code>ESC[2J</code>), а экранное приложение пересобирает кадр под новый размер: HUD остаётся внизу, полосы тянутся за шириной, камера следует за героем, меню и справка занимают доступную область. <code>Game::build_screen()</code> и <code>buffer_to_ansi</code> работают <strong>без терминала</strong> — это основа headless-тестов рендера; для проверки адаптивности используйте <code>Game::build_screen_with(w, h)</code>.</p>
      <h2>🔊 <code>sound</code> — процедурные 8-битные звуки</h2>
      <p>Без внешних зависимостей: меандр синтезируется в WAV прямо в коде, проигрывает системный плеер (<code>afplay</code> / <code>paplay</code> / <code>aplay</code>).</p>
      <div class="table-wrap"><table>
<tr><th>Тип / функция</th><th>Назначение</th></tr>
<tr><td><code>Sfx</code></td><td><code>Step</code>, <code>StepSoft</code>, <code>StepWet</code>, <code>Pickup</code>, <code>Attack</code>, <code>Hurt</code>, <code>Kill</code>, <code>Victory</code>, <code>Defeat</code>, <code>Wait</code>, <code>Spell</code>, <code>MenuMove</code>, <code>MenuSelect</code></td></tr>
<tr><td><code>Channel</code> / <code>sound::channel(sfx)</code></td><td>канал звука: <code>Sfx</code> (эффекты), <code>Ui</code> (меню и диалоги), <code>Music</code> (зарезервирован)</td></tr>
<tr><td><code>sound::play(sfx)</code></td><td>неблокирующе поставить звук в очередь (в тестах — no-op); громкость берётся из канала эффекта</td></tr>
<tr><td><code>sound::enabled()</code> / <code>set_enabled(on)</code> / <code>toggle()</code></td><td>глобальный выключатель звука</td></tr>
<tr><td><code>sound::volume()</code> / <code>set_volume(v)</code></td><td>громкость игровых эффектов (0.0–1.0)</td></tr>
<tr><td><code>sound::ui_volume()</code> / <code>set_ui_volume(v)</code></td><td>громкость звуков интерфейса (0.0–1.0)</td></tr>
<tr><td><code>sound::music_volume()</code> / <code>set_music_volume(v)</code></td><td>громкость музыкального слоя</td></tr>
<tr><td><code>sound::render_wav(notes, volume)</code> / <code>preset(sfx)</code></td><td>синтез WAV и ноты пресета</td></tr>
</table></div>
      <p>Звук отключается <code>RL_SFX=off</code> (или <code>0</code>, <code>false</code>, <code>mute</code>, <code>no</code>). В партии <code>M</code> переключает звук, <code>-</code>/<code>+</code> — громкость эффектов. В меню паузы <code>←</code>/<code>→</code> на пунктах «Громкость интерфейса» и «Громкость музыки» меняют её шагом 5%.</p>
      <h2>🔮 <code>script</code> — Lua-скрипты игровой логики</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>script::Script::new(source, map, tiles) -&gt; Result&lt;Script, String&gt;
script.fire(event, snap, args)          // вызвать обработчик события
script.take_commands() -&gt; Vec&lt;Command&gt;  // забрать очередь команд</code></pre></div>
      <p>Типы <code>Command</code>, <code>EventArgs</code>, <code>WorldSnapshot</code>, функция <code>sfx_from_name</code> — в модуле <code>script</code>. Список событий (16), таблица <code>world</code>, API действий и песочница описаны в <a href="#/scripting">🔮 Книге заклинаний</a>; <code>Game</code> сам вызывает <code>fire_script</code> в нужный момент партии.</p>
      <h2>📦 <code>pack</code> — бинарный контейнер <code>.rlpack</code></h2>
      <div class="table-wrap"><table>
<tr><th>Функция</th><th>Назначение</th></tr>
<tr><td><code>pack::pack(&amp;def) -&gt; Vec&lt;u8&gt;</code></td><td>сериализовать <code>GameDef</code> в байты</td></tr>
<tr><td><code>pack::unpack(&amp;bytes) -&gt; Result&lt;GameDef, String&gt;</code></td><td>десериализовать обратно</td></tr>
</table></div>
      <p>Текущий формат — версия 6 (скрипт, тема, поверхности тайлов, экипировка, лечение предметов, ключи и двери). Подробная раскладка полей и правила совместимости версий — в <a href="#/architecture">Чердаках башни</a>.</p>
      <h2>👁 <code>fov</code> — обзор</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>let visible = rl_engine::fov::compute_visible(&amp;map, &amp;tiles, cx, cy, radius);</code></pre></div>
      <p>Клетка видна, если лежит в круге радиуса и прямая от наблюдателя к ней не перекрыта непрозрачными тайлами (алгоритм Брезенхэма).</p>
      <h2>🚪 Запуск игры</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>rl_engine::run(def: GameDef) -&gt; std::io::Result&lt;()&gt;;
rl_engine::run_from_pack(bytes: &amp;[u8]) -&gt; Result&lt;(), String&gt;;</code></pre></div>
      <p><code>run</code> поднимает экранное приложение: главное меню → партия → пауза (<code>Esc</code>) → справка → диалог победы/поражения. <code>run_from_pack</code> — то, что вызывает скомпилированная <code>rlc build</code> игра.</p>
      <h2>🧪 Headless-симуляция</h2>
      <p><code>Game</code> не зависит от терминала — партию можно прогнать в тестах:</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{game, Game, GameDef};
use rl_engine::term::Input;

let def: GameDef = /* ... */;
let mut game = Game::new(def);
while !game.over {
    game.step(Input::Right);
}
let buf = game.build_screen_with(80, 24); // кадр под любой размер окна
let ansi = rl_engine::term::buffer_to_ansi(&amp;buf);
assert_eq!((buf.width, buf.height), (80, 24));</code></pre></div>
      <p>Готовая песочница — <code>game::simulate(&amp;def, bot, max_turns)</code>:</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>let report = game::simulate(&amp;def, |_g| Input::Right, 200);
// report.turns — сыграно ходов, report.over / report.won — исход,
// report.log — последние записи журнала</code></pre></div>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/scripting">🔮 Книга заклинаний</a> — Lua-скрипты: события и API мира.</li><li><a href="#/ui-toolkit">🛠 Мастерская интерфейсов</a> — UI-виджеты с примерами.</li><li><a href="#/architecture">🏰 Чердаки башни</a> — как всё устроено внутри.</li></ul>
    `
  },
  {
    id: "scripting",
    icon: "🔮",
    title: "Книга заклинаний",
    subtitle: "Lua-скриптинг",
    html: `
      <p><code>.rgl</code> описывает <strong>мир</strong>: тайлы, карту, сущности и условие победы. Но что делать, когда игре нужны <strong>свои правила</strong>? Подземелье, что мстит за каждое поднятое золото; босс, впадающий в ярость на половине здоровья; события, реагирующие на каждое действие героя.</p>
      <p>Для этого есть <strong>Lua-скрипты</strong>: отдельный <code>.lua</code>-файл с логикой игры, подключаемый к <code>.rgl</code> директивой <code>script</code>. Скрипт исполняется во <strong>встроенной VM Lua 5.4</strong> (крейт <code>mlua</code>, vendored), поэтому скомпилированная игра не требует установленного Lua и остаётся самодостаточным бинарником.</p>
      <h2>⚡ Как это работает</h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>.rgl (мир) ──► script "logic.lua" ──► парсер ──► GameDef.script
                                                  │
.rlpack (v2, скрипт внутри) ◄─────────────────────┘
                                                  │
                              Game: событие ──► fire_script("on_*")
                                                  │
                              Lua-обработчик ──► команды (say/spawn/...)
                                                  │
                              движок применяет команды ──► журнал, мир</code></pre></div>
      <ol><li>Директива <code>script "logic.lua"</code> в <code>.rgl</code> подключает файл со скриптом (путь — относительно самого <code>.rgl</code>; абсолютные пути тоже работают).</li><li>Скрипт вшивается в <code>.rlpack</code> (формат v2) и вместе с ним — в бинарник.</li><li>Движок порождает <strong>события</strong> (<code>on_start</code>, <code>on_turn</code>, <code>on_move</code>, …) и вызывает одноимённые глобальные функции скрипта.</li><li>Скрипт не меняет состояние игры напрямую: он <strong>складывает команды</strong> (<code>world.say</code>, <code>world.spawn</code>, …) в очередь, а движок применяет их после возврата обработчика.</li></ol>
      <h2>🔌 Подключение: директива <code>script</code></h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>script "logic.lua"</code></pre></div>
      <ul><li>путь разрешается <strong>относительно каталога, где лежит <code>.rgl</code></strong> (при ручном вызове парсера без базы — ошибка);</li><li>допустима <strong>ровно одна</strong> директива <code>script</code> на игру;</li><li>файл читается на этапе парсинга: ошибка чтения или синтаксиса Lua — это ошибка компиляции игры;</li><li>ошибка <strong>выполнения</strong> верхнего уровня (код вне функций) не роняет игру: сообщение попадает в игровой журнал, партия идёт без скрипта.</li></ul>
      <p>Проверить подключение можно командой:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc check examples/script_demo.rgl
# ok: 'Script Demo' — 24x10, 5 tiles, 5 entities, victory=CollectAllItems, script=lua</code></pre></div>
      <h2>🎲 События</h2>
      <p>Обработчик — <strong>глобальная Lua-функция</strong> с именем события. Первый аргумент всегда таблица <code>world</code>; остальные — данные события.</p>
      <div class="table-wrap"><table>
<tr><th>Событие</th><th>Обработчик</th><th>Аргументы</th></tr>
<tr><td>начало игры</td><td><code>on_start</code></td><td><code>world</code></td></tr>
<tr><td>конец полного хода</td><td><code>on_turn</code></td><td><code>world</code></td></tr>
<tr><td>игрок сдвинулся</td><td><code>on_move</code></td><td><code>world, x, y</code></td></tr>
<tr><td>игрок вступил на клетку</td><td><code>on_enter_tile</code></td><td><code>world, имя_тайла, x, y</code></td></tr>
<tr><td>игрок пропустил ход</td><td><code>on_wait</code></td><td><code>world</code></td></tr>
<tr><td>нажата клавиша</td><td><code>on_key</code></td><td><code>world, имя_клавиши</code></td></tr>
<tr><td>подобран предмет</td><td><code>on_pickup</code></td><td><code>world, имя_предмета, x, y</code></td></tr>
<tr><td>атака</td><td><code>on_attack</code></td><td><code>world, атакующий, цель, урон</code></td></tr>
<tr><td>сущность погибла</td><td><code>on_kill</code></td><td><code>world, имя_жертвы, x, y</code></td></tr>
<tr><td>сущность убрана скриптом</td><td><code>on_despawn</code></td><td><code>world, id, имя</code></td></tr>
<tr><td>игрок получил урон</td><td><code>on_hurt</code></td><td><code>world, урон, атакующий</code></td></tr>
<tr><td>игрок открыл дверь</td><td><code>on_open_door</code></td><td><code>world, замок, x, y</code></td></tr>
<tr><td>игрок надел предмет</td><td><code>on_equip</code></td><td><code>world, имя_предмета, слот</code></td></tr>
<tr><td>игрок выпил зелье</td><td><code>on_drink</code></td><td><code>world, имя_предмета, лечение</code></td></tr>
<tr><td>игрок выбросил предмет</td><td><code>on_drop</code></td><td><code>world, имя_предмета, количество, x, y</code></td></tr>
<tr><td>игрок использовал свиток</td><td><code>on_use_scroll</code></td><td><code>world, имя_предмета, эффект</code></td></tr>
<tr><td>игра закончилась</td><td><code>on_end</code></td><td><code>world, won</code></td></tr>
</table></div>
      <p>События <code>on_open_door</code>, <code>on_equip</code>, <code>on_drink</code>, <code>on_drop</code> и <code>on_use_scroll</code> срабатывают при успешном действии (дверь открыта, предмет надет, зелье выпито, предмет выброшен на карту, свиток сработал). Слот в <code>on_equip</code> — машинное имя: <code>weapon</code>, <code>armor</code> или <code>trinket</code>. В <code>on_use_scroll</code> третий аргумент — описание эффекта: «лечение +N HP», «огненный шар (радиус N)» или «телепорт».</p>
      <p>Неопределённый обработчик — не ошибка: событие просто проходит мимо. Имена событий и порядок их срабатывания стабильны:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>on_start
   │
   ▼
ход: on_key (любая клавиша) ─► on_move ─► on_enter_tile / on_pickup /
     on_attack ─► on_kill / on_hurt   (пропуск хода: on_wait)
     on_open_door / on_equip / on_drink / on_drop / on_use_scroll
     (действия без хода)
     (ход монстров: снова on_attack ─► on_kill / on_hurt)
   │
   ▼
on_end (если партия окончена)  ──►  on_turn (в конце хода, если игра идёт)</code></pre></div>
      <h3>Имена клавиш в <code>on_key</code></h3>
      <p><code>on_key</code> видит <strong>все</strong> нажатия — до остальной обработки, включая клавиши, не тратящие ход:</p>
      <div class="table-wrap"><table>
<tr><th>Имя</th><th>Клавиши</th></tr>
<tr><td><code>up</code> / <code>down</code> / <code>left</code> / <code>right</code></td><td>стрелки и <code>h j k l</code></td></tr>
<tr><td><code>wait</code></td><td><code>.</code> или <code>5</code></td></tr>
<tr><td><code>confirm</code> / <code>back</code></td><td><code>Enter</code> / пробел, <code>Esc</code> / <code>Backspace</code></td></tr>
<tr><td><code>quit</code></td><td><code>q</code>, <code>Ctrl-C</code></td></tr>
<tr><td><code>char:&lt;символ&gt;</code></td><td>любая печатная клавиша (например, <code>char:f</code>)</td></tr>
</table></div>
      <p>Буквенные команды (заклинания, подсказки, инвентарь) удобно вешать именно на <code>on_key</code> с префиксом <code>char:</code> — такие клавиши не двигают героя и не тратят ход, поэтому обработчик может безопасно менять состояние скрипта.</p>
      <div class="callout gold"><div class="callout-icon">🎒</div><p><strong>Подбор и инвентарь.</strong> Успешный подбор сначала кладёт предмет в инвентарь игрока (10 слотов, одинаковые имена — в один стек), и только потом стреляет <code>on_pickup</code>. Если инвентарь полон, предмет остаётся на карте и <code>on_pickup</code> не вызывается. Рюкзаком можно управлять из скрипта: читать <code>world.inventory</code> / <code>world.equipment</code> / <code>world.potions</code>, проверять <code>world.has(name)</code> и действовать командами <code>world.take</code> / <code>world.give</code> / <code>world.equip</code> / <code>world.unequip</code> / <code>world.drink</code>. Подробности — <a href="#/runtime-api">Гримуар рантайма</a> и раздел <a href="#рюкзак-экипировка-и-зелья">Рюкзак, экипировка и зелья</a> ниже.</p></div>
      <h2>🌍 Таблица <code>world</code></h2>
      <p>Снимок состояния игры, который движок собирает перед каждым событием.</p>
      <h3>Поля</h3>
      <div class="table-wrap"><table>
<tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
<tr><td><code>turn</code></td><td>число</td><td>номер текущего хода</td></tr>
<tr><td><code>width</code>, <code>height</code></td><td>число</td><td>размер карты в клетках</td></tr>
<tr><td><code>player</code></td><td>сущность</td><td>таблица игрока</td></tr>
<tr><td><code>entities</code></td><td>массив</td><td>все <strong>живые</strong> сущности (игрок, монстры, предметы)</td></tr>
<tr><td><code>items_left</code></td><td>число</td><td>сколько предметов ещё не подобрано</td></tr>
<tr><td><code>hostiles_left</code></td><td>число</td><td>сколько враждебных сущностей живо</td></tr>
<tr><td><code>inventory</code></td><td>таблица</td><td>рюкзак: <code>capacity</code>, <code>used</code>, <code>free</code>, <code>full</code>, <code>items</code></td></tr>
<tr><td><code>equipment</code></td><td>таблица</td><td>экипировка: слоты и суммарные бонусы</td></tr>
<tr><td><code>potions</code></td><td>массив</td><td>лечебные стеки <code>{ name, heal, count }</code></td></tr>
</table></div>
      <h3>Сущность</h3>
      <div class="table-wrap"><table>
<tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
<tr><td><code>id</code></td><td>число</td><td>идентификатор (стабилен; используется в <code>despawn</code>/<code>set_*</code>)</td></tr>
<tr><td><code>name</code></td><td>строка</td><td>отображаемое имя (<code>Hero</code>, <code>Goblin</code>, <code>Gold</code>)</td></tr>
<tr><td><code>tile</code></td><td>строка</td><td>имя тайла сущности</td></tr>
<tr><td><code>x</code>, <code>y</code></td><td>число</td><td>координаты</td></tr>
<tr><td><code>hp</code>, <code>max_hp</code></td><td>число</td><td>здоровье и максимум</td></tr>
<tr><td><code>attack</code>, <code>defense</code></td><td>число</td><td>сила атаки и защита</td></tr>
<tr><td><code>heal</code></td><td>число</td><td>сколько HP лечит предмет (<code>0</code> — не лечебный)</td></tr>
<tr><td><code>alive</code></td><td>bool</td><td>жив ли (в <code>entities</code> всегда <code>true</code>)</td></tr>
<tr><td><code>is_player</code>, <code>is_item</code>, <code>hostile</code></td><td>bool</td><td>роли сущности</td></tr>
</table></div>
      <h3>Рюкзак, экипировка и зелья</h3>
      <div class="table-wrap"><table>
<tr><th>Таблица</th><th>Поля</th></tr>
<tr><td><code>world.inventory</code></td><td><code>capacity</code> (вместимость), <code>used</code> (занято слотов), <code>free</code>, <code>full</code>, <code>items</code> — массив стеков <code>{ name, tile, count }</code></td></tr>
<tr><td><code>world.equipment</code></td><td><code>weapon</code>, <code>armor</code>, <code>trinket</code> — <code>{ name, atk_bonus, def_bonus, hp_bonus }</code> или <code>nil</code>; плюс суммарные <code>atk_bonus</code>, <code>def_bonus</code>, <code>hp_bonus</code></td></tr>
<tr><td><code>world.potions</code></td><td>массив лечебных стеков <code>{ name, heal, count }</code> (только предметы с <code>heal &gt; 0</code>)</td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>lua</span><button class="code-copy" type="button">копировать</button></div><pre><code>-- Скрипт, который сам лечится и экипируется.
function on_hurt(world, damage, attacker)
    if world.player.hp &lt;= 5 and #world.potions &gt; 0 then
        local p = world.potions[1]
        world.say("Пью " .. p.name .. " (+" .. p.heal .. " HP)")
        world.drink(p.name)
    end
end

function on_pickup(world, item, x, y)
    if item == "Sword" then
        world.equip("Sword")              -- команда: применится после обработчика
    end
    if world.has("RedKey") then
        world.say("Ключ при мне, слотов занято: " .. world.inventory.used)
    end
end</code></pre></div>
      <div class="callout blood"><div class="callout-icon">⚠</div><p>Команды отложенные: сразу после <code>world.equip(...)</code> снимок <code>world.equipment</code> ещё показывает старое состояние. Бонус виден со следующего события (<code>on_turn</code>, <code>on_move</code>, …).</p></div>
      <h2>🧙 Функции API</h2>
      <p>Все функции — методы таблицы <code>world</code>. Функции меняют состояние <strong>отложенно</strong>: команды применяются движком после возврата обработчика (см. ниже).</p>
      <h3>Чтение</h3>
      <div class="table-wrap"><table>
<tr><th>Вызов</th><th>Результат</th></tr>
<tr><td><code>world.tile(x, y)</code></td><td>имя тайла в клетке; <code>nil</code> — вне карты</td></tr>
<tr><td><code>world.walkable(x, y)</code></td><td>проходима ли клетка (<code>false</code> — вне карты или стена)</td></tr>
<tr><td><code>world.has(name)</code></td><td>есть ли предмет с таким именем в рюкзаке</td></tr>
<tr><td><code>world.count(name)</code></td><td>сколько предметов с таким именем в рюкзаке</td></tr>
</table></div>
      <h3>Действия</h3>
      <div class="table-wrap"><table>
<tr><th>Вызов</th><th>Что делает</th></tr>
<tr><td><code>world.say(msg)</code></td><td>строка в игровой журнал</td></tr>
<tr><td><code>world.sfx(name)</code></td><td>звуковой эффект (см. список ниже)</td></tr>
<tr><td><code>world.spawn(spec)</code></td><td>создать сущность</td></tr>
<tr><td><code>world.despawn(id)</code></td><td>убрать сущность по <code>id</code></td></tr>
<tr><td><code>world.set_hp(id, hp)</code></td><td>изменить здоровье (не больше <code>max_hp</code>)</td></tr>
<tr><td><code>world.set_attack(id, v)</code></td><td>изменить силу атаки (не меньше 0)</td></tr>
<tr><td><code>world.set_defense(id, v)</code></td><td>изменить защиту (не меньше 0)</td></tr>
<tr><td><code>world.take(name, count)</code></td><td>убрать предметы из рюкзака</td></tr>
<tr><td><code>world.give(name, count)</code></td><td>положить предметы в рюкзак (тайл берётся с карты)</td></tr>
<tr><td><code>world.equip(name)</code></td><td>надеть предмет из рюкзака в его слот</td></tr>
<tr><td><code>world.unequip(slot)</code></td><td>снять предмет из слота <code>weapon</code>/<code>armor</code>/<code>trinket</code></td></tr>
<tr><td><code>world.drink(name)</code></td><td>выпить лечебный предмет</td></tr>
<tr><td><code>world.open_door(x, y)</code></td><td>открыть запертую дверь ключом из рюкзака</td></tr>
</table></div>
      <h3>Параметры <code>world.spawn(spec)</code></h3>
      <div class="table-wrap"><table>
<tr><th>Поле</th><th>Обязательно</th><th>По умолчанию</th></tr>
<tr><td><code>tile</code></td><td><strong>да</strong></td><td>— (имя тайла из <code>.rgl</code>)</td></tr>
<tr><td><code>x</code>, <code>y</code></td><td><strong>да</strong></td><td>—</td></tr>
<tr><td><code>name</code></td><td>нет</td><td>имя тайла</td></tr>
<tr><td><code>hp</code></td><td>нет</td><td><code>1</code></td></tr>
<tr><td><code>max_hp</code></td><td>нет</td><td><code>hp</code></td></tr>
<tr><td><code>attack</code></td><td>нет</td><td><code>0</code></td></tr>
<tr><td><code>defense</code></td><td>нет</td><td><code>0</code></td></tr>
<tr><td><code>hostile</code></td><td>нет</td><td><code>false</code></td></tr>
<tr><td><code>item</code></td><td>нет</td><td><code>false</code></td></tr>
</table></div>
      <p>Спавн не выполнится, если тайл не объявлен, клетка непроходима, занята сущностью или вне карты — в журнал попадёт сообщение <code>Скрипт: …</code>.</p>
      <h3>Звуки (<code>world.sfx</code>)</h3>
      <p><code>step</code>, <code>step_soft</code>, <code>step_wet</code>, <code>pickup</code>, <code>attack</code>, <code>hurt</code>, <code>kill</code>, <code>victory</code>, <code>defeat</code>, <code>wait</code>, <code>spell</code>, <code>door</code>, <code>menu_move</code>, <code>menu_select</code>. Неизвестное имя — ошибка обработчика (см. «Безопасность»).</p>
      <div class="callout gold"><div class="callout-icon">💡</div><p><code>step_soft</code> / <code>step_wet</code> — варианты шага по мягкой и влажной поверхности; движок сам подбирает звук шага по поверхности тайла (<code>soft</code> / <code>wet</code> / <code>stone</code> во флагах <code>tile</code>), а скрипт может воспроизвести их намеренно — например, для эха или подсказки игроку.</p></div>
      <h2>📜 Команды: почему не «здесь и сейчас»</h2>
      <p>Скрипт не мутирует состояние игры напрямую. Вызовы <code>say</code>, <code>spawn</code>, <code>set_hp</code> и т.д. <strong>накапливаются в очереди</strong>, а движок применяет их после успешного возврата обработчика. Что это даёт:</p>
      <ul><li>если обработчик упал с ошибкой, <strong>половинно применённые изменения не остаются</strong> — состояние мира остаётся согласованным;</li><li>события и мир обновляются детерминированно: сначала вся логика события, потом применение;</li><li>сам движок и скрипт работают с одним состоянием без гонок.</li></ul>
      <h2>🛡 Безопасность</h2>
      <p>Скрипт — чужой код в процессе игры, поэтому у VM есть четыре ограничителя:</p>
      <div class="table-wrap"><table>
<tr><th>Защита</th><th>Механизм</th></tr>
<tr><td>Ошибки обработчиков</td><td>каждый вызов обёрнут в pcall-семантику: ошибка уходит в игровой журнал, партия продолжается</td></tr>
<tr><td>Бесконечные циклы</td><td>хук по инструкциям VM: обработчик, выполнивший &gt; 10 млн инструкций, прерывается с ошибкой</td></tr>
<tr><td>Жор памяти</td><td>лимит состояния Lua — 16 МиБ</td></tr>
<tr><td>Песочница</td><td>VM не открывает библиотеки <code>io</code>/<code>os</code>/<code>debug</code>, а имена <code>require</code>, <code>load</code>, <code>loadstring</code>, <code>dofile</code> принудительно обнуляются — у скрипта нет пути к файловой системе и процессу</td></tr>
</table></div>
      <p>Ошибки верхнего уровня (компиляция, выполнение кода вне функций) видны сразу: они попадают в журнал при старте партии, и игра стартует без скрипта.</p>
      <h2>📖 Пример: <code>examples/script_demo.lua</code></h2>
      <p>Полный пример — <code>examples/script_demo.rgl</code> + <code>examples/script_demo.lua</code>. Фрагменты:</p>
      <div class="code-block"><div class="code-head"><span>lua</span><button class="code-copy" type="button">копировать</button></div><pre><code>-- Счётчик убийств — обычная переменная модуля (живёт всю партию).
local kills = 0

function on_start(world)
    world.say("Скрипт активен. Ход: " .. world.turn)
    world.say("Цель: собрать золото. Осталось: " .. world.items_left)
end

-- За каждое поднятое золото подземелье «мстит»: спавнит гоблина.
function on_pickup(world, item, x, y)
    if item ~= "Gold" then return end
    world.say("Золотая лихорадка! Из тени появляется гоблин...")
    world.sfx("kill")
    for dx = -1, 1 do
        for dy = -1, 1 do
            local nx, ny = world.player.x + dx, world.player.y + dy
            if world.walkable(nx, ny) then
                world.spawn({
                    tile = "goblin", x = nx, y = ny,
                    hp = 3, attack = 2, defense = 0, hostile = true,
                })
                return
            end
        end
    end
end

function on_kill(world, victim, x, y)
    if victim == "Goblin" then
        kills = kills + 1
        world.say("Гоблин повержен! Всего убито: " .. kills)
    end
end

function on_end(world, won)
    if won then
        world.say("Победа! Убито гоблинов: " .. kills)
        world.sfx("victory")
    else
        world.say("Поражение... Убито гоблинов: " .. kills)
        world.sfx("defeat")
    end
end</code></pre></div>
      <p>Запуск демо:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc run examples/script_demo.rgl
# или
./target/release/rlc build examples/script_demo.rgl -o script_demo &amp;&amp; ./script_demo</code></pre></div>
      <h2>🧩 Модульный стиль</h2>
      <p>Обработчики обязаны быть <strong>глобальными</strong> (так VM их находит), а всё остальное лучше делать <code>local</code>: состояние партии, вспомогательные функции, константы. Так скрипт похож на модуль с приватной начинкой и тонким слоем публичных обработчиков — глобальное пространство VM не засоряется:</p>
      <div class="code-block"><div class="code-head"><span>lua</span><button class="code-copy" type="button">копировать</button></div><pre><code>-- состояние партии: локальная таблица уровня модуля
local state = { kills = 0, spell_charges = 3 }

-- помощники: локальные функции (событиями не являются)
local function cell_free(world, x, y)
    for i = 1, #world.entities do
        local e = world.entities[i]
        if e.x == x and e.y == y then return false end
    end
    return true
end

-- «публичный интерфейс»: глобальные обработчики = имена событий
function on_kill(world, victim, x, y)
    state.kills = state.kills + 1
end</code></pre></div>
      <p>Полноценные примеры такого стиля:</p>
      <ul><li><code>examples/ashen_crypt.lua</code> («Пепельный Склеп»: тема inferno, зоны поверхностей, босс с яростью, заклинание с лимитом зарядов) — 12 событий и весь API мира;</li><li><code>examples/hollow_depths.lua</code> («Hollow Depths»: 5 зон, огненный шар по <code>char:f</code>, ожоги лавой, алтари-лечилки, подкрепления за реликвии и босс «AbyssLord» во второй фазе);</li><li><code>examples/inventory_script_demo.lua</code> («Рюкзак под скриптом»: сам надевает меч, пьёт зелье на малом HP, выдаёт кость за убийство и открывает двери по <code>char:o</code>).</li></ul>
      <p>Запуск демо с рюкзаком:</p>
      <div class="code-block"><div class="code-head"><span>bash</span><button class="code-copy" type="button">копировать</button></div><pre><code>./target/release/rlc run examples/inventory_script_demo.rgl</code></pre></div>
      <h2>🩹 Типичные ошибки</h2>
      <div class="table-wrap"><table>
<tr><th>Симптом</th><th>Причина и решение</th></tr>
<tr><td><code>unknown directive 'script'</code> в старом <code>rlc</code></td><td>соберите свежий компилятор: <code>cargo build --release</code></td></tr>
<tr><td><code>only one 'script' directive allowed</code></td><td>в <code>.rgl</code> две директивы <code>script</code></td></tr>
<tr><td><code>cannot read script '...'</code></td><td>файл не найден или путь неверен (проверьте каталог <code>.rgl</code>)</td></tr>
<tr><td><code>script: относительный путь требует базового каталога</code></td><td>парсер вызван без базы — используйте <code>rlc</code> или <code>parse_with_base</code></td></tr>
<tr><td>Ошибка Lua в журнале при старте</td><td>синтаксис или код верхнего уровня; правьте <code>.lua</code></td></tr>
<tr><td><code>world.spawn: обязательное поле 'tile'</code></td><td>в <code>spec</code> нет обязательного поля</td></tr>
<tr><td><code>неизвестный звук '...'</code></td><td>опечатка в имени для <code>world.sfx</code></td></tr>
<tr><td>Бонус экипировки «не применился»</td><td>команды отложенные: снимок обновится со следующего события</td></tr>
<tr><td><code>world.give</code> ничего не добавил</td><td>рюкзак полон — в журнал попадёт <code>Скрипт: инвентарь полон …</code></td></tr>
<tr><td><code>Дверь заперта. Нужен ключ …</code></td><td>у <code>world.open_door</code> нет подходящего ключа в рюкзаке</td></tr>
<tr><td>Обработчик «пропал»</td><td>функция должна быть <strong>глобальной</strong> (<code>function on_turn(...)</code>), не <code>local</code></td></tr>
</table></div>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/rgl-language">📜 Кодекс подземелий</a> — директива <code>script</code> и весь <code>.rgl</code>.</li><li><a href="#/runtime-api">🧙 Гримуар рантайма</a> — <code>GameDef.script</code>, headless-симуляции.</li><li><a href="#/first-project-guide">🗺 Первый квест</a> — своя игра с нуля.</li></ul>
    `
  },
  {
    id: "ui-toolkit",
    icon: "🛠",
    title: "Мастерская интерфейсов",
    subtitle: "модуль `ui`",
    html: `
      <p>Модуль <code>rl_engine::ui</code> — набор строительных блоков для ретро-RPG интерфейсов: компоновка, рамки, лейблы, меню, диалоги, полосы прогресса, подсказки клавиш и цветовые темы. Все виджеты рисуют в <code>ScreenBuffer</code>, не зависят от терминала и от его размера: размер приходит только через <code>Rect</code> области. Поэтому один и тот же экран легко растянуть на любое окно и проверить headless — так устроено встроенное приложение движка (меню, пауза, справка, финальные диалоги).</p>
      <h2>🎨 Палитра <code>ui::palette</code></h2>
      <p>Цвета по умолчанию для ретро-RPG стиля:</p>
      <div class="table-wrap"><table>
<tr><th>Константа</th><th>RGB</th><th>Для чего</th></tr>
<tr><td><code>GOLD</code></td><td><code>(255, 200, 60)</code></td><td>заголовки, курсоры, акценты</td></tr>
<tr><td><code>PARCHMENT</code></td><td><code>(230, 220, 180)</code></td><td>основной текст</td></tr>
<tr><td><code>STONE</code></td><td><code>(140, 140, 150)</code></td><td>неактивные элементы, подсказки</td></tr>
<tr><td><code>BLOOD</code></td><td><code>(210, 70, 70)</code></td><td>опасность, поражение</td></tr>
<tr><td><code>MOSS</code></td><td><code>(110, 190, 110)</code></td><td>здоровье, успех</td></tr>
<tr><td><code>MANA</code></td><td><code>(100, 150, 230)</code></td><td>магия, информация</td></tr>
<tr><td><code>NIGHT</code></td><td><code>(10, 10, 22)</code></td><td>фон всего экрана</td></tr>
<tr><td><code>PANEL_BG</code></td><td><code>(24, 22, 44)</code></td><td>фон панелей и меню</td></tr>
<tr><td><code>HIGHLIGHT_BG</code></td><td><code>(64, 52, 120)</code></td><td>фон выделенного пункта</td></tr>
</table></div>
      <p>Любой цвет можно заменить полями виджета (<code>fg</code>, <code>bg</code>, <code>selected_fg</code>, …).</p>
      <h2>🌗 Цветовые темы: <code>ui::Theme</code></h2>
      <p><code>Theme</code> — именованный набор цветов интерфейса: фон экрана, панели, выделенный пункт меню, «золото», текст, «камень» и акценты (кровь / мох / мана). Встроенные пресеты задаются директивой <code>theme &lt;имя&gt;</code> в <code>.rgl</code> и окрашивают всё экранное приложение (игровой экран, меню, диалоги):</p>
      <div class="table-wrap"><table>
<tr><th>Тема</th><th>Настроение</th></tr>
<tr><td><code>night</code></td><td>тёмно-синяя ночь — цвета <a href="#палитра-ui-palette"><code>palette</code></a> (по умолчанию)</td></tr>
<tr><td><code>day</code></td><td>светлый пергамент, тёмные «чернила»</td></tr>
<tr><td><code>inferno</code></td><td>тёмно-багровая, огненные акценты</td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::ui::Theme;

let theme = Theme::by_name("inferno").unwrap_or_default();
// theme.night, theme.panel_bg, theme.gold, theme.parchment, ...

let label = Label::new("Пепельный Склеп").fg(theme.gold);
// вместо Label::new("...").fg(palette::GOLD)</code></pre></div>
      <p>Поля темы открыты: можно собрать свою тему и подставить её во все виджеты, не вытаскивая цвета из <code>palette</code> по отдельности. Имена встроенных тем — в <code>Theme::NAMES</code>; разбор по имени — <code>Theme::by_name</code> (регистронезависимо).</p>
      <h2>📐 Компоновка: <code>Rect</code> и <code>Size</code></h2>
      <h3><code>Rect</code> — прямоугольная область</h3>
      <div class="table-wrap"><table>
<tr><th>Поле / метод</th><th>Смысл</th></tr>
<tr><td><code>x</code>, <code>y</code></td><td>левый верхний угол</td></tr>
<tr><td><code>w</code>, <code>h</code></td><td>ширина и высота в символах</td></tr>
<tr><td><code>new(x, y, w, h)</code></td><td>создать область</td></tr>
<tr><td><code>right()</code> / <code>bottom()</code></td><td>координата сразу за краем</td></tr>
<tr><td><code>is_empty()</code></td><td>пуста ли область</td></tr>
<tr><td><code>inner(pad)</code></td><td>внутренняя область с отступами</td></tr>
<tr><td><code>centered(w, h)</code></td><td>центрировать размер <code>w×h</code> в области</td></tr>
<tr><td><code>contains(x, y)</code></td><td>попадает ли точка в область</td></tr>
<tr><td><code>split_v(&amp;[Size])</code></td><td>деление по вертикали (сверху вниз)</td></tr>
<tr><td><code>split_h(&amp;[Size])</code></td><td>деление по горизонтали (слева направо)</td></tr>
</table></div>
      <h3><code>Size</code> — доля в компоновке</h3>
      <div class="table-wrap"><table>
<tr><th>Вариант</th><th>Смысл</th></tr>
<tr><td><code>Size::Fixed(n)</code></td><td>ровно <code>n</code> символов/строк</td></tr>
<tr><td><code>Size::Fill</code></td><td>всё оставшееся место (делится между <code>Fill</code>)</td></tr>
<tr><td><code>Size::Percent(p)</code></td><td><code>p</code> процентов от общего размера</td></tr>
</table></div>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{Rect, Size};

let screen = Rect::new(0, 0, 80, 24);
let parts = screen.split_v(&amp;[
    Size::Fixed(1),  // строка заголовка
    Size::Fill,      // всё остальное — игровое поле
    Size::Fixed(3),  // три строки футера
]);
// parts[0] = 80x1 сверху, parts[1] = 80x20 в центре, parts[2] = 80x3 снизу</code></pre></div>
      <h3><code>Align</code> — выравнивание текста</h3>
      <p><code>Align::Left</code> (по умолчанию), <code>Align::Center</code>, <code>Align::Right</code>.</p>
      <h2>🖼 Рамки: <code>FrameStyle</code> и <code>draw_frame</code></h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{draw_frame, FrameStyle, palette, Rect};

let mut buf = /* ScreenBuffer */;
let style = FrameStyle::double(palette::GOLD)   // ╔═╗║╚╝, полужирно
    .with_bg(palette::NIGHT);
draw_frame(&amp;mut buf, Rect::new(0, 0, 40, 10), Some("Таверна"), style);</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Конструктор / функция</th><th>Смысл</th></tr>
<tr><td><code>FrameStyle::single(fg)</code></td><td>одинарные линии <code>┌─┐│└┘</code></td></tr>
<tr><td><code>FrameStyle::double(fg)</code></td><td>двойные линии <code>╔═╗║╚╝</code>, полужирно</td></tr>
<tr><td><code>.with_bg(bg)</code></td><td>цвет фона клеток рамки</td></tr>
<tr><td><code>.bold(v)</code></td><td>полужирное начертание</td></tr>
<tr><td><code>draw_frame(buf, rect, title, style)</code></td><td>рамка + заголовок <code>[ ... ]</code> по центру верхней линии</td></tr>
<tr><td><code>fill_rect(buf, rect, ch, fg, bg, bold)</code></td><td>заливка области</td></tr>
<tr><td><code>clear_rect(buf, rect, bg)</code></td><td>очистка области (пробелы с фоном)</td></tr>
</table></div>
      <h2>🏷 <code>Label</code> — текстовый лейбл</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{Align, Label, palette, Rect};

Label::new("Золото: 3/6")
    .fg(palette::GOLD)
    .bold()
    .align(Align::Center)
    .render(&amp;mut buf, Rect::new(0, 0, 20, 1));</code></pre></div>
      <p>Билдеры: <code>.fg(color)</code>, <code>.bg(color)</code>, <code>.bold()</code>, <code>.align(Align)</code>. Текст автоматически обрезается по ширине области.</p>
      <h2>📋 <code>Menu</code> — меню выбора</h2>
      <p>Меню с навигацией, прокруткой, неактивными пунктами и цифровыми хоткеями.</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{Menu, MenuResult, Rect};
use rl_engine::term::Input;

let mut menu = Menu::new("Главное меню")
    .items(["Новая игра", "Управление", "Выход"])
    .hint("↑↓ — выбор   Enter — ок   Esc — выход");

loop {
    menu.render_centered(&amp;mut buf, Rect::new(0, 0, 64, 22));
    match menu.handle_input(read_key()) {
        MenuResult::Selected(0) =&gt; break,        // «Новая игра»
        MenuResult::Selected(1) =&gt; { /* справка */ }
        MenuResult::Selected(_) =&gt; break,        // «Выход»
        MenuResult::Cancelled =&gt; break,          // Esc
        MenuResult::None =&gt; {}                   // навигация
    }
}</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Метод / поле</th><th>Смысл</th></tr>
<tr><td><code>Menu::new(title)</code></td><td>меню с заголовком и ретро-стилем</td></tr>
<tr><td><code>.item(label)</code></td><td>активный пункт</td></tr>
<tr><td><code>.item_disabled(label)</code></td><td>неактивный пункт (навигация его пропускает)</td></tr>
<tr><td><code>.items(iter)</code></td><td>несколько активных пунктов</td></tr>
<tr><td><code>.hint(text)</code> / <code>.without_hint()</code></td><td>подсказка внизу окна</td></tr>
<tr><td><code>.selected(i)</code></td><td>стартовый выбор</td></tr>
<tr><td><code>handle_input(input)</code></td><td><code>MenuResult::None</code> / <code>Selected(i)</code> / <code>Cancelled</code></td></tr>
<tr><td><code>desired_size()</code></td><td>минимальный размер окна</td></tr>
<tr><td><code>render(buf, rect)</code> / <code>render_centered(buf, area)</code></td><td>отрисовка</td></tr>
</table></div>
      <p>Управление: <code>↑↓</code> (<code>k</code>/<code>j</code>) — пункты, <code>Enter</code>/<code>пробел</code> — выбор, <code>1</code>…<code>9</code> — быстрый выбор, <code>Esc</code>/<code>q</code> — отмена.</p>
      <h2>💬 <code>Dialog</code> — модальное окно</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{Dialog, DialogResult};

let mut dlg = Dialog::new("Вопрос")
    .line("Сразиться с костяным стражем?")
    .button("Да")
    .button("Нет");

match dlg.handle_input(input) {
    DialogResult::Button(0) =&gt; { /* «Да» */ }
    DialogResult::Button(1) =&gt; { /* «Нет» */ }
    DialogResult::Cancelled =&gt; { /* Esc */ }
    DialogResult::None =&gt; {}
}</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Метод</th><th>Смысл</th></tr>
<tr><td><code>Dialog::new(title)</code></td><td>пустое окно</td></tr>
<tr><td><code>.line(text)</code></td><td>строка текста</td></tr>
<tr><td><code>.button(text)</code></td><td>кнопка</td></tr>
<tr><td><code>Dialog::message(title, lines)</code></td><td>простое окно с одной кнопкой <code>OK</code></td></tr>
<tr><td><code>handle_input(input)</code></td><td><code>DialogResult::None</code> / <code>Button(i)</code> / <code>Cancelled</code></td></tr>
<tr><td><code>desired_size()</code></td><td>минимальный размер окна</td></tr>
<tr><td><code>render</code> / <code>render_centered</code></td><td>отрисовка</td></tr>
</table></div>
      <p>Управление: <code>←→</code> (<code>↑↓</code>) — кнопки, <code>Enter</code>/<code>пробел</code> — нажать, <code>1</code>…<code>9</code> — мгновенно, <code>Esc</code>/<code>q</code> — отмена.</p>
      <h2>📊 <code>ProgressBar</code> — полоса прогресса</h2>
      <p>Рисует <code>[██████░░░░] 6/10</code> в стиле ретро-RPG.</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{palette, ProgressBar, Rect};

ProgressBar::new(hp, max_hp)
    .fg(palette::MOSS)                 // заполненная часть
    .empty_fg(palette::STONE)          // пустая часть
    .bg(palette::NIGHT)                // фон
    .show_numbers(true)                // числа справа
    .render(&amp;mut buf, Rect::new(1, 0, 22, 1));</code></pre></div>
      <p>При <code>value = 0</code> и <code>max = 0</code> деления на ноль не происходит (max трактуется как 1). Цвет заполнения можно менять динамически (например, краснеть при низком HP).</p>
      <h2>⌨️ <code>KeyHints</code> — подсказки клавиш</h2>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{KeyHints, Rect};

KeyHints::new()
    .add("↑↓←→", "ход")
    .add(".", "ждать")
    .add("Esc", "пауза")
    .colors(gold, parchment)          // цвета клавиш и подписей (по умолчанию — ретро-палитра)
    .render(&amp;mut buf, Rect::new(1, 23, 60, 1));</code></pre></div>
      <p>Клавиши рисуются золотым полужирным (<code>[Enter]</code>), действия — цветом пергамента. Лишние подсказки обрезаются по правому краю области.</p>
      <h2>🧩 Сборка экрана из виджетов</h2>
      <p>Типичный паттерн: один <code>ScreenBuffer</code> на кадр, компоновка через <code>split_v</code>, виджеты рисуют в свои <code>Rect</code>:</p>
      <div class="code-block"><div class="code-head"><span>rust</span><button class="code-copy" type="button">копировать</button></div><pre><code>use rl_engine::{
    clear_rect, draw_frame, Align, FrameStyle, KeyHints, Label,
    palette, Rect, Size,
};

let area = Rect::new(0, 0, 64, 20);
clear_rect(&amp;mut buf, area, Some(palette::NIGHT));

// Три полосы: заголовок / контент / футер.
let parts = area.split_v(&amp;[Size::Fixed(2), Size::Fill, Size::Fixed(2)]);

draw_frame(&amp;mut buf, parts[0], Some("Склеп"), FrameStyle::double(palette::GOLD));
draw_frame(&amp;mut buf, parts[1], None, FrameStyle::single(palette::STONE));

Label::new("Ход 12 · HP 9/14")
    .fg(palette::PARCHMENT)
    .align(Align::Center)
    .render(&amp;mut buf, parts[0].inner(1));

KeyHints::new().add("Esc", "пауза").render(&amp;mut buf, parts[2].inner(1));</code></pre></div>
      <h2>🎮 Как это уже используется</h2>
      <p>Встроенное приложение движка (<code>rl_engine::run</code>) целиком собрано на <code>ui</code>: <code>Menu</code> (главное меню и пауза), <code>Dialog</code> (справка, победа/поражение), <code>ProgressBar</code> и <code>KeyHints</code> в HUD партии, лейблы-баннеры в меню. Каждый экран — это <code>Rect</code>, посчитанный от размера терминала: приложение пересобирает кадр под новое окно (<code>Input::Resize</code>), HUD держится у нижнего края, а меню и диалоги центрируются в доступной области. Как устроена экранная машина — в <a href="#/architecture">Чердаках башни</a>.</p>
      <p>Если вам нужен <strong>свой</strong> экран (инвентарь, магазин, экран уровней) — используйте те же виджеты: создайте свой <code>ScreenBuffer</code>, разложите его через <code>split_v</code>/<code>split_h</code> и нарисуйте <code>Menu</code>/<code>Dialog</code>/<code>Label</code>.</p>
      <h2>💡 Советы мастерской</h2>
      <ul><li><strong>Центрирование:</strong> <code>Rect::centered(w, h)</code> или <code>render_centered</code> — не считайте координаты вручную.</li><li><strong>Прокрутка меню</strong> уже встроена: выбранный пункт всегда виден.</li><li><strong>Неактивные пункты</strong> (<code>item_disabled</code>) удобны для «заблокированных» действий — навигация их пропускает.</li><li><strong>Тестируемость:</strong> любой виджет рисуется в <code>ScreenBuffer</code>, а результат можно проверить без терминала (см. тесты в <code>src/ui/tests.rs</code>).</li></ul>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/first-project-guide">🗺 Первый квест</a> — свой интерфейс в своей игре.</li><li><a href="#/architecture">🏰 Чердаки башни</a> — как устроены <code>ScreenBuffer</code> и рендер.</li></ul>
    `
  },
  {
    id: "architecture",
    icon: "🏰",
    title: "Чердаки башни",
    subtitle: "архитектура движка",
    html: `
      <p>Эта страница для тех, кто хочет заглянуть под капот: слои движка, пайплайн компиляции, формат <code>.rlpack</code>, обзор (FOV), рендер и экранная машина игрового цикла.</p>
      <h2>🗺 Карта проекта</h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>rl-engine/
├── Cargo.toml                 # пакет rl-engine: lib + bin rlc + bin rl-launcher
├── README.md                  # главная страница вики
├── docs/                      # страницы вики (этот раздел)
├── bin/windows/               # готовые .exe для Windows (rlc, rl-launcher)
├── examples/
│   ├── tiny_dungeon.rgl       # простой пример игры
│   ├── inventory_demo.rgl     # инвентарь: стеки и лимит слотов
│   ├── equip_demo.rgl         # экипировка и зелья против скелетов
│   ├── door_demo.rgl          # ключи и двери: цепочка из двух замков
│   ├── inventory_script_demo.rgl/.lua # рюкзак под управлением Lua
│   ├── script_demo.rgl/.lua   # пример игры со скриптом
│   ├── ashen_crypt.rgl/.lua   # демо: темы, поверхности, все события
│   └── hollow_depths.rgl/.lua # большая игра: 5 зон, босс, Lua-логика
├── src/
│   ├── lib.rs                 # публичный API и реэкспорты
│   ├── tile.rs                # TileDef, Color, Surface, имена цветов
│   ├── map.rs                 # GameMap (сетка тайлов)
│   ├── entity.rs              # Entity, Ai
│   ├── inventory.rs           # Inventory, Item: слоты и стеки
│   ├── equipment.rs           # EquipSlot, EquipRecipe, Equipment
│   ├── doors.rs               # DoorDef, KeyDef: запертые двери и ключи
│   ├── fov.rs                 # обзор (Брезенхэм, line-of-sight)
│   ├── term.rs                # рендер (ANSI truecolor), ввод, размер окна
│   ├── pack.rs                # бинарный формат .rlpack
│   ├── ui/
│   │   ├── mod.rs             # реэкспорты модуля ui
│   │   ├── layout.rs          # Rect, Size, компоновка
│   │   ├── frame.rs           # рамки и заливки
│   │   ├── theme.rs           # Theme, палитра (night/day/inferno)
│   │   ├── widgets/           # Label, Menu, Dialog, ProgressBar, KeyHints
│   │   └── tests.rs           # тесты виджетов и тем
│   ├── game/
│   │   ├── mod.rs             # реэкспорты модуля game
│   │   ├── state.rs           # GameDef, Game: шаг, бой, инвентарь, экипировка, двери
│   │   ├── app.rs             # экранное приложение (меню → игра → пауза)
│   │   ├── screen.rs          # игровой экран и HUD под размер терминала
│   │   ├── sim.rs             # headless-симуляция (simulate, SimReport)
│   │   └── tests.rs           # тесты логики, инвентаря, экрана, переходов
│   ├── script/
│   │   ├── mod.rs             # реэкспорты модуля script
│   │   ├── types.rs           # Command, EventArgs, WorldSnapshot, SpawnSpec
│   │   ├── vm.rs              # Lua VM, API мира, песочница
│   │   └── tests.rs           # тесты скриптового ядра
│   ├── sound/
│   │   ├── mod.rs             # реэкспорты модуля sound
│   │   ├── presets.rs         # Sfx и пресеты (ноты эффектов)
│   │   ├── player.rs          # очередь, громкости, проигрывание
│   │   ├── synth.rs           # WAV-синтез меандра
│   │   └── tests.rs           # тесты звука
│   ├── rlc/
│   │   ├── mod.rs             # CLI-команды rlc (build/pack/run/check/new)
│   │   ├── parser.rs          # парсер .rgl
│   │   ├── codegen.rs         # генерация временного крейта
│   │   ├── build.rs           # запуск cargo build
│   │   └── scaffold.rs        # rlc new: скелет нового проекта
│   ├── launcher/
│   │   └── mod.rs             # rl-launcher: ОС, зависимости, обновления, установка
│   └── bin/
│       ├── rlc.rs             # точка входа компилятора
│       └── rl-launcher.rs     # точка входа лаунчера
└── tests/
    └── integration.rs         # сквозные тесты на примерах игр</code></pre></div>
      <div class="callout gold"><div class="callout-icon">💡</div><p>Крупные разделы движка — папки с модулями (<code>ui/</code>, <code>game/</code>, <code>script/</code>, <code>sound/</code>): каждый файл отвечает за одну задачу, а <code>mod.rs</code> реэкспортирует публичные имена, поэтому публичный API не зависит от внутренней раскладки.</p></div>
      <h2>🧬 Слои движка</h2>
      <div class="table-wrap"><table>
<tr><th>Слой</th><th>Модули</th><th>Ответственность</th></tr>
<tr><td>Данные мира</td><td><code>tile</code>, <code>map</code>, <code>entity</code></td><td>что такое тайл, карта и сущность</td></tr>
<tr><td>Правила</td><td><code>fov</code>, <code>game</code></td><td>обзор, ходы, бой, победа/поражение</td></tr>
<tr><td>Предметы</td><td><code>inventory</code></td><td>инвентарь игрока: слоты, стеки, лимит</td></tr>
<tr><td>Экипировка</td><td><code>equipment</code></td><td>надетые предметы и их бонусы к характеристикам</td></tr>
<tr><td>Двери</td><td><code>doors</code></td><td>запертые двери и предметы-ключи к ним</td></tr>
<tr><td>Скриптинг</td><td><code>script</code></td><td>Lua 5.4 VM: события, <code>world</code>-API, команды от скрипта</td></tr>
<tr><td>Представление</td><td><code>term</code>, <code>ui</code></td><td>буфер экрана, ANSI-рендер, ввод, виджеты</td></tr>
<tr><td>Звук</td><td><code>sound</code></td><td>процедурные 8-bit эффекты (WAV-синтез + системный плеер)</td></tr>
<tr><td>Хранилище</td><td><code>pack</code></td><td>бинарная сериализация <code>GameDef</code></td></tr>
<tr><td>Тулчейн</td><td><code>rlc</code>, <code>launcher</code></td><td><code>.rgl</code> → <code>.rlpack</code> → бинарник; ОС, установка, обновления</td></tr>
</table></div>
      <p>Ключевое разделение: <strong><code>Game</code> (логика) не знает о терминале</strong>. Он умеет только <code>step(Input)</code> и <code>build_screen_with(w, h) -&gt; ScreenBuffer</code>. Всё, что касается raw-режима, размера окна и клавиш, живёт в <code>term</code> и в обёртке <code>run</code>. Звук устроен аналогично: <code>Game</code> лишь складывает события шага в очередь (<code>drain_sfx</code>), а проигрыванием занимается экранный слой через <code>sound::play</code>. Инвентарь и экипировка — простое рантайм-состояние <code>Game</code> (в <code>.rlpack</code> не пишется): <code>pickup_at</code> кладёт предмет в слоты, а при полном инвентаре оставляет его на карте; <code>equip_item</code>/<code>drink_potion</code> меняют надетые предметы и здоровье героя. Двери живут в самой карте партии: <code>open_door</code> превращает клетку в тайл открытой двери и тратит ключ из инвентаря, поэтому отдельного состояния «открытые двери» не нужно.</p>
      <h2>⚙️ Пайплайн <code>rlc build</code></h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>game.rgl ──► parser ──► GameDef ──► pack ──► game.rlpack
                                        │
                                        ▼
                              codegen: временный крейт
                              (Cargo.toml + main.rs + include_bytes!)
                                        │
                                        ▼
                              cargo build --release
                                        │
                                        ▼
                              OUT (бинарник) + OUT.rlpack (копия)</code></pre></div>
      <ol><li><strong>Парсинг</strong> (<code>rlc/parser.rs</code>): построчные директивы → <code>GameDef</code>.</li><li><strong>Упаковка</strong> (<code>pack.rs</code>): <code>GameDef</code> → байты <code>.rlpack</code>.</li><li><strong>Генерация кода</strong> (<code>rlc/codegen.rs</code>): создаётся крейт, чей <code>main.rs</code> содержит <code>include_bytes!("../game.rlpack")</code> и вызов <code>rl_engine::run_from_pack</code>. Имя крейта — slug из названия игры (<code>slugify</code>: латиница, цифры, <code>_</code>).</li><li><strong>Сборка</strong> (<code>rlc/build.rs</code>): <code>cargo build --release</code>, затем бинарник копируется в <code>-o OUT</code>, рядом кладётся копия <code>.rlpack</code>.</li></ol>
      <p>Временный крейт живёт в <code>temp_dir/rlc_build_&lt;slug&gt;</code> и перед каждой сборкой пересоздаётся, чтобы артефакты прошлых сборок не протекали.</p>
      <h2>📦 Формат <code>.rlpack</code></h2>
      <p>Компактное двоичное представление <code>GameDef</code> (без кода). Все целые — little-endian.</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>magic   "RLPK"            4 байта (сигнатура)
version u16               версия формата (6)
name    u16 длина + utf8  название игры
width   u16               ширина карты
height  u16               высота карты
vision  i16               радиус обзора
victory u8                0 = collect, 1 = kill
tiles   u16 количество, затем для каждого тайла:
           symbol u32, r u8, g u8, b u8, flags u8, name u16+utf8
map     height*width значений u16 (id тайлов, row-major)
entities u16 количество, затем для каждой сущности:
           tile u16, x i16, y i16, hp i32, max_hp i32,
           attack i16, defense i16, heal i16 (v5), flags u8, name u16+utf8
player  u16               id сущности-игрока
intro   u16 количество, затем строки u16+utf8
script  u8 присутствие (0/1); при 1: u32 длина + utf8 исходника Lua (v2)
theme   u16 длина + utf8 имя цветовой темы (v3)
equip   u16 количество, затем для каждого рецепта (v4):
           name u16+utf8, slot u8, tile u16, atk_bonus i16, def_bonus i16, hp_bonus i16
keys    u16 количество, затем для каждого ключа (v6):
           name u16+utf8, lock u16+utf8
doors   u16 количество, затем для каждой двери (v6):
           lock u16+utf8, tile u16, open_tile u16</code></pre></div>
      <p>Флаги тайла: бит 0 = <code>walkable</code>, бит 1 = <code>transparent</code>, биты 2–3 = поверхность (0 — камень, 1 — мягкая, 2 — влажная; v3). Флаги сущности: бит 0 = <code>player</code>, бит 1 = <code>item</code>, бит 2 = <code>hostile</code>.</p>
      <p>Читатель принимает версии 1–6: пакеты v1 (без скрипта и темы) по-прежнему открываются, у них <code>script = None</code>, тема — <code>night</code>, поверхность — «камень», <code>equip</code> пустой, <code>heal</code> равен 0, а <code>keys</code> и <code>doors</code> — пустые списки.</p>
      <div class="callout blood"><div class="callout-icon">⚠</div><p>При изменении формата увеличивайте <code>VERSION</code> в <code>src/pack.rs</code> — старые бинарники перестанут читаться новыми играми.</p></div>
      <h2>👁 Обзор (FOV)</h2>
      <p><code>fov::compute_visible(map, tiles, cx, cy, radius)</code>:</p>
      <ol><li>перебираем все клетки в квадрате радиуса;</li><li>отбрасываем клетки дальше <code>radius</code> по окружности (<code>dx² + dy² ≤ r²</code>);</li><li>для каждой оставшейся проверяем прямую видимость алгоритмом Брезенхэма: все <strong>строго промежуточные</strong> клетки должны быть прозрачными.</li></ol>
      <p>Сама целевая клетка может быть непрозрачной — стена видна, но всё за ней скрыто. <code>Game</code> хранит два множества: <code>visible</code> (видно сейчас) и <code>explored</code> (помнится приглушённо через <code>Color::dim(0.4)</code>).</p>
      <h2>🖥 Рендер: двойная буферизация</h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>Game::build_screen() ──► ScreenBuffer ──► buffer_to_ansi() ──► stdout</code></pre></div>
      <ul><li><code>ScreenBuffer</code> — сетка <code>Cell { ch, fg, bg, bold }</code>; заполняется целиком, затем сериализуется <strong>одним куском</strong>.</li><li><code>buffer_to_ansi</code> пишет ANSI truecolor-коды вручную: <code>\x1b[38;2;r;g;bm</code> (символ), <code>\x1b[48;2;r;g;bm</code> (фон), <code>\x1b[1m</code>/<code>\x1b[22m</code> (полужирный), сбросы <code>39</code>/<code>49</code>/<code>0</code>.</li><li><code>Terminal</code> переводит терминал в raw-режим и на альтернативный экран (<code>?1049h</code>), прячет курсор и восстанавливает всё при выходе (в том числе при панике — через <code>Drop</code>).</li></ul>
      <p>Поскольку <code>build_screen</code> и <code>buffer_to_ansi</code> не требуют TTY, рендер полностью покрыт headless-тестами.</p>
      <h2>🎮 Экранная машина игрового цикла</h2>
      <p><code>run()</code> — это конечный автомат из семи экранов:</p>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>MainMenu ──► Playing ──► GameOver
   ▲            │  ▲          │
   │            ▼  │          │
   └──────── Paused ◄── Esc   └── «В меню» / «Сыграть ещё»
   ▲            │
   └── Help ◄───┘ (Управление)
   ▲            │
   └─ Equipment / Potions / Drop / Stats ◄── E / P / D / C</code></pre></div>
      <div class="table-wrap"><table>
<tr><th>Состояние</th><th>Что происходит</th></tr>
<tr><td><code>MainMenu</code></td><td><code>Menu</code>: новая игра / управление / выход</td></tr>
<tr><td><code>Playing</code></td><td><code>Game::step</code>; <code>Esc</code>/<code>q</code> → пауза; <code>E</code> → экипировка; <code>P</code> → зелья; <code>D</code> → выброс; <code>C</code> → характеристики; победа/смерть → <code>GameOver</code></td></tr>
<tr><td><code>Paused</code></td><td><code>Menu</code> поверх кадра: продолжить / заново / управление / выход</td></tr>
<tr><td><code>Equipment</code></td><td><code>Menu</code> поверх кадра: снять надетое / надеть из инвентаря; подсказка показывает «до → после»; ход не тратится</td></tr>
<tr><td><code>Potions</code></td><td><code>Menu</code> поверх кадра: выпить лечебный предмет; ход не тратится</td></tr>
<tr><td><code>Drop</code></td><td><code>Menu</code> поверх кадра: выбросить стек из инвентаря на карту; ход не тратится</td></tr>
<tr><td><code>Stats</code></td><td><code>Dialog</code> поверх кадра: HP, атака, защита и бонусы экипировки; ход не тратится</td></tr>
<tr><td><code>Help</code></td><td><code>Dialog</code> со справкой; возврат в исходный экран</td></tr>
<tr><td><code>GameOver</code></td><td><code>Dialog</code>: сыграть ещё / в меню</td></tr>
</table></div>
      <p>Переходы описаны функцией <code>advance_with_size(game, original, screen, input, term)</code> — она чистая (никакого ввода-вывода), поэтому вся навигация тестируется headless. Для «Начать заново» <code>run</code> хранит <strong>исходный</strong> <code>GameDef</code> отдельно: <code>Game</code> мутирует свою копию (позиции, HP, подобранные предметы).</p>
      <h3>📐 Адаптивность под терминал</h3>
      <p>Каждый кадр <code>run</code> спрашивает <code>term.size()</code> → <code>Option&lt;(cols, rows)&gt;</code> и идёт в <code>build_app_screen_with(game, screen, size)</code>:</p>
      <ul><li><strong>Партия (панельная раскладка).</strong> Если окно не меньше 78×20, <code>Game::build_panel_layout</code> рисует три зоны: шапку (название игры слева, ход/итог справа), карту слева и правую колонку шириной 26 — «ГЕРОЙ» (здоровье, атака/защита, экипировка по трём слотам, цель, прогресс-бар) и «РЮКЗАК» (стеки с количеством), внизу — журнал из трёх последних записей и строка подсказок клавиш. Карта занимает остаток окна, камера центрируется на герое; строки колонки усекаются по ширине панели.</li><li><strong>Партия (компактный HUD).</strong> В окне меньше 78×20 <code>Game::build_screen_with</code> укладывает кадр ровно в окно: HUD высотой 7 строк прижимается к низу, карта рисуется над ним. Если карта не влезает — камера центрируется на герое и ползёт за ним; если влезает — показывается целиком. Ширина полос <code>bar_width</code> = половина ширины окна (clamp 6..40), подписи занимают остаток. В узком окне (&lt; 64 колонок) HUD всё равно помещается.</li><li><strong>Меню, пауза, справка, диалоги.</strong> <code>menu_screen_size_with</code>, <code>build_menu_screen</code> и <code>build_modal_screen</code> получают размер окна и центрируют виджеты в нём; справка прокручивается по высоте (<code>help_view_rows</code>), а не обрезается.</li><li><strong>Изменение размера.</strong> crossterm шлёт <code>Event::Resize</code>, <code>term::read_key</code> возвращает <code>Input::Resize</code>; <code>Terminal::draw</code> при смене размера шлёт <code>ESC[2J</code>, а <code>advance_with_size</code> просто продолжает партию — <strong>ход не тратится</strong>, скрипт <code>on_key</code> не дёргается.</li><li><strong>Headless.</strong> Без терминала <code>Game::build_screen()</code> берёт <code>fallback_screen_size()</code> (ширина <code>max(64, ширина карты)</code>, высота <code>высота карты + 7</code>) — старые тесты и утилиты продолжают работать.</li></ul>
      <h2>🔮 Скриптинг: как Lua живёт внутри</h2>
      <div class="code-block"><div class="code-head"><span>text</span><button class="code-copy" type="button">копировать</button></div><pre><code>Game::step ──► событие (on_move / on_pickup / on_attack / …)
                   │
                   ▼
        Game::fire_script(event, args)
                   │  строит WorldSnapshot ──► таблица \`world\` в Lua
                   ▼
        Script::fire ──► Lua-обработчик (pcall-семантика)
                   │        │
                   │        └── world.say/spawn/set_hp… ──► очередь Command
                   ▼
        Game::apply_script_command ──► состояние игры, журнал, звуки</code></pre></div>
      <p>Ключевые решения:</p>
      <ul><li><strong>Командный паттерн.</strong> Скрипт не мутирует <code>Game</code> напрямую: API-функции (<code>world.say</code>, <code>world.spawn</code>, …) кладут <code>Command</code> в очередь (<code>Rc&lt;RefCell&lt;Vec&lt;Command&gt;&gt;&gt;</code>), а движок применяет их <strong>после</strong> возврата обработчика. Если скрипт упал с ошибкой, состояние мира остаётся согласованным — «половинных» изменений нет.</li><li><strong>Одна VM на партию.</strong> <code>Script</code> держит <code>mlua::Lua</code> и статические <code>Function</code>-ссылки на API; таблица <code>world</code> пересобирается на каждое событие (снимок состояния неизменяем для скрипта).</li><li><strong>Безопасность.</strong> Хук по инструкциям VM (<code>every_nth_instruction</code>, 200 × 50 000 = 10 млн инструкций на обработчик) прерывает бесконечные циклы; лимит памяти состояния Lua — 16 МиБ; ошибки обработчиков не паникуют, а уходят в игровой журнал.</li><li><strong>События шлёт движок, а не скрипт.</strong> <code>Game</code> вызывает <code>fire_script</code> в точных местах: <code>player_move</code> (ход + вход на клетку), <code>pickup_at</code>, <code>attack</code>, <code>check_end</code>, <code>step</code> (пропуск хода, конец хода); экранное приложение дёргает <code>on_key</code> до остальной обработки, а применение команды <code>despawn</code> — событие <code>on_despawn</code>. Скрипт только реагирует.</li></ul>
      <p>Подробности API — в <a href="#/scripting">🔮 Книге заклинаний</a>.</p>
      <h2>🧪 Тестирование</h2>
      <div class="table-wrap"><table>
<tr><th>Что покрыто</th><th>Где</th></tr>
<tr><td>Парсер <code>.rgl</code> (включая темы, поверхности, экипировку, зелья, двери)</td><td><code>src/rlc/parser.rs</code> (модульные тесты)</td></tr>
<tr><td>Roundtrip <code>.rlpack</code> (v3–v6 и старые пакеты)</td><td><code>src/pack.rs</code></td></tr>
<tr><td>Движение, подбор, атака, поверхности шага, инвентарь</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Экипировка и зелья в партии (бонусы, замена, экраны <code>E</code>/<code>P</code>, сравнение «до → после»)</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Выброс предметов и экран характеристик (<code>D</code>/<code>C</code>)</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Ключи и двери (открытие, отказ без ключа, трата хода)</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Адаптивность экранов (размеры, камера, HUD, меню, resize)</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Lua-скрипты (события, команды, рюкзак из скрипта, песочница, лимиты VM)</td><td><code>src/script/tests.rs</code></td></tr>
<tr><td>Ядро инвентаря (слоты, стеки, переполнение, сортировка)</td><td><code>src/inventory.rs</code></td></tr>
<tr><td>Ядро экипировки (слоты, бонусы, замена)</td><td><code>src/equipment.rs</code></td></tr>
<tr><td>Описания дверей и ключей</td><td><code>src/doors.rs</code></td></tr>
<tr><td>Рендер (truecolor, фон, blit, fill)</td><td><code>src/term.rs</code></td></tr>
<tr><td>UI-виджеты и цветовые темы</td><td><code>src/ui/tests.rs</code></td></tr>
<tr><td>Переходы экранов (меню → игра → пауза → победа)</td><td><code>src/game/tests.rs</code></td></tr>
<tr><td>Headless-симуляция партий (песочница)</td><td><code>src/game/sim.rs</code> + тесты</td></tr>
<tr><td>Сквозные прогоны примеров (инвентарь, экипировка, двери, скрипты, <code>hollow_depths</code>)</td><td><code>tests/integration.rs</code></td></tr>
</table></div>
      <p>Запуск: <code>cargo test</code>.</p>
      <h2>🌱 Точки роста (идеи для дополнения)</h2>
      <p>Минимальный движок намеренно простой. Часть идей уже воплощена (темы интерфейса, поверхности и звуки шага, скриптовые события, песочница, инвентарь со стеками, экипировка и зелья, ключи и двери, доступ к рюкзаку из Lua, адаптивный экран), куда расширять дальше:</p>
      <ul><li><strong>Инвентарь целиком</strong> — экран инвентаря со списком и действиями (волна 2 Roadmap). Экран характеристик (<code>C</code>) и выброс предметов (<code>D</code>) уже есть; полная дорожная карта — на <code>site/roadmap.html</code>.</li><li><strong>Генерация уровней</strong> — процедурные комнаты/коридоры прямо в <code>.rgl</code> (директива <code>dungeon</code> с семеном).</li><li><strong>Новые типы сущностей и AI</strong> — стрелки (дальняя атака), лечение, нейтральные NPC, торговля.</li><li><strong>Несколько этажей</strong> — лестницы <code>&gt;</code> / <code>&lt;</code> и переходы между картами.</li><li><strong>Свет</strong> — источники света и динамическое освещение (темы интерфейса уже есть; речь про свет в самой карте).</li><li><strong>Фоновая музыка</strong> — процедурный музыкальный слой поверх эффектов (громкость музыки уже отделена от громкости эффектов).</li><li><strong>Сохранения</strong> — сериализация <code>Game</code> (текущий <code>.rlpack</code> уже почти подходит).</li></ul>
      <p>Чтобы добавить механику, обычно достаточно:</p>
      <ol><li>расширить парсер <code>.rgl</code> (<code>src/rlc/parser.rs</code>);</li><li>добавить данные в <code>GameDef</code> (<code>src/game/state.rs</code>);</li><li>обновить формат <code>.rlpack</code> (<code>src/pack.rs</code>) и логику хода (<code>Game::step</code>);</li><li>при необходимости — виджеты интерфейса (<code>src/ui/widgets/</code>).</li></ol>
      <h2>➡️ Куда дальше</h2>
      <ul><li><a href="#/first-project-guide">🗺 Первый квест</a> — применить всё на практике.</li><li><a href="#/ui-toolkit">🛠 Мастерская интерфейсов</a> — свои экраны из виджетов.</li><li><a href="#/scripting">🔮 Книга заклинаний</a> — Lua-скрипты игровой логики.</li></ul>
    `
  },
  {
    id: "changelog",
    icon: "🕯",
    title: "Летопись обновлений",
    subtitle: "",
    html: `
      <p>Журнал изменений движка и документации. Новые записи добавляются сверху по ходу разработки.</p>
      <h2>v0.7 — «Выброс, характеристики, сравнение экипировки и сайт движка» (текущая)</h2>
      <h3>Движок</h3>
      <ul><li><strong>Исправлены карты примеров.</strong> Символы тайлов сущностей (враги, предметы, боссы) попадали прямо в строки <code>map { ... }</code>: после гибели врага или подбора предмета на карте оставался «неубираемый значок» — тайл сущности рисовался поверх пола. Карты <code>showcase</code>, <code>anton_legend</code> и <code>inventory_script_demo</code> очищены: сущности описаны только директивами <code>entity</code>, на карте остался рельеф (пол/стена/трава/вода/двери). Добавлен интеграционный тест <code>example_maps_have_no_entity_symbols</code> — он проходит по всем <code>examples/*.rgl</code> и падает, если символ тайла сущности остался на карте.</li><li><strong>Панельный интерфейс.</strong> На терминале от 78×20 колонок экран партии переходит на панельную раскладку (по мотивам пиксельных roguelike-интерфейсов): шапка с названием игры и счётчиком хода (или итогом партии), карта слева, правая колонка «ГЕРОЙ» (здоровье, атака/защита, три слота экипировки, текущая цель, прогресс-бар) и «РЮКЗАК» (стеки с количеством), внизу — журнал из трёх последних записей и строка подсказок клавиш. В меньшем окне остаётся прежний компактный HUD. Новые константы <code>PANEL_MIN_W</code>/<code>PANEL_MIN_H</code>/ <code>PANEL_W</code>/<code>JOURNAL_H</code>, методы <code>build_panel_layout</code> и <code>draw_map</code>; строки панели усекаются по её ширине. Тест — <code>panel_layout_shows_hero_and_inventory</code>.</li><li><strong>Свитки-заклинания.</strong> Одноразовые предметы с магическим эффектом. Новый флаг <code>.rgl</code>: <code>entity ... item scroll &lt;heal|fireball|teleport&gt; [N]</code> — свиток привязан к имени предмета (как ключ к замку), расходуется при использовании (одна штука из стека). Эффекты: <code>heal N</code> — восстановить <code>N</code> HP (на полном здоровье не тратится), <code>fireball N</code> — поджечь всех врагов в радиусе <code>N</code> клеток от героя (урон <code>N + 1</code>, игнорирует защиту; после взрыва проверяется конец игры), <code>teleport</code> — перенести героя в случайную свободную проходимую клетку (детерминированный хеш от хода и позиции). Новый модуль <code>scroll</code> (<code>ScrollEffect</code>, <code>ScrollDef</code>), методы <code>Game::use_scroll</code>, <code>Game::scroll_effect</code>, <code>Game::scroll_stacks</code>; 17-е событие скрипта <code>on_use_scroll</code> (<code>world, имя_предмета, эффект</code>). Свитки используются из экрана инвентаря (<code>I</code>, <code>Enter</code>) и быстрых слотов (<code>1..9</code>); в описаниях инвентаря — «свиток: &lt;эффект&gt;»; сортировка рюкзака: лечебное → свитки → ключи → экипировка → прочее. Формат <code>.rlpack</code> обновлён до <strong>v7</strong> (секция <code>scrolls</code> в конце контейнера; паки v1–v6 читаются как прежде).</li><li><strong>Быстрые слоты.</strong> Клавиши <strong><code>1..9</code></strong> во время партии используют предмет из рюкзака по его позиции, не открывая экран инвентаря: номер слота — индекс стека (порядок задаёт авто-сортировка: лечебное → ключи → экипировка → прочее). Действие то же, что <code>Enter</code> на экране инвентаря (надеть / выпить / осмотреть); пустой слот — только запись в журнал. Ход не тратится; функция <code>use_quick_slot</code>. Справка по управлению дополнена.</li><li><strong>Экран инвентаря.</strong> Клавиша <strong><code>I</code></strong> открывает экран «Инвентарь» со всеми стеками и коротким описанием каждого: «лечебное, +N HP», «&lt;слот&gt;, атк/защ/HP», «ключ: замок '&lt;имя&gt;'» или «предмет». <code>Enter</code> выполняет основное действие по типу предмета (надеть, выпить или осмотреть — описание уходит в журнал), <code>X</code> выбрасывает выбранный стек на карту, не выходя из экрана; экран пересобирается после каждого действия и закрывается, когда рюкзак опустел. Ход не тратится. Новый вариант <code>Screen::Inventory</code>, тип <code>InvAction</code> и функции <code>inventory_screen</code>, <code>item_summary</code>, <code>use_item</code>.</li><li><strong>CI (GitHub Actions).</strong> Workflow <code>CI</code> на каждый push в <code>master</code> и pull request: матрица из трёх ОС (Ubuntu, Windows, macOS) — <code>cargo test --all</code> + <code>cargo build --release</code> с кэшем cargo; отдельная job-проверка сайта — пересборка <code>site/js/docs.js</code> из <code>docs/*.md</code> и сравнение с закоммиченным (расхождение валит CI). Badge CI добавлен в шапку README.</li><li><strong>Шаблоны проектов.</strong> <code>rlc new &lt;имя&gt; [DIR] --template basic|arena|dark</code> (или <code>-t</code>, в любом месте аргументов, в т.ч. <code>--template=&lt;T&gt;</code>). Три шаблона: <code>basic</code> — комната с золотом и гоблином (<code>victory collect</code>), <code>arena</code> — арена с волнами гоблинов (<code>victory kill</code>, Lua-скрипт <code>on_kill</code> возрождает врагов), <code>dark</code> — тёмная пещера с ключом, запертой дверью и темой <code>inferno</code>. Каждый шаблон — свой <code>.rgl</code>, <code>game.lua</code> и <code>README.md</code>; по умолчанию <code>basic</code> (прежнее поведение). Неизвестный шаблон — ошибка со списком доступных. Новый тип <code>scaffold::Template</code> и функция <code>parse_template</code>.</li><li><strong>Раздельные громкости.</strong> У звука теперь три независимых канала: игровые эффекты (<code>set_volume</code>), интерфейс (<code>set_ui_volume</code>) и музыка (<code>set_music_volume</code>, слой зарезервирован). Новый тип <code>Channel</code> и функция <code>sound::channel(sfx)</code>: меню (<code>MenuMove</code>, <code>MenuSelect</code>) звучит в канале интерфейса, всё остальное — в канале эффектов; <code>play</code> сам берёт громкость нужного канала. В меню паузы появились пункты «Громкость интерфейса» и «Громкость музыки»: <code>←</code>/<code>→</code> меняют её шагом 5% с обновлением подписи, <code>Enter</code> по пункту остаётся в паузе. Справка по управлению дополнена.</li><li><strong>Новые события скриптов.</strong> Четыре события Lua: <code>on_open_door</code> (<code>world, замок, x, y</code>), <code>on_equip</code> (<code>world, имя_предмета, слот</code>), <code>on_drink</code> (<code>world, имя_предмета, лечение</code>), <code>on_drop</code> (<code>world, имя_предмета, количество, x, y</code>). Срабатывают при успешном действии (дверь открыта, предмет надет, зелье выпито, предмет выброшен на карту); слот в <code>on_equip</code> — машинное имя (<code>weapon</code>/<code>armor</code>/<code>trinket</code>). Всего событий стало 16; список в справке по управлению и таблица в <code>src/script/mod.rs</code> обновлены.</li><li><strong>Сортировка рюкзака.</strong> После подбора предмета рюкзак автоматически сортируется: сначала по типу (лечебные предметы → ключи → экипируемые → прочее), затем по алфавиту внутри группы. Новый метод <code>Game::sort_inventory</code> и <code>Inventory::sort_by_key</code>; группировка определяется по описанию игры (<code>heal</code>, ключи, рецепты экипировки). Порядок пунктов экранов <code>E</code>/<code>P</code>/<code>D</code> теперь всегда аккуратный.</li><li><strong>Выброс предметов.</strong> Клавиша <strong><code>D</code></strong> открывает экран «Выброс» со всеми стеками инвентаря; <code>Enter</code> кладёт выбранный стек в первую свободную проходимую клетку рядом с героем (порядок: север, восток, юг, запад, затем диагонали). Новый метод <code>Game::drop_item(name, count)</code>: убирает предметы из инвентаря и возвращает их на карту как сущности-предметы (лечебные сохраняют <code>heal</code>). Отказы: предмета нет в инвентаре, нулевое количество, все соседние клетки заняты. Экран закрывается, когда инвентарь опустел.</li><li><strong>Экран характеристик.</strong> Клавиша <strong><code>C</code></strong> открывает диалог «Характеристики»: имя героя, <code>HP</code> (текущее/максимум и разбивка «база + экипировка»), итоговые атака и защита с бонусами и что надето в каждом слоте (<code>Оружие</code>/<code>Броня</code>/ <code>Аксессуар</code>, с бонусами или «пусто»). Ход не тратится; закрывается <code>Enter</code> или <code>Esc</code>. В справке по управлению добавлена строка про <code>C</code>.</li><li><strong>Сравнение экипировки.</strong> Экран экипировки (<code>E</code>) под меню показывает сравнение «до → после» для выбранного пункта: <code>Надеть Sword: атк 3→5, защ 1→1, HP 10→10</code> или <code>Снять Sword: атк 5→3, защ 1→1, HP 10→10</code>. При замене в занятом слоте учитывается снятие старого предмета (например, топор +4 вместо меча +2 даёт <code>атк 5→7</code>). Сравнение пересчитывается при перемещении по меню (<code>equip_compare_hint</code>) и для пункта «Закрыть» уступает место навигационной подсказке.</li><li><strong>Тесты.</strong> Свитки: разбор флага <code>scroll</code> и ошибки валидации (2), round-trip секции <code>scrolls</code> в pack v7 (1), эффекты <code>heal</code>/<code>fireball</code>/<code>teleport</code>, отказ на полном HP и без предмета, событие <code>on_use_scroll</code>, <code>scroll_stacks</code> (7), экран инвентаря и быстрый слот (2), разбор и описания <code>ScrollEffect</code> (2). Быстрые слоты: зелье из слота 1, меч из слота 2, пустой слот (2). Экран инвентаря: список стеков с описаниями, действие по типу (выпить/надеть), выброс клавишей <code>X</code>, отказ при пустом рюкзаке (4). Шаблоны проектов: разбор всех трёх шаблонов, имена и ошибки <code>parse_template</code>, <code>--template</code> в CLI, запись файлов шаблона (5). Раздельные громкости: каналы <code>channel</code>/<code>channel_volume</code>, независимость <code>ui_volume</code>, настройка <code>←</code>/<code>→</code> в меню паузы (4). Новые события: <code>on_open_door</code>, <code>on_equip</code>, <code>on_drink</code>, <code>on_drop</code> (4). Сортировка: <code>Inventory::sort_by_key</code> и порядок рюкзака после подбора (тип + алфавит) (2). Выброс: предмет возвращается на карту, отказ без предмета и при нулевом количестве, открытие экрана и выброс стека, экран не открывается с пустым рюкзаком (4). Характеристики: итоговые значения, разбивка «база + бонусы», пустые слоты, закрытие <code>Enter</code>/<code>Esc</code> (2). Сравнение экипировки: надевание, снятие, замена в слоте и учёт бонуса HP (2). Всего <code>cargo test</code>: 177 модульных + 8 интеграционных.</li></ul>
      <ul><li><strong>Примеры.</strong> <code>examples/showcase.rgl</code> + <code>showcase.lua</code> — витрина возможностей движка (15 тайлов, три поверхности, тема <code>inferno</code>, ключ и дверь, экипировка, все три вида свитков, все 17 событий Lua). <code>examples/anton_legend.rgl</code> + <code>anton_legend.lua</code> — шуточная RPG «Онтон и волшебный мир дедлайнов»: 60×22, шесть зон, 20 врагов (включая босса Скевоморфа), 15 предметов, свитки «СвитокПятницы»/«СвитокОтпуска»/«СвитокДемо», ключ-роутер и дверь <code>wifi</code>, справка (<code>h</code>), шутки дня (<code>t</code>), подкрепления «Внезапный созвон» в <code>on_turn</code>. Интеграционный тест — <code>anton_legend_parses_packs_and_runs_lua</code>.</li></ul>
      <h3>Сайт движка (<code>site/</code>)</h3>
      <ul><li><strong>Полноценный сайт проекта</strong> вместо прежней <code>web/</code> (удалена): главная страница, документация, визуальный редактор скриптов и дорожная карта.</li><li><strong>Две темы</strong> — «Гримуар крови» (тёмная) и «Гримуар света» (светлая): переключатель в шапке, выбор сохраняется в <code>localStorage</code> и синхронизируется между страницами и iframe редактора.</li><li><strong>Документация</strong> рендерится из <code>docs/*.md</code> скриптом <code>site/tools/build_docs.py</code> (hash-навигация, копирование кода).</li><li><strong>Дорожная карта</strong> <code>site/roadmap.html</code>: 50 улучшений по сложности (лёгкие/средние/сложные) с отметками выполненных пунктов.</li></ul>
      <h2>v0.6 — «Ключи, двери и рюкзак в скриптах»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Ключи и двери.</strong> Новый модуль <code>doors</code>: <code>DoorDef</code> (замок, закрытый тайл, открытый тайл) и <code>KeyDef</code> (имя предмета-ключа, замок). В <code>.rgl</code> появилась директива <code>door &lt;замок&gt; &lt;тайл&gt; &lt;открытый-тайл&gt;</code> и флаг сущности <code>key &lt;замок&gt;</code> (только с <code>item</code>). Дверь — обычный непроходимый тайл; упор в неё <strong>тратит ход</strong>: если в инвентаре есть ключ от замка, клетка превращается в тайл открытой двери и ключ расходуется, иначе в журнал пишется «Дверь заперта. Нужен ключ …». Валидация на этапе компиляции: закрытая дверь должна быть <code>solid</code>, открытая — <code>walkable</code>, тайлы должны различаться, один тайл — одна дверь. Звук засова — <code>Sfx::Door</code> (<code>door</code> в скриптах), всего эффектов стало 14.</li><li><strong>Доступ к инвентарю из Lua.</strong> Таблица <code>world</code> научилась показывать рюкзак, экипировку и зелья: <code>world.inventory</code> (<code>capacity</code>, <code>used</code>, <code>free</code>, <code>full</code>, <code>items</code> — стеки <code>{ name, tile, count }</code>), <code>world.equipment</code> (слоты <code>weapon</code>/<code>armor</code>/<code>trinket</code> и суммарные бонусы) и <code>world.potions</code> (лечебные стеки <code>{ name, heal, count }</code>). Чтение: <code>world.has(name)</code>, <code>world.count(name)</code>. Действия через очередь команд: <code>world.take(name, n)</code>, <code>world.give(name, n)</code>, <code>world.equip(name)</code>, <code>world.unequip(slot)</code>, <code>world.drink(name)</code>, <code>world.open_door(x, y)</code>. У таблицы сущности появилось поле <code>heal</code>.</li><li><strong>Формат <code>.rlpack</code> v6.</strong> В конец контейнера дописаны списки <code>keys</code> и <code>doors</code>. Читатель принимает версии 1–6: у старых паков ключей и дверей нет.</li><li><strong>Примеры.</strong> <code>examples/door_demo.rgl</code> — цепочка из двух замков (RedKey → BlueKey → склеп со скелетами); <code>examples/inventory_script_demo.rgl</code> + <code>.lua</code> — скрипт, который сам надевает меч, пьёт зелье на малом HP, выдаёт кость за убийство и открывает двери по клавише <code>o</code>.</li><li><strong>Тесты.</strong> Модульные: двери и ключи в партии (3), парсер <code>door</code>/<code>key</code> (3), roundtrip <code>.rlpack</code> v6 и backward-compat (2), таблицы <code>world.inventory</code>/ <code>equipment</code>/<code>potions</code> и команды инвентаря из Lua (2). Интеграционные: <code>door_demo</code> (цепочка замков) и <code>inventory_script_demo</code> (скрипт без ошибок Lua, <code>world.give</code> и <code>world.open_door</code> в деле).</li></ul>
      <h3>Документация</h3>
      <ul><li><a href="#/rgl-language">Кодекс подземелий</a>: директива <code>door</code>, флаг <code>key &lt;замок&gt;</code>, новые ошибки парсера, примеры <code>door_demo</code>.</li><li><a href="#/runtime-api">Гримуар рантайма</a>: <code>DoorDef</code>/<code>KeyDef</code>, <code>GameDef.doors/keys</code>, методы <code>door_at</code>/<code>open_door</code>/<code>has_key_for</code>, <code>.rlpack</code> v6.</li><li><a href="#/scripting">Свитки заклинаний</a>: таблицы <code>world.inventory</code>/<code>equipment</code>/ <code>potions</code>, функции чтения и команды инвентаря, поле <code>heal</code> у сущности.</li><li><a href="#/architecture">Чердаки башни</a>: слой <code>doors</code>, формат v6, звук <code>Door</code>, обновлённые тесты и точки роста.</li><li>README и веб-версия летописи синхронизированы с вики.</li></ul>
      <h2>v0.5 — «Экипировка и зелья»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Экипировка.</strong> Новый модуль <code>equipment</code>: три фиксированных слота (<code>EquipSlot::{Weapon, Armor, Trinket}</code>), рецепт <code>EquipRecipe</code> (имя, тайл, слот, бонусы <code>atk</code>/<code>def</code>/<code>hp</code>) и рантайм-состояние <code>Equipment</code>. Рецепт привязан к <strong>имени</strong> предмета: надеть можно любой предмет с этим именем из инвентаря. В <code>.rgl</code> предмет становится экипируемым флагами <code>equip slot &lt;weapon|armor|trinket&gt;</code> (у него <code>atk</code>/<code>def</code>/<code>hp</code> — это бонусы рецепта). <code>Game::equip_item(name)</code> забирает предмет из инвентаря и применяет бонусы к герою, <code>Game::unequip_slot(slot)</code> снимает надетое; при замене в слоте старый предмет возвращается в инвентарь. Экран экипировки открывается по <strong><code>E</code></strong> и ход не тратит.</li><li><strong>Лечебные предметы/зелья.</strong> У предмета появился флаг <code>heal N</code> (только вместе с <code>item</code>): сколько HP восстанавливает глоток. <code>Game::drink_potion(name)</code> лечит (не выше максимума) и расходует один предмет из стека; на полном здоровье зелье не тратится. <code>Game::healable_stacks()</code> даёт список лечебных стеков для меню. Экран зелий — по <strong><code>P</code></strong>, звук глотка — <code>Spell</code>.</li><li><strong>Формат <code>.rlpack</code> v5.</strong> Сущности научились передавать <code>heal</code> (i16), а в конец контейнера дописан список рецептов экипировки <code>equip</code> (v4). Читатель принимает версии 1–5: старые паки открываются, у них <code>equip</code> пустой и <code>heal = 0</code>.</li><li><strong>Пример.</strong> <code>examples/equip_demo.rgl</code> — подземелье со скелетами: Sword/Axe/Mail/Amulet для экипировки и два зелья <code>Potion</code> с <code>heal 5</code>; победа — <code>kill</code>.</li><li><strong>Тесты.</strong> Модульные: ядро экипировки (5), экипировка в партии (5), экраны <code>E</code>/<code>P</code> (4), зелья в партии (3), парсер <code>equip</code>/<code>slot</code>/<code>heal</code> (4), roundtrip <code>.rlpack</code> v4/v5 и backward-compat v1/v2 (2). Интеграционный: <code>equip_demo</code> — подбор, надевание и round-trip зелий.</li></ul>
      <h3>Документация</h3>
      <ul><li><a href="#/rgl-language">Кодекс подземелий</a>: флаги сущности <code>equip slot …</code> и <code>heal N</code>, типичные ошибки, пример <code>equip_demo</code>.</li><li><a href="#/runtime-api">Гримуар рантайма</a>: <code>EquipSlot</code>/<code>EquipRecipe</code>/<code>Equipment</code>, <code>GameDef.equip</code>, <code>Entity.heal</code>, методы экипировки и зелий, <code>.rlpack</code> v5.</li><li><a href="#/architecture">Чердаки башни</a>: слой <code>equipment</code>, формат v5, экраны экипировки и зелий, обновлённые тесты и точки роста.</li><li>README и веб-версия летописи синхронизированы с вики.</li></ul>
      <h2>v0.4 — «Инвентарь и адаптивный экран»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Инвентарь игрока.</strong> Новый модуль <code>inventory</code>: <code>Inventory</code> (10 слотов, <code>DEFAULT_SLOTS</code>) и <code>Item</code> (имя, тайл, количество). Подбор предмета (<code>is_item</code>) кладёт его в инвентарь: одинаковые <strong>имена</strong> складываются в один стек (<code>Gold</code> ×2 — один слот), при полном инвентаре предмет остаётся на карте, а в журнал пишет «Инвентарь полон: … не подобрать.» (<code>on_pickup</code> в этом случае не срабатывает). Доступ — <code>Game::inventory() -&gt; &amp;Inventory</code>.</li><li><strong>Адаптивный интерфейс.</strong> <code>Input::Resize</code> (crossterm <code>Event::Resize</code>), <code>term::terminal_size()</code>, <code>Terminal::size()</code>, <code>Game::build_screen_with(w, h)</code> и <code>Game::fallback_screen_size()</code>. HUD прижат к низу, полосы тянутся под ширину окна (6..40 колонок), камера следует за героем, когда карта не влезает, меню/справка/диалоги занимают доступную область, справка прокручивается по высоте. При изменении размера окна кадр перерисовывается с очисткой, а <strong>ход не тратится</strong>.</li><li><strong>Большая игра-пример.</strong> <code>examples/hollow_depths.rgl</code> + <code>examples/hollow_depths.lua</code> — «Hollow Depths»: 96×44, пять зон с разными поверхностями (камень, лава, вода, мох), 27 предметов и 22 врага, босс <code>AbyssLord</code> со второй фазой, огненный шар по <code>char:f</code>, алтари-лечилки и подкрепления за реликвии.</li><li><strong>Пример инвентаря.</strong> <code>examples/inventory_demo.rgl</code> — стеки <code>Gold</code>/<code>Potion</code>, лимит слотов и сообщение «Инвентарь полон».</li><li><strong>Тесты.</strong> Модульные: ядро инвентаря (слоты, стеки, переполнение), подбор в инвентарь, адаптивность экранов (размеры, камера, HUD, меню, resize). Интеграционные: <code>inventory_demo</code> с проверкой слотов и <code>hollow_depths</code> (парсинг, pack/unpack, 1500 случайных ходов с Lua без ошибок).</li></ul>
      <h3>Документация</h3>
      <ul><li>Все страницы вики пересмотрены и разгружены от повторов: формат <code>.rlpack</code> описан только в <a href="#/architecture">Чердаках башни</a>, разбор директив — только в <a href="#/rgl-language">Кодексе</a>, события Lua — только в <a href="#/scripting">Книге заклинаний</a>, а справочники ссылаются друг на друга.</li><li>Новый <a href="#/first-project-guide">🗺 Первый квест</a>: игра «Склеп Костяного Короля» с темами и поверхностями, инвентарём, Lua-скриптом, адаптивным экраном, <code>rl-launcher</code> и Windows-бинарниками. Итог гайда — <code>examples/bone_king.rgl</code> + <code>examples/bone_king.lua</code>.</li><li>Веб-документация (<code>web/</code>) синхронизирована с вики.</li></ul>
      <h2>v0.3 — «Лаунчер»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Основной лаунчер <code>rl-launcher</code>.</strong> Новый бинарник — единая точка входа для работы с движком: определяет операционную систему, проверяет зависимости (<code>cargo</code>/<code>rustc</code>/<code>git</code> и собранный <code>rlc</code>), задаёт вопросы и узнаёт куда установить, сверяет локальный и удалённый HEAD репозитория (есть ли новая версия), ставит, обновляет и запускает игры. Подкоманды <code>check</code> / <code>install</code> / <code>update</code> / <code>run</code> плюс интерактивное меню без аргументов.</li><li><strong>Готовые бинарники для Windows.</strong> В репозитории лежат собранные <code>bin/windows/rl-launcher.exe</code> и <code>bin/windows/rlc.exe</code> (x86_64, PE32+) — пользователь на Windows скачивает их и запускает без сборки: команды <code>check</code> / <code>run</code> / установка готовых игр не требуют Rust-тулчейна.</li><li><strong>Умный AI врагов.</strong> Враги с <code>Ai::Hostile</code> больше не застревают за стеной: каждый ход строится поле расстояний от игрока (поиск в ширину по проходимым клеткам), и монстр шагает в сторону игрока <strong>в обход стен</strong>. Раньше был один «жадный» шаг, и упершись в стену монстр ждал, пока игрок сам придёт. Запасной вариант (когда обход не найден) тоже научился пробовать вторую ось. На одну клетку монстры по-прежнему не стекаются.</li></ul>
      <h3>Документация</h3>
      <ul><li><a href="#/architecture">Чердаки башни</a>: модуль <code>launcher/</code> и бинарник <code>rl-launcher</code> в карте проекта.</li><li>Веб-документация (<code>web/</code>): баннер и Летопись — версия v0.3.</li></ul>
      <h2>v0.2 — «Разминка»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Поверхности тайлов.</strong> У каждого тайла есть поверхность: <code>stone</code> (камень), <code>soft</code> (мягкая: мох, песок, трава), <code>wet</code> (влажная: вода, лава) — флаги в директиве <code>tile</code>. Звук шага зависит от поверхности: <code>Step</code>, <code>StepSoft</code>, <code>StepWet</code>.</li><li><strong>Цветовые темы интерфейса.</strong> Директива <code>theme &lt;night|day|inferno&gt;</code>: палитра фона, золота и камня для игрового экрана, меню и диалогов. Пресеты: <code>night</code> (по умолчанию), <code>day</code> (светлый пергамент), <code>inferno</code> (тёмно-багровая).</li><li><strong>Формат <code>.rlpack</code> v3.</strong> Имя цветовой темы дописывается в конец контейнера; поверхность тайла упакована в биты 2–3 флагов тайла. Читатель принимает версии 1–3: старые пакеты открываются как раньше (тема <code>night</code>, поверхность «камень»).</li><li><strong>Новые события скрипта.</strong> <code>on_enter_tile</code> (игрок вступил на клетку), <code>on_key</code> (нажата любая клавиша — до остальной обработки), <code>on_wait</code> (игрок пропустил ход), <code>on_despawn</code> (сущность убрана скриптом). Всего событий — 12.</li><li><strong>Песочница скриптов.</strong> VM обнуляет глобальные имена <code>io</code>, <code>os</code>, <code>debug</code>, <code>require</code>, <code>load</code>, <code>loadstring</code>, <code>dofile</code> — у скрипта нет доступа к файловой системе и процессу.</li><li><strong>Звук.</strong> Новые эффекты: <code>step_soft</code>, <code>step_wet</code>, <code>wait</code>, <code>spell</code>. Громкости эффектов и музыки разделены: <code>sound::volume</code>/<code>set_volume</code> и <code>sound::music_volume</code>/<code>set_music_volume</code>; в партии клавиши <code>-</code>/<code>+</code> меняют громкость эффектов, <code>M</code> — вкл/выкл звука.</li><li><strong><code>rlc new &lt;имя&gt; [папка]</code></strong> — скаффолд нового проекта: <code>.rgl</code> с миром, стартовый Lua-скрипт и README.</li><li><strong>Справка с прокруткой.</strong> Диалог «Управление» прокручивается стрелками ↑↓ (текст справки больше не обрезается на маленьких экранах).</li><li><strong>Headless-симуляция.</strong> <code>game::simulate(def, bot, max_turns)</code> прогоняет партию без терминала и возвращает <code>SimReport</code> (ходы, исход, хвост журнала) — песочница для тестов и балансировки.</li><li><strong>Рефакторинг.</strong> <code>game.rs</code>, <code>ui.rs</code>, <code>script.rs</code>, <code>sound.rs</code> разбиты на модули по папкам (<code>game/</code>, <code>ui/</code>, <code>script/</code>, <code>sound/</code>): крупнейший файл движка уменьшился с 1806 до ~740 строк. Публичный API не изменился — реэкспорты в <code>mod.rs</code>; документация rustdoc собирается без варнингов.</li><li>Пример: <code>examples/ashen_crypt.rgl</code> + <code>examples/ashen_crypt.lua</code> — «Пепельный Склеп»: демо всех возможностей волны (тема inferno, три зоны поверхностей, все 12 событий скрипта, весь API мира).</li></ul>
      <h3>Документация</h3>
      <ul><li><a href="#/rgl-language">Кодекс подземелий</a>: директива <code>theme</code>, флаги поверхностей в <code>tile</code>.</li><li><a href="#/scripting">Книга заклинаний</a>: новые события, имена клавиш <code>on_key</code>, звуки <code>step_soft</code>/<code>step_wet</code>/<code>wait</code>/<code>spell</code>, песочница.</li><li><a href="#/architecture">Чердаки башни</a>: карта проекта после рефакторинга, формат <code>.rlpack</code> v3.</li><li><a href="#/runtime-api">Гримуар рантайма</a>: <code>Surface</code>, <code>Theme</code>, громкости звука, <code>EventArgs</code>, <code>simulate</code>.</li><li>Веб-документация (<code>web/</code>): обновлены главная, Кодекс, Книга заклинаний, Чердаки, Гримуар и Летопись.</li></ul>
      <h2>v0.1.5 — «Книга заклинаний»</h2>
      <h3>Движок</h3>
      <ul><li><strong>Система скриптинга на Lua.</strong> Новый модуль <strong><code>script</code></strong>: игровая логика описывается отдельным <code>.lua</code>-файлом и подключается к <code>.rgl</code> директивой <code>script "file.lua"</code>. Скрипт исполняется во <strong>встроенной VM Lua 5.4</strong> (крейт <code>mlua</code>, vendored) — установленный Lua не нужен, бинарник остаётся самодостаточным.</li><li><strong>События.</strong> Движок порождает <code>on_start</code>, <code>on_turn</code>, <code>on_move</code>, <code>on_pickup</code>, <code>on_attack</code>, <code>on_kill</code>, <code>on_hurt</code>, <code>on_end</code>; обработчик — глобальная Lua-функция с первым аргументом <code>world</code> (снимок состояния + API действий).</li><li><strong>API скрипта.</strong> Таблица <code>world</code>: состояние (<code>turn</code>, <code>width</code>/<code>height</code>, <code>player</code>, <code>entities</code>, <code>items_left</code>, <code>hostiles_left</code>) и функции <code>tile</code>, <code>walkable</code>, <code>say</code>, <code>sfx</code>, <code>spawn</code>, <code>despawn</code>, <code>set_hp</code>, <code>set_attack</code>, <code>set_defense</code>.</li><li><strong>Командный паттерн.</strong> Скрипт не мутирует состояние напрямую: команды копятся в очередь и применяются движком после возврата обработчика — состояние мира остаётся согласованным даже при ошибках скрипта.</li><li><strong>Безопасность.</strong> pcall-семантика вызова обработчиков (ошибки — в журнал, партия продолжается), хук по инструкциям VM против бесконечных циклов (10 млн инструкций на обработчик), лимит памяти Lua — 16 МиБ.</li><li><strong>Формат <code>.rlpack</code> v2.</strong> Скрипт вшивается в контейнер (поле <code>script</code>); читатель принимает версии 1 и 2 — старые пакеты открываются как раньше.</li><li><strong>Парсер.</strong> Директива <code>script</code> с разрешением пути относительно <code>.rgl</code>; <code>rlc check</code> печатает <code>script=lua|none</code>.</li><li>Пример: <code>examples/script_demo.rgl</code> + <code>examples/script_demo.lua</code> — подземелье, что мстит за каждое поднятое золото.</li><li>Тесты: 9 модульных тестов <code>script</code> (события, команды, ошибки, лимиты VM) и сквозной интеграционный тест <code>script_demo_parses_packs_and_runs_lua</code>.</li></ul>
      <h3>Документация</h3>
      <ul><li>Новая страница <a href="#/scripting">🔮 Книга заклинаний</a> — полный гид по Lua-скриптингу: события, таблица <code>world</code>, API, безопасность, примеры.</li><li><a href="#/rgl-language">Кодекс подземелий</a>: директива <code>script</code>, ошибки парсера.</li><li><a href="#/architecture">Чердаки башни</a>: модуль <code>script</code>, формат <code>.rlpack</code> v2, схема командного паттерна.</li><li>Веб-документация (<code>web/</code>): страница «Книга заклинаний», обновлённые главная, Кодекс, Чердаки и Летопись.</li></ul>
      <h2>v0.1.4 — «Чистый экран»</h2>
      <h3>Исправления</h3>
      <ul><li><strong>«Призрачные» символы.</strong> В <code>examples/tiny_dungeon.rgl</code> (и в примерах документации) символы сущностей <code>@</code>, <code>g</code>, <code>$</code> были вписаны прямо в карту: после подбора золота или гибели гоблина на клетке оставался символ. Теперь в карте только пол и стены — сущности рисуются поверх.</li><li><strong>Счётчик хода.</strong> Случайные клавиши (<code>Enter</code>, буквы) больше не тратят ход: <code>Game::step</code> игнорирует <code>Confirm</code>/<code>Back</code>/<code>Char</code>, не двигая мир.</li><li><strong>Звук без задержек и «хвоста».</strong> Очередь переписана на <code>Mutex + Condvar</code>, размер уменьшен до 4; звуки шага коалесцируются — пока шаг играет или ждёт в очереди, новые шаги отбрасываются. Быстрые нажатия больше не копят повторяющийся звук.</li><li>Тесты: <code>ignored_keys_do_not_consume_turn</code>, <code>picked_item_and_dead_enemy_leave_no_symbol</code>; демо-карта тестов — без символов сущностей.</li></ul>
      <h2>v0.1.3 — «Голос подземелья»</h2>
      <h3>Движок</h3>
      <ul><li>Новый модуль <strong><code>sound</code></strong>: процедурные 8-битные звуки без внешних зависимостей — синтез меандра в WAV прямо в коде (22050 Гц, 16-бит PCM), воспроизведение системным плеером (<code>afplay</code> на macOS, <code>paplay</code>/<code>aplay</code> на Linux). Очередь с фоном-потоком: игровой цикл не ждёт звук.</li><li>Эффекты: шаг, подбор, удар, боль, гибель врага, фанфара победы, траур поражения, тик и блип меню.</li><li><code>game</code>: события шага копятся в очередь (<code>drain_sfx</code>) — логика остаётся headless- чистой; озвучивает экранный слой. Клавиша <strong><code>M</code></strong> — вкл/выкл звука на лету; переменная окружения <code>RL_SFX=off</code> — полное отключение при запуске.</li><li>Подсказка <code>M звук</code> в HUD и в справке по управлению.</li><li>Тесты: валидность WAV-заголовка, все пресеты, обе полярности меандра, клампинг громкости, очередь звуковых событий шага.</li></ul>
      <h2>v0.1.2 — «Мастерская интерфейсов»</h2>
      <h3>Движок</h3>
      <ul><li>Модуль <strong><code>ui</code></strong>: инструменты интерфейсов — <code>Rect</code>/<code>Size</code> (компоновка), <code>FrameStyle</code>/<code>draw_frame</code> (рамки с заголовком), <code>Label</code>, <code>Menu</code> (навигация, прокрутка, хоткеи <code>1..9</code>, неактивные пункты), <code>Dialog</code> (кнопки), <code>ProgressBar</code>, <code>KeyHints</code>, ретро-RPG палитра.</li><li><code>term</code>: фон клеток (<code>bg</code>), <code>set_styled</code>, <code>print_styled</code>, <code>fill</code>, <code>blit</code>; новые действия ввода <code>Confirm</code>, <code>Back</code>, <code>Char</code>.</li><li><code>game</code>: HUD с полосой здоровья, полосой прогресса цели, журналом и подсказками клавиш; экранное приложение <code>run()</code> — главное меню, пауза (<code>Esc</code>), справка, диалоги победы/поражения; headless-тесты переходов.</li></ul>
      <h3>Документация</h3>
      <ul><li><code>README.md</code> переделан в <strong>вики-подобную документацию</strong> с ретро-RPG стилистикой и навигацией по страницам.</li><li>Добавлены страницы: <a href="#/getting-started">Зал Входа</a>, <a href="#/rgl-language">Кодекс подземелий</a>, <a href="#/runtime-api">Гримуар рантайма</a>, <a href="#/ui-toolkit">Мастерская интерфейсов</a>, <a href="#/architecture">Чердаки башни</a>, <a href="#/first-project-guide">Первый квест</a>.</li><li><strong>Веб-документация</strong> на HTML5 + CSS + JavaScript в папке <code>web/</code>: ретро-RPG оформление (CRT-сканлайны, пиксельные шрифты, 8-bit звуки), загрузочный экран, hash-роутинг, поиск по коду, адаптивная вёрстка. Открывается как <code>web/index.html</code> или через <code>python3 -m http.server</code>.</li></ul>
      <h2>v0.1.1 — «Первые руны»</h2>
      <ul><li>Подробные <strong>русские комментарии</strong> во всём коде (модули, типы, функции).</li><li>Исправления: формат <code>.rlpack</code> (i16/u16 вместо i32/u32 для <code>vision</code> и <code>player_id</code>), генерация крейта (<code>package = "rl-engine"</code>), API crossterm, подсказка пути запуска в <code>rlc build</code>.</li></ul>
      <h2>v0.1.0 — «Заложение фундамента»</h2>
      <ul><li>Ядро движка: <code>tile</code>, <code>map</code>, <code>entity</code>, <code>fov</code>, <code>term</code>, <code>game</code>, <code>pack</code>.</li><li>Язык описания игр <strong><code>.rgl</code></strong> и парсер.</li><li>Бинарный контейнер ресурсов <strong><code>.rlpack</code></strong> (магия <code>RLPK</code>).</li><li>Компилятор <strong><code>rlc</code></strong>: <code>build</code>, <code>pack</code>, <code>run</code>, <code>check</code>.</li><li>Обзор (FOV) алгоритмом Брезенхэма; bump-to-attack; «жадный» AI врагов.</li><li>ANSI truecolor-рендер через <code>ScreenBuffer</code> + <code>buffer_to_ansi</code>.</li><li>Пример игры <code>examples/tiny_dungeon.rgl</code>.</li></ul>
    `
  },
];
