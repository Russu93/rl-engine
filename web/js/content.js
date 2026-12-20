/* ============================================================
   rl-engine — контент страниц летописи
   Каждая страница: { id, icon, title, subtitle, html }
   ============================================================ */

const PAGES = [

/* ─────────────────────────── ГЛАВНАЯ ─────────────────────────── */
{
  id: "home",
  icon: "🏰",
  title: "Летопись rl-engine",
  subtitle: "движок пошаговых текстовых рогаликов · документация в стиле ретро-RPG",
  html: `
    <div class="page-header">
      <h1 class="page-title">⚔ rl-engine ⚔</h1>
      <p class="page-subtitle">свиток .rgl → артефакт .rlpack → нативный бинарник</p>
    </div>

    <div class="callout gold">
      <div class="callout-icon">📜</div>
      <p><strong>Летопись гильдии.</strong> Это главная страница летописи движка
      <code>rl-engine</code>. Как в настоящей вики, здесь навигация по всем свиткам.
      Страницы дополняются по ходу разработки — см.
      <a href="#/changelog">Летопись обновлений</a>.</p>
    </div>

    <h2>Характеристики артефакта</h2>
    <div class="table-wrap"><table>
      <tr><th>Свойство</th><th>Значение</th></tr>
      <tr><td>Язык</td><td>Rust (edition 2021)</td></tr>
      <tr><td>Зависимости</td><td><code>crossterm</code> (raw-режим и клавиши) + <code>mlua</code> (встроенный Lua 5.4)</td></tr>
      <tr><td>Рендер</td><td>собственный ANSI truecolor-слой (<code>ScreenBuffer</code>)</td></tr>
      <tr><td>Формат описания игры</td><td><code>.rgl</code> — построчные директивы</td></tr>
      <tr><td>Формат ресурсов</td><td><code>.rlpack</code> — бинарный архив (магия <code>RLPK</code>, версия 3)</td></tr>
      <tr><td>Компилятор</td><td><code>rlc</code> — new / build / pack / run / check</td></tr>
      <tr><td>Интерфейс</td><td>меню, пауза, справка, диалоги, HUD-полосы, цветовые темы (модуль <code>ui</code>)</td></tr>
      <tr><td>Звук</td><td>процедурные 8-bit эффекты без зависимостей, раздельные громкости (модуль <code>sound</code>)</td></tr>
      <tr><td>Скрипты</td><td>игровая логика на Lua 5.4 во встроенной VM с песочницей (модуль <code>script</code>)</td></tr>
      <tr><td>Тесты</td><td><code>cargo test</code> — парсер, pack, логика, скрипты, рендер, экраны, песочница, headless-симуляция</td></tr>
      <tr><td>Лицензия</td><td>PolyForm Noncommercial 1.0.0</td></tr>
    </table></div>

    <h2>Карта подземелья</h2>
    <div class="card-grid">
      <a class="card" href="#/getting-started">
        <span class="card-icon">🚪</span>
        <span class="card-title">Зал Входа</span>
        <span class="card-desc">установка, сборка rlc, первая игра за 5 минут</span>
      </a>
      <a class="card" href="#/rgl-language">
        <span class="card-icon">📜</span>
        <span class="card-title">Кодекс подземелий</span>
        <span class="card-desc">язык .rgl: все директивы, тайлы, цвета, сущности</span>
      </a>
      <a class="card" href="#/runtime-api">
        <span class="card-icon">🧙</span>
        <span class="card-title">Гримуар рантайма</span>
        <span class="card-desc">API rl_engine: GameDef, Game, Entity, Input, headless</span>
      </a>
      <a class="card" href="#/scripting">
        <span class="card-icon">🔮</span>
        <span class="card-title">Книга заклинаний</span>
        <span class="card-desc">Lua-скрипты: события, world, API действий</span>
      </a>
      <a class="card" href="#/ui-toolkit">
        <span class="card-icon">🛠</span>
        <span class="card-title">Мастерская интерфейсов</span>
        <span class="card-desc">Rect, Menu, Dialog, Label, ProgressBar, KeyHints</span>
      </a>
      <a class="card" href="#/architecture">
        <span class="card-icon">🏰</span>
        <span class="card-title">Чердаки башни</span>
        <span class="card-desc">архитектура, пайплайн rlc, формат .rlpack, FOV</span>
      </a>
      <a class="card" href="#/first-project-guide">
        <span class="card-icon">🗺</span>
        <span class="card-title">Первый квест</span>
        <span class="card-desc">гайд: своя игра с нуля + все возможности движка</span>
      </a>
      <a class="card" href="#/changelog">
        <span class="card-icon">🕯</span>
        <span class="card-title">Летопись обновлений</span>
        <span class="card-desc">журнал изменений движка и документации</span>
      </a>
    </div>

    <h2>Легенда движка</h2>
    <p><code>rl-engine</code> — небольшой движок для <strong>пошаговых текстовых
    roguelike-игр</strong>. Вы описываете подземелье одним текстовым файлом
    <code>.rgl</code> (тайлы, карта, сущности, условие победы), а движок:</p>
    <ol>
      <li><strong>собирает ресурсы</strong> — упаковывает описание в бинарный архив <code>.rlpack</code>;</li>
      <li><strong>компилирует бинарник</strong> — генерирует временный cargo-крейт, вшивает
          <code>.rlpack</code> через <code>include_bytes!</code> и собирает нативный исполняемый файл;</li>
      <li><strong>крутит игровой цикл</strong> — ход игрока → ход монстров → обзор →
          проверка победы/поражения, рисует всё в терминале ANSI truecolor.</li>
    </ol>

    <div class="code-block">
      <div class="code-head"><span>Пайплайн</span></div>
      <pre>game.rgl ──► rlc ──► game.rlpack ──► временный крейт ──► cargo ──► game (бинарник)
(данные)           (артефакт)        + include_bytes!                (нативный код)</pre>
    </div>

    <p>Получившийся бинарник <strong>самодостаточен</strong>: ресурсы вшиты внутрь,
    отдельный файл ассетов для запуска не нужен.</p>

    <h2>Быстрый старт</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="cm"># 1. Собрать движок и компилятор</span>
cargo build --release

<span class="cm"># 2. Проверить пример игры</span>
./target/release/rlc check examples/tiny_dungeon.rgl

<span class="cm"># 3. Скомпилировать игру в нативный бинарник</span>
./target/release/rlc build examples/tiny_dungeon.rgl -o tiny_dungeon

<span class="cm"># 4. Запустить</span>
./tiny_dungeon</pre>
    </div>

    <div class="callout">
      <div class="callout-icon">💡</div>
      <p><strong>Подсказка гильдии:</strong> игре нужен настоящий терминал (TTY) —
      движок переводит его в raw-режим для чтения клавиш. Запуск с перенаправленным
      stdin/stdout не работает.</p>
    </div>

    <p>
      <a class="btn" href="#/first-project-guide">🗺 Принять первый квест</a>
      <a class="btn secondary" href="#/getting-started">🚪 Зал Входа</a>
    </p>
  `
},

/* ─────────────────────────── БЫСТРЫЙ СТАРТ ─────────────────────────── */
{
  id: "getting-started",
  icon: "🚪",
  title: "Зал Входа — быстрый старт",
  subtitle: "от пустой папки до первой запущенной игры",
  html: `
    <div class="page-header">
      <h1 class="page-title">🚪 Зал Входа</h1>
      <p class="page-subtitle">установка, сборка rlc, первая игра за 5 минут</p>
    </div>

    <h2>Что понадобится</h2>
    <div class="table-wrap"><table>
      <tr><th>Артефакт</th><th>Требование</th></tr>
      <tr><td>Rust (rustup + cargo)</td><td>любой свежий (проверено на 1.100)</td></tr>
      <tr><td>Терминал</td><td>настоящий TTY (iTerm, Terminal.app, kitty, alacritty…)</td></tr>
      <tr><td>ОС</td><td>macOS / Linux / Windows (терминал с ANSI truecolor)</td></tr>
    </table></div>

    <div class="callout">
      <div class="callout-icon">💡</div>
      <p><strong>Подсказка гильдии:</strong> если команда <code>cargo</code> не найдена,
      добавьте <code>~/.cargo/bin</code> в <code>PATH</code> и откройте новый терминал.</p>
    </div>

    <h2>Шаг 1. Собрать движок и компилятор</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>cargo build --release</code></pre>
    </div>
    <p>Появятся два артефакта:</p>
    <div class="code-block">
      <div class="code-head"><span>артефакты</span></div>
      <pre>target/release/rl-engine   <span class="cm"># библиотека (для сборки игр)</span>
target/release/rlc         <span class="cm"># компилятор рогаликов</span></pre>
    </div>

    <h2>Шаг 2. Команды компилятора rlc</h2>
    <div class="table-wrap"><table>
      <tr><th>Команда</th><th>Что делает</th></tr>
      <tr><td><code>rlc new &lt;name&gt; [DIR]</code></td><td>создаёт скелет нового проекта (<code>.rgl</code> + <code>.lua</code>)</td></tr>
      <tr><td><code>rlc check &lt;game.rgl&gt;</code></td><td>проверяет синтаксис и печатает сводку</td></tr>
      <tr><td><code>rlc run &lt;game.rgl&gt;</code></td><td>разбирает, упаковывает и <strong>сразу запускает</strong> игру</td></tr>
      <tr><td><code>rlc pack &lt;game.rgl&gt; -o OUT.rlpack</code></td><td>только собирает бинарный архив ресурсов</td></tr>
      <tr><td><code>rlc build &lt;game.rgl&gt; [-o OUT]</code></td><td>полный конвейер: ресурсы + <strong>нативный бинарник</strong></td></tr>
      <tr><td><code>rlc help</code></td><td>краткая справка</td></tr>
    </table></div>
    <p>Ключ <code>-o</code> (<code>--output</code>) задаёт путь результата: для <code>build</code> —
    имя бинарника, для <code>pack</code> — имя <code>.rlpack</code>.</p>

    <h2>Шаг 3. Первая игра</h2>
    <p>Проверьте пример:</p>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>./target/release/rlc check examples/tiny_dungeon.rgl
<span class="cm"># ok: 'Tiny Dungeon' — 40x15, 5 tiles, 11 entities, victory=CollectAllItems, script=none</span></code></pre>
    </div>
    <p>Запустите без компиляции — быстрый способ поиграть и посмотреть интерфейс:</p>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>./target/release/rlc run examples/tiny_dungeon.rgl</code></pre>
    </div>
    <p>Скомпилируйте в нативный бинарник и запустите:</p>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>./target/release/rlc build examples/tiny_dungeon.rgl -o tiny_dungeon
<span class="cm"># built: tiny_dungeon (assets: tiny_dungeon.rlpack)</span>
./tiny_dungeon</code></pre>
    </div>
    <p>Хотите сразу <strong>свой</strong> проект? <code>rlc new</code> раскладывает готовый
    скелет — рабочий <code>.rgl</code> с комнатой и сущностями, <code>game.lua</code> с
    примерами обработчиков событий и <code>README.md</code>. Занятую папку не затирает:</p>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>./target/release/rlc new mygame mygame/
./target/release/rlc run mygame/mygame.rgl</code></pre>
    </div>

    <h2>Что делает rlc build под капотом</h2>
    <ol>
      <li><strong>Парсит</strong> <code>.rgl</code> → структура <code>GameDef</code> (тайлы, карта, сущности).</li>
      <li><strong>Пакует</strong> ресурсы в бинарный <code>.rlpack</code> (магия <code>RLPK</code>, little-endian).</li>
      <li><strong>Генерирует</strong> временный cargo-крейт, вшивающий <code>.rlpack</code> через
          <code>include_bytes!</code> и вызывающий <code>rl_engine::run_from_pack</code>.</li>
      <li><strong>Собирает</strong> крейт через <code>cargo build --release</code> и копирует бинарник
          в <code>-o OUT</code> (рядом кладётся копия <code>OUT.rlpack</code>).</li>
    </ol>
    <p>Временный крейт живёт в системной temp-папке и не засоряет исходники.
    Подробности — <a href="#/architecture">Чердаки башни</a>.</p>

    <h2>Частые проблемы</h2>
    <div class="table-wrap"><table>
      <tr><th>Симптом</th><th>Причина и решение</th></tr>
      <tr><td><code>cargo: command not found</code></td><td>Rust не установлен или PATH не содержит <code>~/.cargo/bin</code></td></tr>
      <tr><td>Игра не запускается, экран мигает</td><td>запуск без TTY; нужен интерактивный терминал</td></tr>
      <tr><td><code>unknown directive</code></td><td>опечатка в директиве; допустимы: game, size, vision, victory, theme, msg, tile, map, entity, script</td></tr>
      <tr><td><code>tile: unknown color</code></td><td>неизвестное имя цвета; список — в <a href="#/rgl-language">Кодексе</a></td></tr>
      <tr><td><code>missing 'size' / 'map'</code></td><td>не хватает обязательных директив</td></tr>
      <tr><td><code>no entity marked 'player'</code></td><td>ровно одна сущность должна иметь флаг <code>player</code></td></tr>
      <tr><td>Цвета не видны</td><td>терминал без truecolor; смените терминал</td></tr>
    </table></div>

    <p>
      <a class="btn" href="#/rgl-language">📜 Кодекс подземелий</a>
      <a class="btn secondary" href="#/first-project-guide">🗺 Первый квест</a>
    </p>
  `
},

/* ─────────────────────────── ЯЗЫК .RGL ─────────────────────────── */
{
  id: "rgl-language",
  icon: "📜",
  title: "Кодекс подземелий — язык .rgl",
  subtitle: "построчный язык описания игр",
  html: `
    <div class="page-header">
      <h1 class="page-title">📜 Кодекс подземелий</h1>
      <p class="page-subtitle">язык описания игр .rgl (roguelike game)</p>
    </div>

    <p><code>.rgl</code> — простой построчный язык описания игры. Один файл полностью
    задаёт мир: какие бывают клетки, как выглядит карта, кто на ней стоит и когда
    игра заканчивается. Из него <code>rlc</code> собирает <code>.rlpack</code> и нативный бинарник.</p>

    <h2>Правила письма</h2>
    <ul>
      <li>Каждая <strong>директива</strong> начинается с ключевого слова: <code>game</code>,
          <code>size</code>, <code>tile</code>, <code>map</code>, <code>entity</code>.</li>
      <li>Строки, начинающиеся с <code>#</code>, — <strong>комментарии</strong>.</li>
      <li>Пустые строки игнорируются.</li>
      <li>Значения с пробелами берите в <strong>двойные кавычки</strong>: <code>game "My Game"</code>.</li>
      <li>Файл в UTF-8; пробелы между токенами произвольные.</li>
    </ul>

    <h2>Все директивы</h2>
    <div class="table-wrap"><table>
      <tr><th>Директива</th><th>Назначение</th><th>Обязательна</th></tr>
      <tr><td><code>game "&lt;название&gt;"</code></td><td>название игры (заголовок + имя бинарника)</td><td>нет (по умолчанию Untitled)</td></tr>
      <tr><td><code>size &lt;w&gt; &lt;h&gt;</code></td><td>размер карты в клетках</td><td><span class="badge blood">да</span></td></tr>
      <tr><td><code>vision &lt;радиус&gt;</code></td><td>радиус обзора игрока</td><td>нет (по умолчанию 6)</td></tr>
      <tr><td><code>victory collect | kill</code></td><td>условие победы</td><td>нет (по умолчанию collect)</td></tr>
      <tr><td><code>theme &lt;night|day|inferno&gt;</code></td><td>цветовая тема интерфейса</td><td>нет (по умолчанию night)</td></tr>
      <tr><td><code>msg "&lt;текст&gt;"</code></td><td>строка стартового журнала</td><td>нет</td></tr>
      <tr><td><code>tile &lt;id&gt; &lt;символ&gt; &lt;цвет&gt; [флаги]</code></td><td>тип клетки (включая поверхность)</td><td><span class="badge blood">да</span></td></tr>
      <tr><td><code>map { ... }</code></td><td>блок с картой</td><td><span class="badge blood">да</span></td></tr>
      <tr><td><code>entity &lt;тайл&gt; &lt;имя&gt; &lt;x&gt; &lt;y&gt; [флаги]</code></td><td>сущность на карте</td><td><span class="badge blood">да</span></td></tr>
      <tr><td><code>script "&lt;файл.lua&gt;"</code></td><td>Lua-скрипт игровой логики</td><td>нет</td></tr>
    </table></div>

    <h2>Мир: game, size, vision, victory, theme, msg</h2>
    <h3>game "&lt;название&gt;"</h3>
    <p>Название используется в заголовке окна и для имени бинарника (латиницей;
    <code>rlc</code> превращает его в slug: пробелы → <code>_</code>).</p>

    <h3>size &lt;ширина&gt; &lt;высота&gt;</h3>
    <p>Размер карты в клетках. Строки блока <code>map</code> короче <code>size</code>
    добиваются первым проходимым тайлом (обычно полом).</p>

    <h3>vision &lt;радиус&gt;</h3>
    <p>Радиус обзора игрока. Клетки дальше радиуса не видны; за непрозрачными тайлами
    видно только сам тайл.</p>

    <h3>victory collect | kill</h3>
    <ul>
      <li><code>collect</code> — собрать <strong>все предметы</strong> (<code>item</code>) на карте;</li>
      <li><code>kill</code> — уничтожить <strong>всех враждебных</strong> сущностей (<code>hostile</code>).</li>
    </ul>

    <h3>theme &lt;night|day|inferno&gt;</h3>
    <p>Цветовая тема интерфейса: фон игрового экрана, меню и диалогов, цвет «золота»
    (рамки, заголовки) и «камня» (разделители HUD). Встроенные пресеты:</p>
    <div class="table-wrap"><table>
      <tr><th>Тема</th><th>Настроение</th></tr>
      <tr><td><code>night</code></td><td>тёмно-синяя ночь (по умолчанию)</td></tr>
      <tr><td><code>day</code></td><td>светлый пергамент</td></tr>
      <tr><td><code>inferno</code></td><td>тёмно-багровая «преисподняя»</td></tr>
    </table></div>
    <div class="code-block">
      <div class="code-head"><span>пример</span></div>
      <pre>theme inferno</pre>
    </div>
    <p>Неизвестное имя — ошибка компиляции со списком допустимых тем.</p>

    <h3>msg "&lt;текст&gt;"</h3>
    <p>Строки стартового журнала — показываются внизу экрана при запуске партии.
    Может быть сколько угодно.</p>

    <h2>Тайлы: tile</h2>
    <p>Тайл — «кирпичик» подземелья: как клетка выглядит и как себя ведёт.</p>
    <div class="code-block">
      <div class="code-head"><span>синтаксис</span></div>
      <pre>tile &lt;id&gt; &lt;символ&gt; &lt;цвет&gt; [walk|solid] [see|opaque] [stone|soft|wet]</pre>
    </div>
    <div class="table-wrap"><table>
      <tr><th>Элемент</th><th>Смысл</th></tr>
      <tr><td><code>&lt;id&gt;</code></td><td>имя тайла; используется в entity и для поиска символа на карте</td></tr>
      <tr><td><code>&lt;символ&gt;</code></td><td>один печатный символ, который рисуется</td></tr>
      <tr><td><code>&lt;цвет&gt;</code></td><td>имя цвета из таблицы ниже</td></tr>
      <tr><td><code>walk</code> / <code>solid</code></td><td>проходимость (по умолчанию walk)</td></tr>
      <tr><td><code>see</code> / <code>opaque</code></td><td>прозрачность для обзора (по умолчанию see)</td></tr>
      <tr><td><code>stone</code> / <code>soft</code> / <code>wet</code></td><td>поверхность клетки: от неё зависит звук шага (по умолчанию stone)</td></tr>
    </table></div>
    <p>Флаги можно перечислять в любом порядке.</p>

    <div class="table-wrap"><table>
      <tr><th>Поверхность</th><th>Звук шага</th><th>Примеры</th></tr>
      <tr><td><code>stone</code></td><td>обычный «тук»</td><td>камень, плитка, земля</td></tr>
      <tr><td><code>soft</code></td><td>приглушённый</td><td>мох, песок, трава</td></tr>
      <tr><td><code>wet</code></td><td>«мокрый»/чавкающий</td><td>вода, грязь, лава</td></tr>
    </table></div>

    <div class="code-block">
      <div class="code-head"><span>пример</span></div>
      <pre>tile floor   .  gray       walk see  stone
tile wall    #  dark_gray  solid opaque
tile moss    ,  green      walk see  soft
tile water   ~  blue       walk see  wet
tile hero    @  yellow     walk see
tile goblin  g  red        walk see
tile gold    $  gold       walk see</pre>
    </div>

    <div class="callout">
      <div class="callout-icon">💡</div>
      <p><strong>Подсказка гильдии:</strong> символ тайла — это «ключ» карты. В блоке
      <code>map</code> каждый символ ищется по совпадению с символом тайла.
      Неизвестный символ превращается в тайл с id 0 — держите символы согласованными.</p>
    </div>

    <h2>Доступные цвета</h2>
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

    <h2>Карта: map { ... }</h2>
    <p>Блок карты: каждая строка — в двойных кавычках; символы соответствуют символам тайлов.</p>
    <div class="code-block">
      <div class="code-head"><span>пример</span></div>
      <pre>map {
"########################################"
"#......................................#"
"########################################"
}</pre>
    </div>
    <div class="callout blood">
      <div class="callout-icon">⚠️</div>
      <p><strong>Призрачные символы.</strong> В карте должны быть только пол и стены.
      Символы сущностей (<code>@</code>, <code>g</code>, <code>$</code>) движок рисует
      поверх клетки из тайла самой сущности: если вписать их прямо в карту, после
      гибели врага или подбора предмета на клетке останется «призрак»-символ.</p>
    </div>
    <ul>
      <li>строки могут быть <strong>короче</strong> <code>size</code> — хвост добивается первым
          проходимым тайлом;</li>
      <li>строки <strong>длиннее</strong> <code>size</code> обрезаются;</li>
      <li>пустые строки и комментарии внутри блока игнорируются;</li>
      <li>координаты <code>(0, 0)</code> — левый верхний угол; X — столбец, Y — строка.</li>
    </ul>

    <h2>Сущности: entity</h2>
    <div class="code-block">
      <div class="code-head"><span>синтаксис</span></div>
      <pre>entity &lt;тайл&gt; &lt;имя&gt; &lt;x&gt; &lt;y&gt; [hp N] [max_hp N] [atk N] [def N] [player] [item] [hostile]</pre>
    </div>
    <div class="table-wrap"><table>
      <tr><th>Флаг</th><th>Смысл</th></tr>
      <tr><td><code>player</code></td><td>игровой персонаж (<strong>ровно один</strong> на карту)</td></tr>
      <tr><td><code>hostile</code></td><td>враг: жадно идёт к игроку и бьёт вблизи</td></tr>
      <tr><td><code>item</code></td><td>подбираемый предмет (исчезает при подборе)</td></tr>
      <tr><td><code>hp N</code> / <code>max_hp N</code></td><td>здоровье и максимум</td></tr>
      <tr><td><code>atk N</code></td><td>сила атаки</td></tr>
      <tr><td><code>def N</code></td><td>защита (вычитается из урона, минимум 1)</td></tr>
    </table></div>

    <div class="code-block">
      <div class="code-head"><span>пример</span></div>
      <pre>entity hero   Hero   3 2   hp 14 atk 4 def 1 player
entity goblin Goblin 24 2  hp 4  atk 2 def 0 hostile
entity gold   Gold   21 3  item</pre>
    </div>
    <p>Идентификаторы сущностей присваиваются по порядку (1, 2, 3, …); игрок
    находится по <code>GameDef.player_id</code>.</p>

    <h2>Скрипт игровой логики: script</h2>
    <div class="code-block">
      <div class="code-head"><span>синтаксис</span></div>
      <pre>script "&lt;файл.lua&gt;"</pre>
    </div>
    <p>Подключает <strong>Lua-скрипт</strong> с игровой логикой: обработчики событий
    (<code>on_turn</code>, <code>on_pickup</code>, <code>on_kill</code>, …), свои правила,
    спавн сущностей, сообщения и звуки. Скрипт исполняется во встроенной VM Lua 5.4 —
    установленный Lua не нужен.</p>
    <ul>
      <li>путь разрешается относительно каталога, где лежит <code>.rgl</code>;</li>
      <li>допустима ровно одна директива <code>script</code> на игру;</li>
      <li>скрипт вшивается в <code>.rlpack</code> (формат v2+) и в нативный бинарник.</li>
    </ul>
    <div class="callout gold">
      <div class="callout-icon">🔮</div>
      <p>Полное описание событий, таблицы <code>world</code> и API — на странице
      <a href="#/scripting">Книга заклинаний</a>. Рабочий пример —
      <code>examples/script_demo.rgl</code> + <code>examples/script_demo.lua</code>.</p>
    </div>

    <h2>Типичные ошибки парсера</h2>
    <div class="table-wrap"><table>
      <tr><th>Сообщение</th><th>Причина</th></tr>
      <tr><td><code>expected: game "&lt;name&gt;"</code></td><td>после game нет названия</td></tr>
      <tr><td><code>size: width/height must be integers</code></td><td>size с нечисловыми значениями</td></tr>
      <tr><td><code>victory: expected 'collect' or 'kill'</code></td><td>неизвестное условие победы</td></tr>
      <tr><td><code>expected: theme &lt;night|day|inferno&gt;</code></td><td>после theme нет имени темы</td></tr>
      <tr><td><code>theme: unknown theme '...'</code></td><td>неизвестное имя темы</td></tr>
      <tr><td><code>tile: unknown flag</code></td><td>опечатка во флаге тайла</td></tr>
      <tr><td><code>entity: unknown tile</code></td><td>тайл с таким именем не объявлен</td></tr>
      <tr><td><code>unterminated map block</code></td><td>не хватает <code>}</code> у блока map</td></tr>
      <tr><td><code>only one 'script' directive allowed</code></td><td>в файле две директивы script</td></tr>
      <tr><td><code>cannot read script '...'</code></td><td>файл скрипта не найден или не читается</td></tr>
    </table></div>

    <p>
      <a class="btn" href="#/runtime-api">🧙 Гримуар рантайма</a>
      <a class="btn secondary" href="#/scripting">🔮 Книга заклинаний</a>
    </p>
  `
},

/* ─────────────────────────── API РАНТАЙМА ─────────────────────────── */
{
  id: "runtime-api",
  icon: "🧙",
  title: "Гримуар рантайма — API rl_engine",
  subtitle: "движок как Rust-библиотека",
  html: `
    <div class="page-header">
      <h1 class="page-title">🧙 Гримуар рантайма</h1>
      <p class="page-subtitle">публичные типы и функции библиотеки rl_engine</p>
    </div>

    <p>Движок можно использовать не только через <code>rlc</code>, но и как обычную
    Rust-библиотеку: собрать <code>GameDef</code> в коде, прогнать партию headless
    или встроить в своё приложение.</p>

    <h2>Реэкспорты из корня крейта</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">use</span> rl_engine::{
    run, run_from_pack, Game, GameDef,      <span class="cm">// игровой цикл и описание</span>
    Color, Surface, TileDef,                 <span class="cm">// тайлы, цвета, поверхности</span>
    GameMap,                                 <span class="cm">// сетка подземелья</span>
    Ai, Entity,                              <span class="cm">// сущности и поведение</span>
    Input, ScreenBuffer,                     <span class="cm">// ввод и буфер экрана</span>
    draw_frame, Align, Dialog, DialogResult, <span class="cm">// UI: рамки, диалоги</span>
    FrameStyle, KeyHints, Label, Menu,       <span class="cm">// UI: меню, лейблы</span>
    MenuResult, ProgressBar, Rect, Size,     <span class="cm">// UI: компоновка</span>
    Theme,                                   <span class="cm">// UI: цветовые темы</span>
};</code></pre>
    </div>
    <p>Модули: <code>tile</code>, <code>map</code>, <code>entity</code>, <code>fov</code>,
    <code>term</code>, <code>ui</code>, <code>sound</code>, <code>game</code>, <code>pack</code>, <code>rlc</code>.</p>

    <h2>GameDef — статическое описание игры</h2>
    <div class="table-wrap"><table>
      <tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
      <tr><td><code>name</code></td><td>String</td><td>название игры</td></tr>
      <tr><td><code>width</code>, <code>height</code></td><td>usize</td><td>размер карты в клетках</td></tr>
      <tr><td><code>vision_radius</code></td><td>i32</td><td>радиус обзора игрока</td></tr>
      <tr><td><code>tiles</code></td><td>Vec&lt;TileDef&gt;</td><td>все типы клеток (индексируются по id)</td></tr>
      <tr><td><code>map</code></td><td>GameMap</td><td>сетка подземелья</td></tr>
      <tr><td><code>entities</code></td><td>Vec&lt;Entity&gt;</td><td>игрок, монстры, предметы</td></tr>
      <tr><td><code>player_id</code></td><td>u32</td><td>id сущности-игрока</td></tr>
      <tr><td><code>victory</code></td><td>Victory</td><td>условие победы</td></tr>
      <tr><td><code>intro</code></td><td>Vec&lt;String&gt;</td><td>стартовые строки журнала</td></tr>
      <tr><td><code>script</code></td><td>Option&lt;String&gt;</td><td>исходник Lua-скрипта игровой логики (директива <code>script</code>)</td></tr>
      <tr><td><code>theme</code></td><td>ui::Theme</td><td>цветовая тема интерфейса (директива <code>theme</code>)</td></tr>
    </table></div>

    <h3>Victory</h3>
    <div class="table-wrap"><table>
      <tr><th>Вариант</th><th>Победа когда</th></tr>
      <tr><td><code>CollectAllItems</code></td><td>все item подобраны</td></tr>
      <tr><td><code>KillAllHostiles</code></td><td>все hostile мертвы</td></tr>
    </table></div>

    <h2>TileDef — тип клетки</h2>
    <div class="table-wrap"><table>
      <tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
      <tr><td><code>symbol</code></td><td>char</td><td>рисуемый символ</td></tr>
      <tr><td><code>color</code></td><td>Color</td><td>цвет символа</td></tr>
      <tr><td><code>walkable</code></td><td>bool</td><td>можно ли ходить</td></tr>
      <tr><td><code>transparent</code></td><td>bool</td><td>проходит ли обзор</td></tr>
      <tr><td><code>surface</code></td><td>Surface</td><td>поверхность клетки (звук шага)</td></tr>
      <tr><td><code>name</code></td><td>String</td><td>имя тайла</td></tr>
    </table></div>

    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">use</span> rl_engine::{Color, Surface, TileDef};

<span class="kw">let</span> floor = TileDef::new(<span class="st">'.'</span>, Color::new(<span class="nu">150</span>, <span class="nu">150</span>, <span class="nu">150</span>), <span class="st">"floor"</span>);
<span class="kw">let</span> wall = TileDef::new(<span class="st">'#'</span>, Color::new(<span class="nu">105</span>, <span class="nu">105</span>, <span class="nu">105</span>), <span class="st">"wall"</span>)
    .walkable(<span class="kw">false</span>)
    .transparent(<span class="kw">false</span>);
<span class="kw">let</span> moss = TileDef::new(<span class="st">','</span>, Color::new(<span class="nu">95</span>, <span class="nu">215</span>, <span class="nu">95</span>), <span class="st">"moss"</span>)
    .surface(Surface::Soft); <span class="cm">// приглушённый звук шага</span></code></pre>
    </div>

    <h3>Surface — поверхность клетки</h3>
    <div class="table-wrap"><table>
      <tr><th>Вариант</th><th>.rgl-флаг</th><th>Звук шага</th></tr>
      <tr><td><code>Stone</code> (по умолчанию)</td><td><code>stone</code></td><td><code>Sfx::Step</code></td></tr>
      <tr><td><code>Soft</code></td><td><code>soft</code></td><td><code>Sfx::StepSoft</code></td></tr>
      <tr><td><code>Wet</code></td><td><code>wet</code></td><td><code>Sfx::StepWet</code></td></tr>
    </table></div>
    <p>Методы: <code>Surface::name()</code> — читаемое имя, <code>Surface::by_name()</code> —
    разбор имени из <code>.rgl</code>/pack.</p>

    <h2>GameMap — сетка подземелья</h2>
    <div class="table-wrap"><table>
      <tr><th>Метод</th><th>Назначение</th></tr>
      <tr><td><code>new(width, height, fill)</code></td><td>карта заданного размера, все клетки = fill</td></tr>
      <tr><td><code>from_rows(rows, tiles)</code></td><td>карта из ASCII-строк</td></tr>
      <tr><td><code>in_bounds(x, y)</code></td><td>внутри ли клетка границ</td></tr>
      <tr><td><code>tile_at(x, y)</code></td><td>id тайла в клетке</td></tr>
      <tr><td><code>set(x, y, id)</code></td><td>поставить тайл</td></tr>
      <tr><td><code>walkable(tiles, x, y)</code></td><td>проходима ли клетка</td></tr>
      <tr><td><code>transparent(tiles, x, y)</code></td><td>прозрачна ли клетка для обзора</td></tr>
    </table></div>

    <h2>Entity — сущность на карте</h2>
    <div class="table-wrap"><table>
      <tr><th>Поле</th><th>Тип</th><th>Смысл</th></tr>
      <tr><td><code>id</code></td><td>u32</td><td>уникальный идентификатор</td></tr>
      <tr><td><code>tile</code></td><td>u16</td><td>индекс тайла (символ + цвет)</td></tr>
      <tr><td><code>x</code>, <code>y</code></td><td>i32</td><td>координаты (0-based)</td></tr>
      <tr><td><code>hp</code>, <code>max_hp</code></td><td>i32</td><td>здоровье и максимум</td></tr>
      <tr><td><code>attack</code>, <code>defense</code></td><td>i32</td><td>сила атаки и защита</td></tr>
      <tr><td><code>name</code></td><td>String</td><td>имя в журнале</td></tr>
      <tr><td><code>is_player</code></td><td>bool</td><td>игровой персонаж</td></tr>
      <tr><td><code>is_item</code></td><td>bool</td><td>подбираемый предмет</td></tr>
      <tr><td><code>ai</code></td><td>Ai</td><td>поведение: Static или Hostile</td></tr>
    </table></div>
    <p>Методы: <code>alive()</code> — hp &gt; 0;
    <code>damage_from(atk)</code> — урон с учётом защиты, <strong>минимум 1</strong>.</p>

    <h2>Game — состояние и цикл партии</h2>
    <div class="table-wrap"><table>
      <tr><th>Поле / метод</th><th>Смысл</th></tr>
      <tr><td><code>Game::new(def)</code></td><td>создать состояние из описания</td></tr>
      <tr><td><code>game.visible</code></td><td>клетки, видимые сейчас</td></tr>
      <tr><td><code>game.explored</code></td><td>исследованные клетки (помнятся приглушённо)</td></tr>
      <tr><td><code>game.log</code></td><td>журнал событий</td></tr>
      <tr><td><code>game.turn</code></td><td>номер текущего хода</td></tr>
      <tr><td><code>game.over</code> / <code>game.won</code></td><td>игра завершена / победой</td></tr>
      <tr><td><code>game.player()</code></td><td>ссылка на сущность игрока</td></tr>
      <tr><td><code>game.step(input)</code></td><td>один полный ход (игрок → монстры → обзор → итог)</td></tr>
      <tr><td><code>game.on_key(input)</code></td><td>хук ввода: породить событие скрипта <code>on_key</code></td></tr>
      <tr><td><code>game.drain_sfx()</code></td><td>забрать и очистить очередь звуковых событий шага</td></tr>
      <tr><td><code>game.say(msg)</code></td><td>добавить сообщение в журнал (для экранного слоя)</td></tr>
      <tr><td><code>game.build_screen()</code></td><td>собрать ScreenBuffer без ввода-вывода</td></tr>
      <tr><td><code>game.render(term)</code></td><td>нарисовать кадр в терминал</td></tr>
    </table></div>

    <h3>Порядок step</h3>
    <ol>
      <li>Действие игрока (движение / bump-to-attack / подбор / пропуск) — события
          <code>on_move</code>, <code>on_enter_tile</code>, <code>on_pickup</code>,
          <code>on_attack</code>, <code>on_kill</code>, <code>on_hurt</code>,
          <code>on_wait</code>.</li>
      <li>Если игра не закончилась — ход всех Hostile-сущностей.</li>
      <li>Пересчёт обзора от новой позиции игрока.</li>
      <li>Проверка победы/поражения — событие <code>on_end</code>.</li>
      <li><code>turn += 1</code>, затем событие <code>on_turn</code> (если игра продолжается).</li>
    </ol>

    <h2>Input — действие из клавиши</h2>
    <div class="table-wrap"><table>
      <tr><th>Вариант</th><th>Откуда</th></tr>
      <tr><td><code>Up</code> / <code>Down</code> / <code>Left</code> / <code>Right</code></td><td>стрелки или hjkl</td></tr>
      <tr><td><code>Wait</code></td><td><code>.</code> или <code>5</code></td></tr>
      <tr><td><code>Quit</code></td><td><code>q</code> или Ctrl-C</td></tr>
      <tr><td><code>Confirm</code></td><td>Enter или пробел</td></tr>
      <tr><td><code>Back</code></td><td>Esc или Backspace</td></tr>
      <tr><td><code>Char(c)</code></td><td>любой другой печатный символ</td></tr>
    </table></div>

    <h2>Запуск игры</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span></div>
      <pre><code><span class="cm">// Из готового описания (меню → партия → пауза → финал)</span>
rl_engine::run(def: GameDef) -> std::io::Result<()>;

<span class="cm">// Из байтов .rlpack (вызывает скомпилированная игра)</span>
rl_engine::run_from_pack(bytes: &[u8]) -> Result<(), String>;</code></pre>
    </div>

    <h2>sound — процедурные 8-bit звуки</h2>
    <p>Без внешних зависимостей: меандр синтезируется в WAV прямо в коде
    (22050 Гц, 16-бит PCM, моно), а проигрывает системный плеер —
    <code>afplay</code> на macOS, <code>paplay</code>/<code>aplay</code> на Linux.
    Если плеер не найден, звук молча отключается.</p>
    <div class="table-wrap"><table>
      <tr><th>Тип / функция</th><th>Назначение</th></tr>
      <tr><td><code>Sfx</code></td><td>пресеты: Step, StepSoft, StepWet, Pickup, Attack, Hurt, Kill, Victory, Defeat, Wait, Spell, MenuMove, MenuSelect</td></tr>
      <tr><td><code>sound::play(sfx)</code></td><td>неблокирующе поставить звук в очередь (в тестах — no-op)</td></tr>
      <tr><td><code>sound::enabled()</code> / <code>set_enabled(on)</code> / <code>toggle()</code></td><td>глобальный выключатель звука</td></tr>
      <tr><td><code>sound::volume()</code> / <code>set_volume(v)</code></td><td>громкость эффектов (0.0–1.0; set_volume возвращает применённую)</td></tr>
      <tr><td><code>sound::music_volume()</code> / <code>set_music_volume(v)</code></td><td>громкость музыкального слоя (отдельная от эффектов)</td></tr>
      <tr><td><code>sound::render_wav(notes, volume)</code></td><td>синтез WAV из нот [(частота_Гц, длительность_мс)]</td></tr>
      <tr><td><code>sound::preset(sfx)</code></td><td>ноты пресета</td></tr>
    </table></div>
    <p>Звук отключается переменной окружения <code>RL_SFX=off</code> (или <code>0</code>,
    <code>false</code>, <code>mute</code>, <code>no</code>). В игре клавиша <code>M</code>
    переключает звук на лету, <code>-</code>/<code>+</code> — громкость эффектов.
    Очередь с фоном-потоком: игровой цикл не ждёт звук, а переполненные события
    отбрасываются.</p>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">use</span> rl_engine::sound;

sound::set_enabled(<span class="kw">true</span>);
sound::set_volume(<span class="nu">0.6</span>);
sound::play(sound::Sfx::Victory); <span class="cm">// не блокирует игровой цикл</span></code></pre>
    </div>

    <h2>script — Lua-скрипты игровой логики</h2>
    <p>Игровая логика может жить в отдельном Lua-файле, подключённом к <code>.rgl</code>
    директивой <code>script "file.lua"</code>. Скрипт исполняется во встроенной VM
    Lua 5.4 (крейт <code>mlua</code>); полный гид — в
    <a href="#/scripting">🔮 Книге заклинаний</a>.</p>
    <div class="table-wrap"><table>
      <tr><th>Тип / функция</th><th>Назначение</th></tr>
      <tr><td><code>script::Script::new(source, map, tiles)</code></td><td>скомпилировать и выполнить скрипт</td></tr>
      <tr><td><code>script::Script::fire(event, snap, args)</code></td><td>породить событие (вызвать обработчик)</td></tr>
      <tr><td><code>script::Script::take_commands()</code></td><td>забрать очередь команд от скрипта</td></tr>
      <tr><td><code>script::Command</code></td><td>Say, Sfx, Spawn, Despawn, SetHp, SetAttack, SetDefense</td></tr>
      <tr><td><code>script::EventArgs</code></td><td>None, Move, EnterTile, Key, Pickup, Attack, Kill, Despawn, Hurt, End</td></tr>
      <tr><td><code>script::WorldSnapshot</code></td><td>снимок состояния для таблицы world</td></tr>
      <tr><td><code>script::sfx_from_name(name)</code></td><td>имя звука из скрипта → Sfx (None — неизвестное)</td></tr>
    </table></div>
    <p><code>Game</code> сам дёргает <code>fire_script</code> в нужный момент партии;
    вручную это нужно только при собственной интеграции.</p>

    <h2>Headless-симуляция</h2>
    <p><code>Game</code> не зависит от терминала — партию можно прогнать в тестах:</p>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">let mut</span> game = Game::new(def);

<span class="kw">while</span> !game.over {
    <span class="kw">let</span> input = Input::Right; <span class="cm">// например, решение ИИ или из теста</span>
    game.step(input);         <span class="cm">// игрок + монстры + обзор + итог</span>
}

<span class="cm">// Рендер тоже можно проверить без терминала:</span>
<span class="kw">let</span> buf = game.build_screen();
<span class="kw">let</span> ansi = rl_engine::term::buffer_to_ansi(&amp;buf);</code></pre>
    </div>
    <p>Готовая песочница — <code>game::simulate</code>: прогоняет партию с ботом и
    возвращает итог (для интеграционных тестов и балансировки):</p>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">use</span> rl_engine::{game, GameDef};
<span class="kw">use</span> rl_engine::term::Input;

<span class="kw">let</span> def: GameDef = <span class="cm">/* ... */</span>;
<span class="kw">let</span> report = game::simulate(&amp;def, |_g| Input::Right, <span class="nu">200</span>);
<span class="cm">// report.turns — сыграно ходов, report.over / report.won — исход,</span>
<span class="cm">// report.log — последние записи журнала</span>
<span class="kw">assert!</span>(report.turns &lt;= <span class="nu">200</span>);</code></pre>
    </div>

    <p>
      <a class="btn" href="#/ui-toolkit">🛠 Мастерская интерфейсов</a>
      <a class="btn secondary" href="#/architecture">🏰 Чердаки башни</a>
    </p>
  `
},

/* ─────────────────────────── КНИГА ЗАКЛИНАНИЙ (LUA) ─────────────────────────── */
{
  id: "scripting",
  icon: "🔮",
  title: "Книга заклинаний — Lua-скриптинг",
  subtitle: "своя игровая логика на Lua: события, world, API действий",
  html: `
    <div class="page-header">
      <h1 class="page-title">🔮 Книга заклинаний</h1>
      <p class="page-subtitle">Lua-скриптинг игровой логики</p>
    </div>

    <p><code>.rgl</code> описывает <strong>мир</strong>: тайлы, карту, сущности и условие
    победы. Когда игре нужны <strong>свои правила</strong> — месть подземелья за поднятое
    золото, ярость босса на половине здоровья, реакция на каждое действие героя —
    на помощь приходят <strong>Lua-скрипты</strong>: отдельный <code>.lua</code>-файл с
    логикой, подключаемый директивой <code>script</code>. Скрипт исполняется во
    <strong>встроенной VM Lua 5.4</strong> (крейт <code>mlua</code>, vendored) — установленный
    Lua не нужен, бинарник остаётся самодостаточным.</p>

    <h2>Как это работает</h2>
    <div class="code-block">
      <div class="code-head"><span>поток</span></div>
      <pre>.rgl (мир) ──► script "logic.lua" ──► парсер ──► GameDef.script
                                                  │
.rlpack (v2+, скрипт внутри) ◄─────────────────────┘
                                                  │
                              Game: событие ──► fire_script("on_*")
                                                  │
                              Lua-обработчик ──► команды (say/spawn/...)
                                                  │
                              движок применяет команды ──► журнал, мир</pre>
    </div>
    <ol>
      <li>Директива <code>script "logic.lua"</code> подключает файл (путь — относительно
          самого <code>.rgl</code>).</li>
      <li>Скрипт вшивается в <code>.rlpack</code> (формат v2+) и в бинарник.</li>
      <li>Движок порождает <strong>события</strong> и вызывает одноимённые функции скрипта.</li>
      <li>Скрипт <strong>складывает команды</strong> в очередь, а движок применяет их после
          возврата обработчика.</li>
    </ol>

    <h2>Подключение: директива script</h2>
    <div class="code-block">
      <div class="code-head"><span>.rgl</span></div>
      <pre>script "logic.lua"</pre>
    </div>
    <ul>
      <li>путь разрешается относительно каталога, где лежит <code>.rgl</code>;</li>
      <li>допустима <strong>ровно одна</strong> директива <code>script</code> на игру;</li>
      <li>ошибка чтения или синтаксиса Lua — ошибка компиляции игры;</li>
      <li>ошибка выполнения верхнего уровня попадает в журнал — партия идёт без скрипта.</li>
    </ul>
    <div class="code-block">
      <div class="code-head"><span>bash</span></div>
      <pre>./target/release/rlc check examples/script_demo.rgl
<span class="cm"># ok: 'Script Demo' — 24x10, 5 tiles, 5 entities, victory=CollectAllItems, script=lua</span></pre>
    </div>

    <h2>События</h2>
    <p>Обработчик — <strong>глобальная Lua-функция</strong> с именем события. Первый
    аргумент всегда таблица <code>world</code>.</p>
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
      <tr><td>игра закончилась</td><td><code>on_end</code></td><td><code>world, won</code></td></tr>
    </table></div>
    <p>Неопределённый обработчик — не ошибка: событие просто проходит мимо. Имена
    событий и порядок их срабатывания стабильны:</p>
    <div class="code-block">
      <div class="code-head"><span>порядок</span></div>
      <pre>on_start
   │
   ▼
ход: on_key (любая клавиша) ──► on_move ──► on_enter_tile / on_pickup /
     on_attack ──► on_kill / on_hurt   (пропуск хода: on_wait)
     (ход монстров: снова on_attack ──► on_kill / on_hurt)
   │
   ▼
on_end (если партия окончена)  ──►  on_turn (в конце хода, если игра идёт)</pre>
    </div>

    <h3>Имена клавиш в on_key</h3>
    <p><code>on_key</code> видит <strong>все</strong> нажатия — до остальной обработки,
    включая клавиши, не тратящие ход:</p>
    <div class="table-wrap"><table>
      <tr><th>Имя</th><th>Клавиши</th></tr>
      <tr><td><code>up</code> / <code>down</code> / <code>left</code> / <code>right</code></td><td>стрелки и <code>h j k l</code></td></tr>
      <tr><td><code>wait</code></td><td><code>.</code> или <code>5</code></td></tr>
      <tr><td><code>confirm</code> / <code>back</code></td><td><code>Enter</code> / пробел, <code>Esc</code> / <code>Backspace</code></td></tr>
      <tr><td><code>quit</code></td><td><code>q</code>, <code>Ctrl-C</code></td></tr>
      <tr><td><code>char:&lt;символ&gt;</code></td><td>любая печатная клавиша (например, <code>char:f</code>)</td></tr>
    </table></div>
    <p>Буквенные команды (заклинания, подсказки, инвентарь) удобно вешать именно на
    <code>on_key</code> с префиксом <code>char:</code> — такие клавиши не двигают героя
    и не тратят ход, поэтому обработчик может безопасно менять состояние скрипта.</p>

    <h2>Таблица world</h2>
    <div class="table-wrap"><table>
      <tr><th>Поле</th><th>Смысл</th></tr>
      <tr><td><code>turn</code></td><td>номер текущего хода</td></tr>
      <tr><td><code>width</code>, <code>height</code></td><td>размер карты в клетках</td></tr>
      <tr><td><code>player</code></td><td>таблица игрока</td></tr>
      <tr><td><code>entities</code></td><td>все живые сущности</td></tr>
      <tr><td><code>items_left</code></td><td>сколько предметов ещё не подобрано</td></tr>
      <tr><td><code>hostiles_left</code></td><td>сколько враждебных сущностей живо</td></tr>
    </table></div>

    <h3>Сущность</h3>
    <div class="table-wrap"><table>
      <tr><th>Поле</th><th>Смысл</th></tr>
      <tr><td><code>id</code></td><td>идентификатор (для despawn / set_*)</td></tr>
      <tr><td><code>name</code>, <code>tile</code></td><td>имя и имя тайла</td></tr>
      <tr><td><code>x</code>, <code>y</code></td><td>координаты</td></tr>
      <tr><td><code>hp</code>, <code>max_hp</code></td><td>здоровье и максимум</td></tr>
      <tr><td><code>attack</code>, <code>defense</code></td><td>атака и защита</td></tr>
      <tr><td><code>alive</code></td><td>жива ли сущность</td></tr>
      <tr><td><code>is_player</code>, <code>is_item</code>, <code>hostile</code></td><td>роли сущности</td></tr>
    </table></div>

    <h2>Функции API</h2>
    <div class="table-wrap"><table>
      <tr><th>Вызов</th><th>Что делает</th></tr>
      <tr><td><code>world.tile(x, y)</code></td><td>имя тайла в клетке (<code>nil</code> — вне карты)</td></tr>
      <tr><td><code>world.walkable(x, y)</code></td><td>проходима ли клетка</td></tr>
      <tr><td><code>world.say(msg)</code></td><td>строка в игровой журнал</td></tr>
      <tr><td><code>world.sfx(name)</code></td><td>звук: step, step_soft, step_wet, pickup, attack, hurt, kill, victory, defeat, wait, spell, menu_move, menu_select</td></tr>
      <tr><td><code>world.spawn(spec)</code></td><td>создать сущность (обязательны <code>tile</code>, <code>x</code>, <code>y</code>)</td></tr>
      <tr><td><code>world.despawn(id)</code></td><td>убрать сущность</td></tr>
      <tr><td><code>world.set_hp(id, hp)</code></td><td>изменить здоровье</td></tr>
      <tr><td><code>world.set_attack(id, v)</code></td><td>изменить атаку</td></tr>
      <tr><td><code>world.set_defense(id, v)</code></td><td>изменить защиту</td></tr>
    </table></div>
    <p>Поля <code>spawn</code>: <code>tile</code>, <code>x</code>, <code>y</code> обязательны;
    <code>name</code>, <code>hp</code> (1), <code>max_hp</code>, <code>attack</code> (0),
    <code>defense</code> (0), <code>hostile</code> (false), <code>item</code> (false) — нет.</p>
    <p>💡 <code>step_soft</code> / <code>step_wet</code> — варианты шага по мягкой и
    влажной поверхности; движок сам подбирает звук шага по поверхности тайла
    (<code>soft</code> / <code>wet</code> / <code>stone</code> во флагах <code>tile</code>),
    а скрипт может воспроизвести их намеренно — например, для эха или подсказки
    игроку.</p>

    <h2>Команды: почему не «здесь и сейчас»</h2>
    <p>Вызовы <code>say</code>, <code>spawn</code>, <code>set_hp</code>… <strong>накапливаются
    в очереди</strong>, а движок применяет их после успешного возврата обработчика.
    Если обработчик упал с ошибкой, половинно применённых изменений не остаётся —
    состояние мира остаётся согласованным.</p>

    <h2>Безопасность</h2>
    <p>Скрипт — чужой код в процессе игры, поэтому у VM есть четыре ограничителя:</p>
    <div class="table-wrap"><table>
      <tr><th>Защита</th><th>Механизм</th></tr>
      <tr><td>Ошибки обработчиков</td><td>pcall-семантика: ошибка уходит в журнал, партия продолжается</td></tr>
      <tr><td>Бесконечные циклы</td><td>хук по инструкциям VM: &gt; 10 млн инструкций — обработчик прерывается</td></tr>
      <tr><td>Жор памяти</td><td>лимит состояния Lua — 16 МиБ</td></tr>
      <tr><td>Песочница</td><td>VM не открывает библиотеки <code>io</code>/<code>os</code>/<code>debug</code>, а имена
          <code>require</code>, <code>load</code>, <code>loadstring</code>, <code>dofile</code> принудительно
          обнуляются — у скрипта нет пути к файловой системе и процессу</td></tr>
    </table></div>

    <h2>Пример: script_demo.lua</h2>
    <div class="code-block">
      <div class="code-head"><span>lua</span></div>
      <pre><span class="cm">-- Счётчик убийств — переменная модуля (живёт всю партию).</span>
local kills = 0

function on_start(world)
    world.say("Скрипт активен. Ход: " .. world.turn)
    world.say("Цель: собрать золото. Осталось: " .. world.items_left)
end

<span class="cm">-- За каждое поднятое золото подземелье «мстит»: спавнит гоблина.</span>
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
end</pre>
    </div>

    <p>Запуск демо:</p>
    <div class="code-block">
      <div class="code-head"><span>bash</span></div>
      <pre>./target/release/rlc run examples/script_demo.rgl
<span class="cm"># или</span>
./target/release/rlc build examples/script_demo.rgl -o script_demo &amp;&amp; ./script_demo</pre>
    </div>

    <h2>Модульный стиль</h2>
    <p>Обработчики обязаны быть <strong>глобальными</strong> (так VM их находит), а всё
    остальное лучше делать <code>local</code>: состояние партии, вспомогательные функции,
    константы. Так скрипт похож на модуль с приватной начинкой и тонким слоем публичных
    обработчиков — глобальное пространство VM не засоряется:</p>
    <div class="code-block">
      <div class="code-head"><span>lua</span></div>
      <pre><span class="cm">-- состояние партии: локальная таблица уровня модуля</span>
<span class="kw">local</span> state = { kills = <span class="nu">0</span>, spell_charges = <span class="nu">3</span> }

<span class="cm">-- помощники: локальные функции (событиями не являются)</span>
<span class="kw">local function</span> cell_free(world, x, y)
    <span class="kw">for</span> i = <span class="nu">1</span>, #world.entities <span class="kw">do</span>
        <span class="kw">local</span> e = world.entities[i]
        <span class="kw">if</span> e.x == x <span class="kw">and</span> e.y == y <span class="kw">then return false end</span>
    <span class="kw">end</span>
    <span class="kw">return true</span>
<span class="kw">end</span>

<span class="cm">-- «публичный интерфейс»: глобальные обработчики = имена событий</span>
<span class="kw">function</span> on_kill(world, victim, x, y)
    state.kills = state.kills + <span class="nu">1</span>
<span class="kw">end</span></pre>
    </div>
    <p>Полноценный пример такого стиля — все 12 событий и весь API мира — в
    <code>examples/ashen_crypt.lua</code> («Пепельный Склеп»: тема inferno, зоны
    поверхностей, босс с яростью, заклинание с лимитом зарядов).</p>

    <div class="callout">
      <div class="callout-icon">💡</div>
      <p><strong>Подсказка гильдии:</strong> обработчик должен быть <strong>глобальной</strong>
      функцией (<code>function on_turn(world) ... end</code>), а не <code>local</code> —
      иначе движок его не увидит.</p>
    </div>

    <p>
      <a class="btn" href="#/rgl-language">📜 Кодекс подземелий</a>
      <a class="btn secondary" href="#/first-project-guide">🗺 Первый квест</a>
    </p>
  `
},

/* ─────────────────────────── UI-ИНСТРУМЕНТЫ ─────────────────────────── */
{
  id: "ui-toolkit",
  icon: "🛠",
  title: "Мастерская интерфейсов — модуль ui",
  subtitle: "компоновка, рамки, лейблы, меню, диалоги, полосы",
  html: `
    <div class="page-header">
      <h1 class="page-title">🛠 Мастерская интерфейсов</h1>
      <p class="page-subtitle">строительные блоки ретро-RPG интерфейсов</p>
    </div>

    <p>Модуль <code>rl_engine::ui</code> — набор строительных блоков для ретро-RPG
    интерфейсов: компоновка, рамки, лейблы, меню, диалоги, полосы прогресса,
    подсказки клавиш и цветовые темы. Все виджеты рисуют в <code>ScreenBuffer</code>,
    не зависят от терминала и легко тестируются headless.</p>

    <h2>Палитра ui::palette</h2>
    <div class="table-wrap"><table>
      <tr><th>Константа</th><th>RGB</th><th>Для чего</th></tr>
      <tr><td><code>GOLD</code></td><td>(255, 200, 60)</td><td>заголовки, курсоры, акценты</td></tr>
      <tr><td><code>PARCHMENT</code></td><td>(230, 220, 180)</td><td>основной текст</td></tr>
      <tr><td><code>STONE</code></td><td>(140, 140, 150)</td><td>неактивные элементы, подсказки</td></tr>
      <tr><td><code>BLOOD</code></td><td>(210, 70, 70)</td><td>опасность, поражение</td></tr>
      <tr><td><code>MOSS</code></td><td>(110, 190, 110)</td><td>здоровье, успех</td></tr>
      <tr><td><code>MANA</code></td><td>(100, 150, 230)</td><td>магия, информация</td></tr>
      <tr><td><code>NIGHT</code></td><td>(10, 10, 22)</td><td>фон всего экрана</td></tr>
      <tr><td><code>PANEL_BG</code></td><td>(24, 22, 44)</td><td>фон панелей и меню</td></tr>
      <tr><td><code>HIGHLIGHT_BG</code></td><td>(64, 52, 120)</td><td>фон выделенного пункта</td></tr>
    </table></div>
    <p>Любой цвет можно заменить полями виджета (<code>fg</code>, <code>bg</code>,
    <code>selected_fg</code>, …) или собрать в цветовую тему.</p>

    <h2>Цветовые темы: ui::Theme</h2>
    <p><code>Theme</code> — именованный набор цветов интерфейса: фон экрана, панели,
    выделенный пункт меню, «золото», текст, «камень» и акценты (кровь / мох / мана).
    Встроенные пресеты задаются директивой <code>theme &lt;имя&gt;</code> в <code>.rgl</code>
    и окрашивают всё экранное приложение (игровой экран, меню, диалоги):</p>
    <div class="table-wrap"><table>
      <tr><th>Тема</th><th>Настроение</th></tr>
      <tr><td><code>night</code></td><td>тёмно-синяя ночь — цвета <code>palette</code> (по умолчанию)</td></tr>
      <tr><td><code>day</code></td><td>светлый пергамент, тёмные «чернила»</td></tr>
      <tr><td><code>inferno</code></td><td>тёмно-багровая, огненные акценты</td></tr>
    </table></div>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">use</span> rl_engine::ui::Theme;

<span class="kw">let</span> theme = Theme::by_name(<span class="st">"inferno"</span>).unwrap_or_default();
<span class="cm">// theme.night, theme.panel_bg, theme.gold, theme.parchment, ...</span>

<span class="kw">let</span> label = Label::new(<span class="st">"Пепельный Склеп"</span>).fg(theme.gold);
<span class="cm">// вместо Label::new("...").fg(palette::GOLD)</span></code></pre>
    </div>
    <p>Поля темы открыты: можно собрать свою тему и подставить её во все виджеты, не
    вытаскивая цвета из <code>palette</code> по отдельности. Имена встроенных тем — в
    <code>Theme::NAMES</code>; разбор по имени — <code>Theme::by_name</code>
    (регистронезависимо).</p>

    <h2>Компоновка: Rect и Size</h2>
    <h3>Rect — прямоугольная область</h3>
    <div class="table-wrap"><table>
      <tr><th>Поле / метод</th><th>Смысл</th></tr>
      <tr><td><code>x</code>, <code>y</code></td><td>левый верхний угол</td></tr>
      <tr><td><code>w</code>, <code>h</code></td><td>ширина и высота в символах</td></tr>
      <tr><td><code>inner(pad)</code></td><td>внутренняя область с отступами</td></tr>
      <tr><td><code>centered(w, h)</code></td><td>центрировать размер в области</td></tr>
      <tr><td><code>split_v(&amp;[Size])</code></td><td>деление по вертикали (сверху вниз)</td></tr>
      <tr><td><code>split_h(&amp;[Size])</code></td><td>деление по горизонтали</td></tr>
    </table></div>

    <h3>Size — доля в компоновке</h3>
    <div class="table-wrap"><table>
      <tr><th>Вариант</th><th>Смысл</th></tr>
      <tr><td><code>Size::Fixed(n)</code></td><td>ровно n символов/строк</td></tr>
      <tr><td><code>Size::Fill</code></td><td>всё оставшееся место</td></tr>
      <tr><td><code>Size::Percent(p)</code></td><td>p процентов от общего размера</td></tr>
    </table></div>

    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">let</span> parts = screen.split_v(&amp;[
    Size::Fixed(<span class="nu">1</span>),  <span class="cm">// строка заголовка</span>
    Size::Fill,      <span class="cm">// всё остальное — игровое поле</span>
    Size::Fixed(<span class="nu">3</span>),  <span class="cm">// три строки футера</span>
]);</code></pre>
    </div>

    <h2>Рамки: FrameStyle и draw_frame</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">let</span> style = FrameStyle::double(palette::GOLD)   <span class="cm">// ╔═╗║╚╝, полужирно</span>
    .with_bg(palette::NIGHT);
draw_frame(&amp;<span class="kw">mut</span> buf, Rect::new(<span class="nu">0</span>, <span class="nu">0</span>, <span class="nu">40</span>, <span class="nu">10</span>), Some(<span class="st">"Таверна"</span>), style);</code></pre>
    </div>

    <h2>Label — текстовый лейбл</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code>Label::new(<span class="st">"Золото: 3/6"</span>)
    .fg(palette::GOLD)
    .bold()
    .align(Align::Center)
    .render(&amp;<span class="kw">mut</span> buf, Rect::new(<span class="nu">0</span>, <span class="nu">0</span>, <span class="nu">20</span>, <span class="nu">1</span>));</code></pre>
    </div>
    <p>Билдеры: <code>.fg(color)</code>, <code>.bg(color)</code>, <code>.bold()</code>,
    <code>.align(Align)</code>. Текст обрезается по ширине области.</p>

    <h2>Menu — меню выбора</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">let mut</span> menu = Menu::new(<span class="st">"Главное меню"</span>)
    .items([<span class="st">"Новая игра"</span>, <span class="st">"Управление"</span>, <span class="st">"Выход"</span>])
    .hint(<span class="st">"↑↓ — выбор   Enter — ок   Esc — выход"</span>);

<span class="kw">match</span> menu.handle_input(read_key()) {
    MenuResult::Selected(<span class="nu">0</span>) => { <span class="cm">/* новая игра */</span> }
    MenuResult::Cancelled => { <span class="cm">/* Esc */</span> }
    MenuResult::None => {}
}</code></pre>
    </div>
    <p>Управление: <code>↑↓</code> (kj) — пункты, <code>Enter</code>/пробел — выбор,
    <code>1</code>…<code>9</code> — быстрый выбор, <code>Esc</code>/<code>q</code> — отмена.
    Неактивные пункты (<code>item_disabled</code>) пропускаются навигацией.</p>

    <h2>Dialog — модальное окно</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code><span class="kw">let mut</span> dlg = Dialog::new(<span class="st">"Вопрос"</span>)
    .line(<span class="st">"Сразиться с костяным стражем?"</span>)
    .button(<span class="st">"Да"</span>)
    .button(<span class="st">"Нет"</span>);

<span class="kw">match</span> dlg.handle_input(input) {
    DialogResult::Button(<span class="nu">0</span>) => { <span class="cm">/* «Да» */</span> }
    DialogResult::Button(<span class="nu">1</span>) => { <span class="cm">/* «Нет» */</span> }
    DialogResult::Cancelled => { <span class="cm">/* Esc */</span> }
    DialogResult::None => {}
}</code></pre>
    </div>

    <h2>ProgressBar — полоса прогресса</h2>
    <p>Рисует <code>[██████░░░░] 6/10</code> в стиле ретро-RPG.</p>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code>ProgressBar::new(hp, max_hp)
    .fg(palette::MOSS)           <span class="cm">// заполненная часть</span>
    .empty_fg(palette::STONE)    <span class="cm">// пустая часть</span>
    .bg(palette::NIGHT)          <span class="cm">// фон</span>
    .show_numbers(<span class="kw">true</span>)          <span class="cm">// числа справа</span>
    .render(&amp;<span class="kw">mut</span> buf, Rect::new(<span class="nu">1</span>, <span class="nu">0</span>, <span class="nu">22</span>, <span class="nu">1</span>));</code></pre>
    </div>

    <h2>KeyHints — подсказки клавиш</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><code>KeyHints::new()
    .add(<span class="st">"↑↓←→"</span>, <span class="st">"ход"</span>)
    .add(<span class="st">"."</span>, <span class="st">"ждать"</span>)
    .add(<span class="st">"Esc"</span>, <span class="st">"пауза"</span>)
    .render(&amp;<span class="kw">mut</span> buf, Rect::new(<span class="nu">1</span>, <span class="nu">23</span>, <span class="nu">60</span>, <span class="nu">1</span>));</code></pre>
    </div>

    <h2>Как это уже используется</h2>
    <p>Встроенное приложение движка (<code>rl_engine::run</code>) целиком собрано на
    <code>ui</code>:</p>
    <div class="table-wrap"><table>
      <tr><th>Экран</th><th>Виджеты</th></tr>
      <tr><td>Главное меню</td><td>Menu + рамка + лейблы-баннер</td></tr>
      <tr><td>Партия</td><td>ProgressBar (HP и цель), Label, журнал, KeyHints</td></tr>
      <tr><td>Пауза (Esc)</td><td>Menu поверх кадра партии</td></tr>
      <tr><td>Справка</td><td>Dialog со строками управления</td></tr>
      <tr><td>Победа / поражение</td><td>Dialog с кнопками «Сыграть ещё» / «В меню»</td></tr>
    </table></div>

    <div class="callout moss">
      <div class="callout-icon">💡</div>
      <p><strong>Советы мастерской:</strong> центрируйте через <code>Rect::centered</code>;
      прокрутка меню уже встроена; любой виджет рисуется в <code>ScreenBuffer</code> и
      проверяется без терминала.</p>
    </div>

    <p>
      <a class="btn" href="#/first-project-guide">🗺 Первый квест</a>
      <a class="btn secondary" href="#/architecture">🏰 Чердаки башни</a>
    </p>
  `
},

/* ─────────────────────────── АРХИТЕКТУРА ─────────────────────────── */
{
  id: "architecture",
  icon: "🏰",
  title: "Чердаки башни — архитектура",
  subtitle: "слои движка, пайплайн rlc, формат .rlpack, FOV",
  html: `
    <div class="page-header">
      <h1 class="page-title">🏰 Чердаки башни</h1>
      <p class="page-subtitle">что под капотом движка</p>
    </div>

    <h2>Карта проекта</h2>
    <div class="code-block">
      <div class="code-head"><span>структура</span></div>
      <pre>rl-engine/
├── Cargo.toml                 <span class="cm"># пакет rl-engine: lib + bin rlc</span>
├── README.md                  <span class="cm"># главная страница летописи</span>
├── web/                       <span class="cm"># эта документация (HTML/CSS/JS)</span>
├── examples/
│   ├── tiny_dungeon.rgl       <span class="cm"># простой пример игры</span>
│   ├── script_demo.rgl        <span class="cm"># пример игры со скриптом</span>
│   ├── script_demo.lua        <span class="cm"># Lua-логика для примера</span>
│   ├── ashen_crypt.rgl        <span class="cm"># сложное демо: темы, поверхности, события</span>
│   └── ashen_crypt.lua        <span class="cm"># Lua-логика демо (все 12 событий)</span>
├── src/
│   ├── lib.rs                 <span class="cm"># публичный API и реэкспорты</span>
│   ├── tile.rs                <span class="cm"># TileDef, Color, Surface, имена цветов</span>
│   ├── map.rs                 <span class="cm"># GameMap (сетка тайлов)</span>
│   ├── entity.rs              <span class="cm"># Entity, Ai</span>
│   ├── fov.rs                 <span class="cm"># обзор (Брезенхэм, line-of-sight)</span>
│   ├── term.rs                <span class="cm"># рендер (ANSI truecolor) и ввод</span>
│   ├── pack.rs                <span class="cm"># бинарный формат .rlpack</span>
│   ├── ui/                    <span class="cm"># layout, frame, theme, widgets/, tests</span>
│   ├── game/                  <span class="cm"># state, app, screen, sim, tests</span>
│   ├── script/                <span class="cm"># types, vm (песочница), tests</span>
│   ├── sound/                 <span class="cm"># presets, player, synth, tests</span>
│   ├── rlc/                   <span class="cm"># parser, codegen, build, scaffold, CLI</span>
│   └── bin/
│       └── rlc.rs             <span class="cm"># точка входа компилятора</span>
└── tests/
    └── integration.rs         <span class="cm"># сквозной тест на примере игры</span></pre>
    </div>
    <p>💡 Крупные разделы движка — папки с модулями (<code>ui/</code>, <code>game/</code>,
    <code>script/</code>, <code>sound/</code>): каждый файл отвечает за одну задачу, а
    <code>mod.rs</code> реэкспортирует публичные имена, поэтому публичный API не зависит
    от внутренней раскладки.</p>

    <h2>Слои движка</h2>
    <div class="table-wrap"><table>
      <tr><th>Слой</th><th>Модули</th><th>Ответственность</th></tr>
      <tr><td>Данные мира</td><td>tile, map, entity</td><td>что такое тайл, карта и сущность</td></tr>
      <tr><td>Правила</td><td>fov, game</td><td>обзор, ходы, бой, победа/поражение</td></tr>
      <tr><td>Скриптинг</td><td>script</td><td>Lua 5.4 VM: события, world-API, команды от скрипта</td></tr>
      <tr><td>Представление</td><td>term, ui</td><td>буфер экрана, ANSI-рендер, ввод, виджеты</td></tr>
      <tr><td>Звук</td><td>sound</td><td>процедурные 8-bit эффекты (WAV-синтез + системный плеер)</td></tr>
      <tr><td>Хранилище</td><td>pack</td><td>бинарная сериализация GameDef</td></tr>
      <tr><td>Тулчейн</td><td>rlc</td><td>.rgl → .rlpack → нативный бинарник</td></tr>
    </table></div>
    <p>Ключевое разделение: <strong>Game (логика) не знает о терминале</strong>. Он умеет
    только <code>step(Input)</code> и <code>build_screen()</code>. Всё, что касается raw-режима
    и клавиш, живёт в <code>term</code> и в обёртке <code>run</code>. Звук устроен аналогично:
    <code>Game</code> лишь складывает события шага в очередь (<code>drain_sfx</code>),
    а проигрыванием занимается экранный слой через <code>sound::play</code>.</p>

    <h2>Пайплайн rlc build</h2>
    <div class="code-block">
      <div class="code-head"><span>пайплайн</span></div>
      <pre>game.rgl ──► parser ──► GameDef ──► pack ──► game.rlpack
                                              │
                                              ▼
                                    codegen: временный крейт
                                    (Cargo.toml + main.rs + include_bytes!)
                                              │
                                              ▼
                                    cargo build --release
                                              │
                                              ▼
                                    OUT (бинарник) + OUT.rlpack (копия)</pre>
    </div>
    <ol>
      <li><strong>Парсинг</strong> (<code>rlc/parser.rs</code>): построчные директивы → GameDef.</li>
      <li><strong>Упаковка</strong> (<code>pack.rs</code>): GameDef → байты .rlpack.</li>
      <li><strong>Генерация кода</strong> (<code>rlc/codegen.rs</code>): крейт с
          <code>include_bytes!("../game.rlpack")</code> и вызовом <code>run_from_pack</code>.</li>
      <li><strong>Сборка</strong> (<code>rlc/build.rs</code>): <code>cargo build --release</code>,
          затем бинарник копируется в <code>-o OUT</code>.</li>
    </ol>
    <p>Временный крейт живёт в <code>temp_dir/rlc_build_&lt;slug&gt;</code> и пересоздаётся
    перед каждой сборкой.</p>

    <h2>Формат .rlpack</h2>
    <p>Компактное двоичное представление <code>GameDef</code> (без кода). Все целые —
    little-endian.</p>
    <div class="code-block">
      <div class="code-head"><span>раскладка</span></div>
      <pre>magic   "RLPK"            4 байта (сигнатура)
version u16               версия формата (3)
name    u16 длина + utf8  название игры
width   u16, height u16   размер карты
vision  i16               радиус обзора
victory u8                0 = collect, 1 = kill
tiles   u16 количество, затем по каждому:
           symbol u32, r u8, g u8, b u8, flags u8, name u16+utf8
map     height*width значений u16 (id тайлов, row-major)
entities u16 количество, затем по каждой:
           tile u16, x i16, y i16, hp i32, max_hp i32,
           attack i16, defense i16, flags u8, name u16+utf8
player  u16               id сущности-игрока
intro   u16 количество, затем строки u16+utf8
script  u8 присутствие (0/1); при 1: u32 длина + utf8 исходника Lua (v2)
theme   u16 длина + utf8 имя цветовой темы (v3)</pre>
    </div>
    <p>Флаги тайла: бит 0 = <code>walkable</code>, бит 1 = <code>transparent</code>,
    биты 2–3 = поверхность (<code>Surface</code>, v3).
    Флаги сущности: бит 0 = <code>player</code>, бит 1 = <code>item</code>, бит 2 = <code>hostile</code>.</p>
    <p>Читатель принимает версии 1–3: пакеты v1 (без скрипта и темы) по-прежнему
    открываются, у них <code>script = None</code>, тема — <code>night</code>,
    поверхность — «камень».</p>

    <div class="callout blood">
      <div class="callout-icon">⚠️</div>
      <p><strong>Важно:</strong> при изменении формата увеличивайте <code>VERSION</code>
      в <code>src/pack.rs</code> — старые бинарники перестанут читаться новыми играми.</p>
    </div>

    <h2>Обзор (FOV)</h2>
    <p><code>fov::compute_visible(map, tiles, cx, cy, radius)</code>:</p>
    <ol>
      <li>перебирает все клетки в квадрате радиуса;</li>
      <li>отбрасывает клетки дальше <code>radius</code> по окружности (<code>dx² + dy² ≤ r²</code>);</li>
      <li>для каждой оставшейся проверяет прямую видимость алгоритмом Брезенхэма:
          все <strong>строго промежуточные</strong> клетки должны быть прозрачными.</li>
    </ol>
    <p>Сама целевая клетка может быть непрозрачной — стена видна, но всё за ней скрыто.
    Game хранит два множества: <code>visible</code> (видно сейчас) и <code>explored</code>
    (помнится приглушённо через <code>Color::dim(0.4)</code>).</p>

    <h2>Рендер: двойная буферизация</h2>
    <div class="code-block">
      <div class="code-head"><span>рендер</span></div>
      <pre>Game::build_screen() ──► ScreenBuffer ──► buffer_to_ansi() ──► stdout</pre>
    </div>
    <ul>
      <li><code>ScreenBuffer</code> — сетка <code>Cell { ch, fg, bg, bold }</code>;</li>
      <li><code>buffer_to_ansi</code> пишет ANSI truecolor-коды вручную:
          <code>\\x1b[38;2;r;g;bm</code> (символ), <code>\\x1b[48;2;r;g;bm</code> (фон),
          bold и сбросы;</li>
      <li><code>Terminal</code> переводит терминал в raw-режим и на альтернативный экран,
          восстанавливая всё при выходе (в том числе при панике — через Drop).</li>
    </ul>
    <p>Поскольку <code>build_screen</code> и <code>buffer_to_ansi</code> не требуют TTY,
    рендер полностью покрыт headless-тестами.</p>

    <h2>Экранная машина игрового цикла</h2>
    <p><code>run()</code> — конечный автомат из пяти экранов:</p>
    <div class="code-block">
      <div class="code-head"><span>машина состояний</span></div>
      <pre>MainMenu ──► Playing ──► GameOver
   ▲            │  ▲          │
   │            ▼  │          │
   └──────── Paused ◄── Esc   └── «В меню» / «Сыграть ещё»
   ▲            │
   └── Help ◄───┘ (Управление)</pre>
    </div>
    <div class="table-wrap"><table>
      <tr><th>Состояние</th><th>Что происходит</th></tr>
      <tr><td>MainMenu</td><td>Menu: новая игра / управление / выход</td></tr>
      <tr><td>Playing</td><td>Game::step; Esc/q → пауза; итог → GameOver</td></tr>
      <tr><td>Paused</td><td>Menu поверх кадра: продолжить / заново / управление / выход</td></tr>
      <tr><td>Help</td><td>Dialog со справкой; возврат в исходный экран</td></tr>
      <tr><td>GameOver</td><td>Dialog: сыграть ещё / в меню</td></tr>
    </table></div>
    <p>Переходы описаны функцией <code>advance(game, original, screen, input)</code> —
    она чистая (без ввода-вывода), поэтому вся навигация тестируется headless.</p>

    <h2>Скриптинг: как Lua живёт внутри</h2>
    <div class="code-block">
      <div class="code-head"><span>поток скрипта</span></div>
      <pre>Game::step ──► событие (on_move / on_pickup / on_attack / …)
                   │
                   ▼
        Game::fire_script(event, args)
                   │  строит WorldSnapshot ──► таблица world в Lua
                   ▼
        Script::fire ──► Lua-обработчик (pcall-семантика)
                   │        │
                   │        └── world.say/spawn/set_hp… ──► очередь Command
                   ▼
        Game::apply_script_command ──► состояние игры, журнал, звуки</pre>
    </div>
    <ul>
      <li><strong>Командный паттерн.</strong> Скрипт не мутирует <code>Game</code>
          напрямую: API-функции кладут <code>Command</code> в очередь, а движок применяет
          их <strong>после</strong> возврата обработчика — «половинных» изменений не бывает;</li>
      <li><strong>Одна VM на партию.</strong> <code>Script</code> держит <code>mlua::Lua</code>;
          таблица <code>world</code> пересобирается на каждое событие;</li>
      <li><strong>Безопасность.</strong> Хук по инструкциям VM (10 млн на обработчик)
          прерывает бесконечные циклы; лимит памяти Lua — 16 МиБ; ошибки обработчиков
          уходят в игровой журнал, а не в панику.</li>
    </ul>
    <p>Подробности API — в <a href="#/scripting">🔮 Книге заклинаний</a>.</p>

    <h2>Точки роста</h2>
    <p>Минимальный движок намеренно простой. Часть идей уже воплощена (темы
    интерфейса, поверхности и звуки шага, скриптовые события, песочница), куда
    расширять дальше:</p>
    <ul>
      <li><strong>Генерация уровней</strong> — процедурные комнаты/коридоры прямо в .rgl
          (директива <code>dungeon</code> с семенем);</li>
      <li><strong>Новые типы сущностей и AI</strong> — стрелки (дальняя атака), лечение,
          нейтральные NPC, торговля;</li>
      <li><strong>Инвентарь и экипировка</strong> — слоты, использование предметов с клавиш;</li>
      <li><strong>Несколько этажей</strong> — лестницы <code>&gt;</code> / <code>&lt;</code>
          и переходы между картами;</li>
      <li><strong>Свет</strong> — источники света и динамическое освещение (темы интерфейса
          уже есть; речь про свет в самой карте);</li>
      <li><strong>Фоновая музыка</strong> — процедурный музыкальный слой поверх эффектов
          (громкость музыки уже отделена от громкости эффектов);</li>
      <li><strong>Сохранения</strong> — сериализация <code>Game</code> (текущий
          <code>.rlpack</code> уже почти подходит).</li>
    </ul>

    <p>
      <a class="btn" href="#/first-project-guide">🗺 Первый квест</a>
      <a class="btn secondary" href="#/scripting">🔮 Книга заклинаний</a>
    </p>
  `
},

/* ─────────────────────────── ГАЙД ПЕРВОГО ПРОЕКТА ─────────────────────────── */
{
  id: "first-project-guide",
  icon: "🗺",
  title: "Первый квест — гайд первого проекта",
  subtitle: "своя игра с нуля + все возможности движка",
  html: `
    <div class="page-header">
      <h1 class="page-title">🗺 Первый квест</h1>
      <p class="page-subtitle">соберём «Crypt of the Bone King» и разберём все возможности движка</p>
    </div>

    <div class="callout gold">
      <div class="callout-icon">⚔️</div>
      <p><strong>Цель квеста.</strong> Мы построим игру «Crypt of the Bone King»:
      герой спускается в склеп, сражается с костяными стражами и должен
      <strong>повергнуть всех врагов</strong>, чтобы победить. Квест займёт одну
      чашку чая — примерно 15–20 минут.</p>
    </div>

    <h2>Шаг 0. Снаряжение</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre><code>cargo build --release</code></pre>
    </div>
    <p>Должны появиться <code>target/release/rl-engine</code> и <code>target/release/rlc</code>.</p>

    <h2>Шаг 1. Свиток игры</h2>
    <p>Создайте файл <code>my_game.rgl</code>. Начнём со «скелета»:</p>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span></div>
      <pre><span class="cm"># my_game.rgl — моя первая игра на rl-engine</span></pre>
    </div>

    <h2>Шаг 2. Объявляем мир</h2>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span><button class="code-copy">копировать</button></div>
      <pre>game <span class="st">"Crypt of the Bone King"</span>
size <span class="nu">30 12</span>
vision <span class="nu">5</span>
victory kill</pre>
    </div>
    <div class="table-wrap"><table>
      <tr><th>Директива</th><th>Что делает</th><th>Почему так</th></tr>
      <tr><td><code>game</code></td><td>название игры</td><td>заголовок + имя бинарника (латиницей)</td></tr>
      <tr><td><code>size 30 12</code></td><td>карта 30×12 клеток</td><td>компактно, но есть где развернуться</td></tr>
      <tr><td><code>vision 5</code></td><td>радиус обзора 5</td><td>видно несколько комнат, но не всё</td></tr>
      <tr><td><code>victory kill</code></td><td>победа = убить всех врагов</td><td>в отличие от collect (собрать предметы)</td></tr>
    </table></div>
    <div class="callout">
      <div class="callout-icon">💡</div>
      <p><strong>Имя бинарника.</strong> <code>rlc</code> превращает название в slug:
      <code>"Crypt of the Bone King"</code> → <code>crypt_of_the_bone_king</code>.
      На кириллице slug станет пустым — задавайте имя через <code>-o</code>.</p>
    </div>

    <h2>Шаг 3. Стартовый журнал</h2>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span></div>
      <pre>msg <span class="st">"Ты входишь в склеп Костяного Короля."</span>
msg <span class="st">"Повергни всех костяных стражей, чтобы победить."</span></pre>
    </div>

    <h2>Шаг 4. Ковём тайлы</h2>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span><button class="code-copy">копировать</button></div>
      <pre>tile floor  .  gray       walk see
tile wall   #  dark_gray  solid opaque
tile hero   @  yellow     walk see
tile skeleton g red        walk see
tile soul   $  cyan       walk see</pre>
    </div>
    <p>У стен <code>solid opaque</code>, у пола <code>walk see</code>: игрок ходит по полу
    и видит за стенами только сами стены. Попробуйте убрать <code>opaque</code> — обзор
    «просветит» насквозь (полезный эксперимент!).</p>

    <h2>Шаг 5. Чертим карту</h2>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span><button class="code-copy">копировать</button></div>
      <pre>map {
<span class="st">"##############################"</span>
<span class="st">"#..............g.............#"</span>
<span class="st">"#..@................g.....$..#"</span>
<span class="st">"#.........##########.........#"</span>
<span class="st">"#....#....#........#....#....#"</span>
<span class="st">"#....#....#...g....#....#....#"</span>
<span class="st">"#....#....#........#....#....#"</span>
<span class="st">"#....#....####..####....#....#"</span>
<span class="st">"#............g..........$....#"</span>
<span class="st">"#...................g........#"</span>
<span class="st">"#............................#"</span>
<span class="st">"##############################"</span>
}</pre>
    </div>
    <ul>
      <li><strong>Символ = тайл.</strong> <code>#</code> → стена, <code>.</code> → пол,
          <code>@</code> → герой, <code>g</code> → страж, <code>$</code> → душа.</li>
      <li>строки короче <code>size</code> добиваются полом, длиннее — обрезаются;</li>
      <li>координаты <code>(0, 0)</code> — левый верхний угол.</li>
    </ul>

    <h2>Шаг 6. Расставляем сущности</h2>
    <div class="code-block">
      <div class="code-head"><span>my_game.rgl</span><button class="code-copy">копировать</button></div>
      <pre>entity hero     Hero     3 2   hp <span class="nu">14</span> atk <span class="nu">4</span> def <span class="nu">1</span> player
entity skeleton Skeleton <span class="nu">15 1</span>  hp <span class="nu">4</span>  atk <span class="nu">2</span> def <span class="nu">0</span> hostile
entity skeleton Skeleton <span class="nu">20 2</span>  hp <span class="nu">4</span>  atk <span class="nu">2</span> def <span class="nu">0</span> hostile
entity skeleton Skeleton <span class="nu">14 5</span>  hp <span class="nu">4</span>  atk <span class="nu">2</span> def <span class="nu">0</span> hostile
entity skeleton Skeleton <span class="nu">13 8</span>  hp <span class="nu">4</span>  atk <span class="nu">2</span> def <span class="nu">0</span> hostile
entity skeleton Skeleton <span class="nu">20 9</span>  hp <span class="nu">4</span>  atk <span class="nu">2</span> def <span class="nu">0</span> hostile
entity soul     Soul     <span class="nu">26 2</span>  item
entity soul     Soul     <span class="nu">24 8</span>  item</pre>
    </div>

    <h3>Баланс боя в цифрах</h3>
    <p>Формула урона: <code>attack − defense</code>, но <strong>не меньше 1</strong>.</p>
    <ul>
      <li>Герой: <code>hp 14, atk 4, def 1</code>.</li>
      <li>Страж: <code>hp 4, atk 2, def 0</code>.</li>
      <li>Герой бьёт стража на <code>4 − 0 = 4</code> → страж умирает с одного удара.</li>
      <li>Страж бьёт героя на <code>2 − 1 = 1</code> → каждый удар снимает 1 HP.</li>
    </ul>
    <p>Так игрок побеждает, но под конец боя теряет часть здоровья — честно и наглядно.</p>

    <h2>Шаг 7. Проверяем свиток</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre>./target/release/rlc check my_game.rgl
<span class="cm"># ok: 'Crypt of the Bone King' — 30x12, 5 tiles, 8 entities, victory=KillAllHostiles, script=none</span></pre>
    </div>

    <h2>Шаг 8. Испытываем партию</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre>./target/release/rlc run my_game.rgl</pre>
    </div>
    <ul>
      <li><strong>Карта</strong> — сверху; исследованные, но не видимые клетки приглушены.</li>
      <li><strong>HUD внизу</strong> — полоса здоровья (краснеет на низком HP), полоса
          прогресса цели, две строки журнала, подсказки клавиш.</li>
      <li><strong>Управление</strong>: стрелки или hjkl — движение; толчок в стража = атака;
          <code>.</code> или <code>5</code> — пропуск хода; <code>Esc</code>/<code>q</code> — пауза.</li>
      <li><strong>Пауза</strong> — меню: Продолжить / Начать заново / Управление / Выход в меню.</li>
      <li><strong>Победа</strong> — диалог «Победа!» с кнопками «Сыграть ещё» / «В меню».</li>
    </ul>

    <h2>Шаг 9. Куём нативный бинарник</h2>
    <div class="code-block">
      <div class="code-head"><span>bash</span><button class="code-copy">копировать</button></div>
      <pre>./target/release/rlc build my_game.rgl -o crypt_of_the_bone_king
./crypt_of_the_bone_king</pre>
    </div>
    <p>Бинарник <strong>самодостаточен</strong>: ресурсы вшиты внутрь через
    <code>include_bytes!</code>. Что происходит под капотом — в
    <a href="#/architecture">Чердаках башни</a>.</p>

    <h2>Шаг 10. Все возможности движка — чек-лист</h2>
    <div class="table-wrap"><table>
      <tr><th>Возможность</th><th>Где</th><th>Статус</th></tr>
      <tr><td>Описание мира .rgl</td><td>game, size, vision, victory</td><td><span class="badge">шаг 2</span></td></tr>
      <tr><td>Стартовый журнал</td><td>msg</td><td><span class="badge">шаг 3</span></td></tr>
      <tr><td>Тайлы: символ, цвет, проходимость</td><td>tile</td><td><span class="badge">шаг 4</span></td></tr>
      <tr><td>ASCII-карта</td><td>map</td><td><span class="badge">шаг 5</span></td></tr>
      <tr><td>Сущности: игрок, враги, предметы</td><td>entity</td><td><span class="badge">шаг 6</span></td></tr>
      <tr><td>Условие победы collect / kill</td><td>victory</td><td><span class="badge">шаг 2</span></td></tr>
      <tr><td>Обзор (FOV) с приглушением</td><td>fov, Game</td><td><span class="badge">шаг 8</span></td></tr>
      <tr><td>Бой: bump-to-attack, урон atk − def</td><td>Game::step, Entity</td><td><span class="badge">шаг 6</span></td></tr>
      <tr><td>AI врагов: обход стен по пути к игроку</td><td>Ai::Hostile</td><td><span class="badge">шаг 8</span></td></tr>
      <tr><td>Подбор предметов</td><td>is_item</td><td><span class="badge">шаг 6</span></td></tr>
      <tr><td>HUD: полосы, журнал, подсказки</td><td>ui::ProgressBar, KeyHints</td><td><span class="badge">шаг 8</span></td></tr>
      <tr><td>Меню, пауза, справка, диалоги</td><td>ui::Menu, ui::Dialog</td><td><span class="badge">шаг 8</span></td></tr>
      <tr><td>Компиляция в нативный бинарник</td><td>rlc build</td><td><span class="badge">шаг 9</span></td></tr>
      <tr><td>Headless-симуляция</td><td>Game, build_screen</td><td><span class="badge mana">шаг 12</span></td></tr>
      <tr><td>Свой интерфейс на Rust-API</td><td>rl_engine::ui</td><td><span class="badge mana">шаг 11</span></td></tr>
      <tr><td>Скрипты игровой логики на Lua</td><td>script, события on_*</td><td><a href="#/scripting">🔮 Книга заклинаний</a></td></tr>
    </table></div>

    <h2>Шаг 11. Свой интерфейс через Rust-API</h2>
    <p>Движок можно использовать и как библиотеку. Мини-пример — экран «Таверна»
    с меню и полосой золота:</p>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><span class="kw">let mut</span> menu = Menu::new(<span class="st">"Таверна"</span>)
    .items([<span class="st">"Выпить (5 золота)"</span>, <span class="st">"Посмотреть работу"</span>, <span class="st">"Уйти"</span>]);

<span class="kw">let mut</span> gold = <span class="nu">12</span>;
<span class="kw">let mut</span> buf = ScreenBuffer::new(<span class="nu">64</span>, <span class="nu">20</span>);

<span class="kw">loop</span> {
    render_tavern(&amp;<span class="kw">mut</span> buf, &amp;menu, gold, <span class="nu">20</span>);
    <span class="kw">match</span> menu.handle_input(rl_engine::term::read_key()) {
        MenuResult::Selected(<span class="nu">0</span>) <span class="kw">if</span> gold &gt;= <span class="nu">5</span> =&gt; { gold -= <span class="nu">5</span>; }
        MenuResult::Selected(_) | MenuResult::Cancelled =&gt; <span class="kw">break</span>,
        MenuResult::None =&gt; {}
    }
}</pre>
    </div>
    <p>Полный справочник виджетов — в <a href="#/ui-toolkit">Мастерской интерфейсов</a>.</p>

    <h2>Шаг 12. Headless-тест своей игры</h2>
    <div class="code-block">
      <div class="code-head"><span>rust</span><button class="code-copy">копировать</button></div>
      <pre><span class="kw">let</span> src = std::fs::read_to_string(<span class="st">"my_game.rgl"</span>).unwrap();
<span class="kw">let</span> def = parser::parse(&amp;src).expect(<span class="st">"parse"</span>);
<span class="kw">let mut</span> game = Game::new(def);

<span class="kw">for</span> _ <span class="kw">in</span> <span class="nu">0..500</span> {
    <span class="kw">if</span> game.over { <span class="kw">break</span>; }
    game.step(Input::Right); <span class="cm">// или детерминированное блуждание</span>
    <span class="kw">let</span> p = game.player();
    <span class="kw">assert!</span>(p.x &gt;= <span class="nu">0</span> &amp;&amp; p.y &gt;= <span class="nu">0</span>); <span class="cm">// инвариант: игрок в границах</span>
}</pre>
    </div>

    <h2>Шаг 13. Куда расширять</h2>
    <ul>
      <li><strong>Новые механики</strong> — лечебные предметы, ловушки, ключи и двери;</li>
      <li><strong>Свой AI</strong> — стрелки, нейтральные NPC, торговцы;</li>
      <li><strong>Генерация уровней</strong> — процедурные комнаты вместо ручной карты;</li>
      <li><strong>Свой интерфейс</strong> — инвентарь, экран характеристик, магазин;</li>
      <li><strong>Сохранения</strong> — сериализация текущего состояния партии.</li>
    </ul>

    <div class="callout moss">
      <div class="callout-icon">🏆</div>
      <p><strong>Награда:</strong> собственная игра на .rgl, нативный бинарник с вшитыми
      ресурсами, интерфейс из готовых ретро-RPG виджетов и headless-тест. Путь героя
      только начинается. ⚔️</p>
    </div>

    <p>
      <a class="btn" href="#/rgl-language">📜 Кодекс подземелий</a>
      <a class="btn secondary" href="#/ui-toolkit">🛠 Мастерская интерфейсов</a>
    </p>
  `
},

/* ─────────────────────────── ЛЕТОПИСЬ ОБНОВЛЕНИЙ ─────────────────────────── */
{
  id: "changelog",
  icon: "🕯",
  title: "Летопись обновлений",
  subtitle: "журнал изменений движка и документации",
  html: `
    <div class="page-header">
      <h1 class="page-title">🕯 Летопись обновлений</h1>
      <p class="page-subtitle">новые записи добавляются сверху по ходу разработки</p>
    </div>

    <h2>v0.3 — «Лаунчер» <span class="badge gold">текущая</span></h2>
    <h3>Движок</h3>
    <ul>
      <li><strong>Основной лаунчер <code>rl-launcher</code>.</strong> Новый
          бинарник — единая точка входа для работы с движком: определяет
          операционную систему, проверяет зависимости
          (<code>cargo</code>/<code>rustc</code>/<code>git</code> и собранный
          <code>rlc</code>), задаёт вопросы и узнаёт куда установить, сверяет
          локальный и удалённый HEAD репозитория (есть ли новая версия), ставит,
          обновляет и запускает игры. Подкоманды <code>check</code> /
          <code>install</code> / <code>update</code> / <code>run</code> плюс
          интерактивное меню без аргументов.</li>
      <li><strong>Готовые бинарники для Windows.</strong> В репозитории лежат
          собранные <code>bin/windows/rl-launcher.exe</code> и
          <code>bin/windows/rlc.exe</code> (x86_64, PE32+) — пользователь на
          Windows скачивает их и запускает без сборки: команды <code>check</code> /
          <code>run</code> / установка готовых игр не требуют Rust-тулчейна.</li>
      <li><strong>Умный AI врагов.</strong> Враги с <code>Ai::Hostile</code>
          больше не застревают за стеной: каждый ход строится поле расстояний от
          игрока (поиск в ширину по проходимым клеткам), и монстр шагает к
          игроку <strong>в обход стен</strong>. Раньше был один «жадный» шаг, и
          упершись в стену монстр ждал, пока игрок сам придёт. Запасной вариант
          (когда обход не найден) тоже научился пробовать вторую ось. На одну
          клетку монстры по-прежнему не стекаются.</li>
    </ul>
    <h3>Документация</h3>
    <ul>
      <li><a href="#/architecture">Чердаки башни</a>: модуль <code>launcher/</code>
          и бинарник <code>rl-launcher</code> в карте проекта.</li>
      <li>Веб-документация (<code>web/</code>): баннер и Летопись — версия v0.3.</li>
    </ul>

    <h2>v0.2 — «Разминка»</h2>
    <h3>Движок</h3>
    <ul>
      <li><strong>Поверхности тайлов.</strong> У каждого тайла есть поверхность:
          <code>stone</code> (камень), <code>soft</code> (мох, песок, трава),
          <code>wet</code> (вода, лава) — флаги в директиве <code>tile</code>.
          Звук шага зависит от поверхности: <code>Step</code>, <code>StepSoft</code>,
          <code>StepWet</code>.</li>
      <li><strong>Цветовые темы интерфейса.</strong> Директива
          <code>theme &lt;night|day|inferno&gt;</code>: палитра фона, золота и камня
          для игрового экрана, меню и диалогов. Пресеты: <code>night</code>
          (по умолчанию), <code>day</code> (светлый пергамент), <code>inferno</code>
          (тёмно-багровая).</li>
      <li><strong>Формат .rlpack v3.</strong> Имя цветовой темы дописывается в конец
          контейнера; поверхность тайла упакована в биты 2–3 флагов тайла. Читатель
          принимает версии 1–3: старые пакеты открываются как раньше (тема
          <code>night</code>, поверхность «камень»).</li>
      <li><strong>Новые события скрипта.</strong> <code>on_enter_tile</code> (игрок
          вступил на клетку), <code>on_key</code> (нажата любая клавиша — до остальной
          обработки), <code>on_wait</code> (игрок пропустил ход),
          <code>on_despawn</code> (сущность убрана скриптом). Всего событий — 12.</li>
      <li><strong>Песочница скриптов.</strong> VM обнуляет глобальные имена
          <code>io</code>, <code>os</code>, <code>debug</code>, <code>require</code>,
          <code>load</code>, <code>loadstring</code>, <code>dofile</code> — у скрипта
          нет доступа к файловой системе и процессу.</li>
      <li><strong>Звук.</strong> Новые эффекты: <code>step_soft</code>,
          <code>step_wet</code>, <code>wait</code>, <code>spell</code>. Громкости
          эффектов и музыки разделены: <code>sound::volume</code>/<code>set_volume</code>
          и <code>sound::music_volume</code>/<code>set_music_volume</code>; в партии
          клавиши <code>-</code>/<code>+</code> меняют громкость эффектов,
          <code>M</code> — вкл/выкл звука.</li>
      <li><strong><code>rlc new &lt;имя&gt; [папка]</code></strong> — скаффолд нового
          проекта: <code>.rgl</code> с миром, стартовый Lua-скрипт и README.</li>
      <li><strong>Справка с прокруткой.</strong> Диалог «Управление» прокручивается
          стрелками ↑↓ (текст справки больше не обрезается на маленьких экранах).</li>
      <li><strong>Headless-симуляция.</strong> <code>game::simulate(def, bot,
          max_turns)</code> прогоняет партию без терминала и возвращает
          <code>SimReport</code> (ходы, исход, хвост журнала) — песочница для тестов
          и балансировки.</li>
      <li><strong>Рефакторинг.</strong> <code>game.rs</code>, <code>ui.rs</code>,
          <code>script.rs</code>, <code>sound.rs</code> разбиты на модули по папкам
          (<code>game/</code>, <code>ui/</code>, <code>script/</code>,
          <code>sound/</code>): крупнейший файл движка уменьшился с 1806 до ~740
          строк. Публичный API не изменился — реэкспорты в <code>mod.rs</code>;
          документация rustdoc собирается без варнингов.</li>
      <li>Пример: <code>examples/ashen_crypt.rgl</code> +
          <code>examples/ashen_crypt.lua</code> — «Пепельный Склеп»: демо всех
          возможностей волны (тема inferno, три зоны поверхностей, все 12 событий
          скрипта, весь API мира).</li>
    </ul>
    <h3>Документация</h3>
    <ul>
      <li><a href="#/rgl-language">Кодекс подземелий</a>: директива <code>theme</code>,
          флаги поверхностей в <code>tile</code>.</li>
      <li><a href="#/scripting">Книга заклинаний</a>: новые события, имена клавиш
          <code>on_key</code>, звуки <code>step_soft</code>/<code>step_wet</code>/
          <code>wait</code>/<code>spell</code>, песочница.</li>
      <li><a href="#/architecture">Чердаки башни</a>: карта проекта после
          рефакторинга, формат <code>.rlpack</code> v3.</li>
      <li><a href="#/runtime-api">Гримуар рантайма</a>: <code>Surface</code>,
          <code>Theme</code>, громкости звука, <code>EventArgs</code>,
          <code>simulate</code>.</li>
      <li>Веб-документация (<code>web/</code>): обновлены главная, Кодекс, Книга
          заклинаний, Чердаки, Гримуар и Летопись.</li>
    </ul>

    <h2>v0.1.5 — «Книга заклинаний»</h2>
    <h3>Движок</h3>
    <ul>
      <li><strong>Система скриптинга на Lua.</strong> Новый модуль <strong>script</strong>:
          игровая логика описывается отдельным <code>.lua</code>-файлом и подключается
          директивой <code>script "file.lua"</code>. Скрипт исполняется во
          <strong>встроенной VM Lua 5.4</strong> (крейт <code>mlua</code>, vendored) —
          установленный Lua не нужен, бинарник остаётся самодостаточным.</li>
      <li><strong>События.</strong> Движок порождает <code>on_start</code>,
          <code>on_turn</code>, <code>on_move</code>, <code>on_pickup</code>,
          <code>on_attack</code>, <code>on_kill</code>, <code>on_hurt</code>,
          <code>on_end</code>; обработчик — глобальная Lua-функция с первым
          аргументом <code>world</code> (снимок состояния + API действий).</li>
      <li><strong>API скрипта.</strong> Таблица <code>world</code>: состояние
          (<code>turn</code>, <code>width</code>/<code>height</code>, <code>player</code>,
          <code>entities</code>, <code>items_left</code>, <code>hostiles_left</code>)
          и функции <code>tile</code>, <code>walkable</code>, <code>say</code>,
          <code>sfx</code>, <code>spawn</code>, <code>despawn</code>, <code>set_hp</code>,
          <code>set_attack</code>, <code>set_defense</code>.</li>
      <li><strong>Командный паттерн.</strong> Скрипт не мутирует состояние напрямую:
          команды копятся в очереди и применяются движком после возврата обработчика —
          состояние мира согласовано даже при ошибках скрипта.</li>
      <li><strong>Безопасность.</strong> pcall-семантика вызова обработчиков (ошибки — в
          журнал, партия продолжается), хук по инструкциям VM против бесконечных циклов
          (10 млн инструкций на обработчик), лимит памяти Lua — 16 МиБ.</li>
      <li><strong>Формат .rlpack v2.</strong> Скрипт вшивается в контейнер (поле
          <code>script</code>); читатель принимает версии 1 и 2 — старые пакеты
          открываются как раньше.</li>
      <li><strong>Парсер.</strong> Директива <code>script</code> с разрешением пути
          относительно <code>.rgl</code>; <code>rlc check</code> печатает
          <code>script=lua|none</code>.</li>
      <li>Пример: <code>examples/script_demo.rgl</code> + <code>examples/script_demo.lua</code>
          — подземелье, что мстит за каждое поднятое золото.</li>
      <li>Тесты: 9 модульных тестов <code>script</code> (события, команды, ошибки,
          лимиты VM) и сквозной интеграционный тест
          <code>script_demo_parses_packs_and_runs_lua</code>.</li>
    </ul>
    <h3>Документация</h3>
    <ul>
      <li>Новая страница <a href="#/scripting">🔮 Книга заклинаний</a> — полный гид
          по Lua-скриптингу: события, таблица <code>world</code>, API, безопасность,
          примеры.</li>
      <li><a href="#/rgl-language">Кодекс подземелий</a>: директива <code>script</code>,
          ошибки парсера.</li>
      <li><a href="#/architecture">Чердаки башни</a>: модуль <code>script</code>,
          формат <code>.rlpack</code> v2, схема командного паттерна.</li>
    </ul>

    <h2>v0.1.4 — «Чистый экран»</h2>
    <h3>Исправления</h3>
    <ul>
      <li><strong>«Призрачные» символы.</strong> В <code>examples/tiny_dungeon.rgl</code>
          (и в примерах документации) символы сущностей <code>@</code>, <code>g</code>,
          <code>$</code> были вписаны прямо в карту: после подбора золота или гибели
          гоблина на клетке оставался символ. Теперь в карте только пол и стены —
          сущности рисуются поверх.</li>
      <li><strong>Счётчик хода.</strong> Случайные клавиши (Enter, буквы) больше не
          тратят ход: <code>Game::step</code> игнорирует <code>Confirm</code>/<code>Back</code>/<code>Char</code>,
          не двигая мир.</li>
      <li><strong>Звук без задержек и «хвоста».</strong> Очередь переписана на
          Mutex + Condvar, размер уменьшен до 4; звуки шага коалесцируются — пока
          шаг играет или ждёт в очереди, новые шаги отбрасываются. Быстрые нажатия
          больше не копят повторяющийся звук.</li>
      <li>Тесты: <code>ignored_keys_do_not_consume_turn</code>,
          <code>picked_item_and_dead_enemy_leave_no_symbol</code>; демо-карта тестов —
          без символов сущностей.</li>
    </ul>

    <h2>v0.1.3 — «Голос подземелья»</h2>
    <h3>Движок</h3>
    <ul>
      <li>Новый модуль <strong>sound</strong>: процедурные 8-bit звуки без внешних
          зависимостей — синтез меандра в WAV прямо в коде (22050 Гц, 16-бит PCM),
          воспроизведение системным плеером (afplay на macOS, paplay/aplay на Linux).
          Очередь с фоном-потоком: игровой цикл не ждёт звук.</li>
      <li>Эффекты: шаг, подбор, удар, боль, гибель врага, фанфара победы,
          траур поражения, тик и блип меню.</li>
      <li>game: события шага копятся в очередь (drain_sfx) — логика остаётся
          headless-чистой; озвучивает экранный слой. Клавиша <strong>M</strong> —
          вкл/выкл звука на лету; переменная окружения RL_SFX=off — полное
          отключение при запуске.</li>
      <li>Подсказка «M звук» в HUD и в справке по управлению.</li>
      <li>Тесты: валидность WAV-заголовка, все пресеты, обе полярности меандра,
          клампинг громкости, очередь звуковых событий шага.</li>
    </ul>

    <h2>v0.1.2 — «Мастерская интерфейсов»</h2>
    <h3>Движок</h3>
    <ul>
      <li>Модуль <strong>ui</strong>: Rect/Size (компоновка), FrameStyle/draw_frame (рамки),
          Label, Menu (навигация, прокрутка, хоткеи 1..9), Dialog, ProgressBar, KeyHints,
          ретро-RPG палитра.</li>
      <li>term: фон клеток, set_styled, print_styled, fill, blit; действия ввода
          Confirm, Back, Char.</li>
      <li>game: HUD с полосами здоровья и прогресса цели; экранное приложение run() —
          главное меню, пауза, справка, диалоги победы/поражения; headless-тесты переходов.</li>
    </ul>
    <h3>Документация</h3>
    <ul>
      <li>Документация переведена в <strong>веб-формат</strong> (HTML5 + CSS + JS)
          в папке <code>web/</code> с ретро-RPG оформлением: CRT-сканлайны,
          пиксельные шрифты, 8-bit звуки, загрузочный экран, hash-роутинг,
          кнопка «копировать» у кода, адаптивная вёрстка.</li>
      <li>Markdown-страницы вики сохранены в <code>docs/</code>.</li>
    </ul>

    <h2>v0.1.1 — «Первые руны»</h2>
    <ul>
      <li>Подробные <strong>русские комментарии</strong> во всём коде.</li>
      <li>Исправления: формат .rlpack (i16/u16), генерация крейта, API crossterm,
          подсказка пути запуска в rlc build.</li>
    </ul>

    <h2>v0.1.0 — «Заложение фундамента»</h2>
    <ul>
      <li>Ядро движка: tile, map, entity, fov, term, game, pack.</li>
      <li>Язык описания игр <strong>.rgl</strong> и парсер.</li>
      <li>Бинарный контейнер ресурсов <strong>.rlpack</strong> (магия RLPK).</li>
      <li>Компилятор <strong>rlc</strong>: build, pack, run, check.</li>
      <li>Обзор (FOV) алгоритмом Брезенхэма; bump-to-attack; «жадный» AI врагов.</li>
      <li>ANSI truecolor-рендер через ScreenBuffer + buffer_to_ansi.</li>
      <li>Пример игры examples/tiny_dungeon.rgl.</li>
    </ul>
  `
}

];