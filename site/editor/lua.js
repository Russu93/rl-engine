/* ============================================================
   lua.js — модель блоков и генератор Lua для визуального редактора
   rl-engine. Чистые функции: не трогают DOM, работают и в браузере,
   и в JavaScriptCore (jsc) — удобно проверять генерацию без браузера.
   ============================================================ */

/* Код обработчика (идёт в Lua) и человекочитаемое имя (показывается в UI). */
const EVENT_SIG = {
  on_start: "on_start(world)",
  on_turn: "on_turn(world)",
  on_move: "on_move(world, x, y)",
  on_enter_tile: "on_enter_tile(world, tile, x, y)",
  on_wait: "on_wait(world)",
  on_key: "on_key(world, key)",
  on_pickup: "on_pickup(world, item, x, y)",
  on_attack: "on_attack(world, attacker, target, damage)",
  on_kill: "on_kill(world, victim, x, y)",
  on_despawn: "on_despawn(world, id, name)",
  on_hurt: "on_hurt(world, damage, attacker)",
  on_end: "on_end(world, won)",
};

const EVENT_TITLES = {
  on_start: "Старт игры",
  on_turn: "Конец хода",
  on_move: "Шаг игрока",
  on_enter_tile: "Вход на клетку",
  on_wait: "Пропуск хода",
  on_key: "Нажатие клавиши",
  on_pickup: "Подобран предмет",
  on_attack: "Атака",
  on_kill: "Сущность погибла",
  on_despawn: "Сущность убрана",
  on_hurt: "Игрок ранен",
  on_end: "Конец игры",
};

const SFX_NAMES = [
  "step", "step_soft", "step_wet", "pickup", "attack", "hurt", "kill",
  "victory", "defeat", "wait", "spell", "door", "menu_move", "menu_select",
];

/* Условия для блоков «если» / «пока».
   fields — какие поля показывать (a, b), def — значения по умолчанию.
   varA: true — поле a это выбор переменной проекта (а не текст). */
const CONDS = {
  has:        { label: "world.has(имя)",           fields: ["a"],     ph: ["Gold"],     def: ["Gold", ""] },
  count_ge:   { label: "world.count(имя) >= N",     fields: ["a", "b"], ph: ["Gold", "1"], def: ["Gold", "1"] },
  hp_le:      { label: "world.player.hp <= N",      fields: ["a"],     ph: ["5"],        def: ["5", ""] },
  hp_lt:      { label: "world.player.hp < N",       fields: ["a"],     ph: ["5"],        def: ["5", ""] },
  items_left: { label: "world.items_left == 0",     fields: [],        ph: [],           def: ["", ""] },
  hostiles:   { label: "world.hostiles_left == 0",  fields: [],        ph: [],           def: ["", ""] },
  inv_full:   { label: "world.inventory.full",      fields: [],        ph: [],           def: ["", ""] },
  potions:    { label: "#world.potions > 0",        fields: [],        ph: [],           def: ["", ""] },
  item_eq:    { label: "item == имя",               fields: ["a"],     ph: ["Gold"],     def: ["Gold", ""] },
  victim_eq:  { label: "victim == имя",             fields: ["a"],     ph: ["Skeleton"], def: ["Skeleton", ""] },
  key_eq:     { label: "key == char:символ",        fields: ["a"],     ph: ["o"],        def: ["o", ""] },
  turn_mod:   { label: "world.turn % N == 0",       fields: ["a"],     ph: ["10"],       def: ["10", ""] },
  won:        { label: "won (победа)",              fields: [],        ph: [],           def: ["", ""] },
  damage_ge:  { label: "damage >= N",               fields: ["a"],     ph: ["1"],        def: ["1", ""] },
  weapon:     { label: "оружие надето",             fields: [],        ph: [],           def: ["", ""] },
  always:     { label: "всегда (true)",             fields: [],        ph: [],           def: ["", ""] },
  var_ge:     { label: "переменная >= N",           fields: ["a", "b"], ph: ["kills", "3"], def: ["", "3"], varA: true },
  var_eq:     { label: "переменная == N",           fields: ["a", "b"], ph: ["kills", "0"], def: ["", "0"], varA: true },
};

/* Описание всех блоков. cat — категория/цвет, params — поля ввода. */
const BLOCK_DEFS = {
  // ── события ──────────────────────────────────────────────
  on_start:      { cat: "events", label: "Старт игры" },
  on_turn:       { cat: "events", label: "Конец хода" },
  on_move:       { cat: "events", label: "Шаг игрока" },
  on_enter_tile: { cat: "events", label: "Вход на клетку" },
  on_wait:       { cat: "events", label: "Пропуск хода" },
  on_key:        { cat: "events", label: "Нажатие клавиши" },
  on_pickup:     { cat: "events", label: "Подобран предмет" },
  on_attack:     { cat: "events", label: "Атака" },
  on_kill:       { cat: "events", label: "Сущность погибла" },
  on_despawn:    { cat: "events", label: "Сущность убрана" },
  on_hurt:       { cat: "events", label: "Игрок ранен" },
  on_end:        { cat: "events", label: "Конец игры" },

  // ── журнал и звук ────────────────────────────────────────
  say: {
    cat: "say", label: "сказать",
    params: [{ name: "text", type: "text", def: "Привет!", ph: "текст; {имя} — переменная", wide: true }],
  },
  sfx: {
    cat: "say", label: "звук",
    params: [{ name: "name", type: "select", options: SFX_NAMES, def: "pickup" }],
  },

  // ── инвентарь и двери ────────────────────────────────────
  give: {
    cat: "inventory", label: "выдать",
    params: [
      { name: "name", type: "text", def: "Gold", ph: "имя" },
      { name: "count", type: "text", def: "1", ph: "кол-во", small: true },
    ],
  },
  take: {
    cat: "inventory", label: "забрать",
    params: [
      { name: "name", type: "text", def: "Gold", ph: "имя" },
      { name: "count", type: "text", def: "1", ph: "кол-во", small: true },
    ],
  },
  equip: {
    cat: "inventory", label: "надеть",
    params: [{ name: "name", type: "text", def: "Sword", ph: "имя" }],
  },
  unequip: {
    cat: "inventory", label: "снять слот",
    params: [{ name: "slot", type: "select", options: ["weapon", "armor", "trinket"], def: "weapon" }],
  },
  drink: {
    cat: "inventory", label: "выпить",
    params: [{ name: "name", type: "text", def: "Potion", ph: "имя" }],
  },
  open_door: {
    cat: "inventory", label: "открыть дверь",
    params: [
      { name: "x", type: "text", def: "world.player.x + 1", ph: "x", wide: true },
      { name: "y", type: "text", def: "world.player.y", ph: "y", wide: true },
    ],
  },

  // ── мир ──────────────────────────────────────────────────
  spawn: {
    cat: "world", label: "создать сущность",
    params: [
      { name: "tile", type: "text", def: "goblin", ph: "тайл" },
      { name: "x", type: "text", def: "world.player.x + 1", ph: "x", wide: true },
      { name: "y", type: "text", def: "world.player.y", ph: "y", wide: true },
      { name: "name", type: "text", def: "", ph: "имя (необяз.)" },
      { name: "hp", type: "text", def: "3", ph: "hp", small: true },
      { name: "attack", type: "text", def: "1", ph: "атака", small: true },
      { name: "defense", type: "text", def: "0", ph: "защита", small: true },
      { name: "hostile", type: "check", def: true, label: "враг" },
    ],
  },
  despawn: {
    cat: "world", label: "убрать сущность id",
    params: [{ name: "id", type: "text", def: "0", ph: "id", small: true }],
  },
  set_hp: {
    cat: "world", label: "установить HP",
    params: [
      { name: "id", type: "text", def: "0", ph: "id", small: true },
      { name: "v", type: "text", def: "10", ph: "hp", small: true },
    ],
  },
  set_attack: {
    cat: "world", label: "установить атаку",
    params: [
      { name: "id", type: "text", def: "0", ph: "id", small: true },
      { name: "v", type: "text", def: "2", ph: "знач.", small: true },
    ],
  },
  set_defense: {
    cat: "world", label: "установить защиту",
    params: [
      { name: "id", type: "text", def: "0", ph: "id", small: true },
      { name: "v", type: "text", def: "2", ph: "знач.", small: true },
    ],
  },

  // ── переменные ───────────────────────────────────────────
  set_var: {
    cat: "vars", label: "задать",
    params: [
      { name: "var", type: "varselect" },
      { name: "value", type: "text", def: "0", ph: "значение", wide: true },
    ],
  },
  change_var: {
    cat: "vars", label: "изменить",
    params: [
      { name: "var", type: "varselect" },
      { name: "value", type: "text", def: "1", ph: "на", small: true },
    ],
  },

  // ── управление ───────────────────────────────────────────
  if: {
    cat: "control", label: "если", c: true,
    params: [{ name: "cond", type: "cond" }],
    foot: "конец",
  },
  repeat: {
    cat: "control", label: "повторить", c: true,
    params: [{ name: "n", type: "text", def: "3", ph: "раз", small: true }],
    suffix: "раз", foot: "конец",
  },
  while: {
    cat: "control", label: "пока", c: true,
    params: [{ name: "cond", type: "cond" }],
    suffix: "делать", foot: "конец",
  },
  ret: { cat: "control", label: "выход из обработчика" },
  brk: { cat: "control", label: "прервать цикл" },
};

const CATEGORIES = [
  { id: "events",    title: "⚡ События",            color: "#d4a017" },
  { id: "say",       title: "📜 Журнал и звук",      color: "#5b7fb8" },
  { id: "inventory", title: "🗝 Инвентарь и двери",  color: "#4f8a5b" },
  { id: "world",     title: "🌑 Мир",                color: "#8a5fb8" },
  { id: "vars",      title: "📦 Переменные",         color: "#3f9a8f" },
  { id: "control",   title: "⛓ Управление",          color: "#b5542a" },
];

const LUA_KEYWORDS = new Set([
  "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if",
  "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
]);

/* ─────────────────────────── модель ─────────────────────────── */

let uidCounter = 0;
let varCounter = 0;
let activeVars = []; // переменные проекта, доступные генератору

function nextId() {
  uidCounter += 1;
  return "b" + uidCounter;
}

function syncUidCounter(stacks, vars) {
  let max = 0;
  const visit = (list) => {
    for (const b of list || []) {
      const m = /^b(\d+)$/.exec(b.id || "");
      if (m) max = Math.max(max, Number(m[1]));
      visit(b.body);
      visit(b.elseBody);
    }
  };
  visit(stacks);
  uidCounter = Math.max(uidCounter, max);
  let vmax = 0;
  for (const v of vars || []) {
    const m = /^v(\d+)$/.exec(v.id || "");
    if (m) vmax = Math.max(vmax, Number(m[1]));
  }
  varCounter = Math.max(varCounter, vmax);
}

function isEvent(kind) {
  return BLOCK_DEFS[kind] && BLOCK_DEFS[kind].cat === "events";
}

function isValidVarName(name) {
  return /^[A-Za-z_][A-Za-z0-9_]*$/.test(name) && !LUA_KEYWORDS.has(name);
}

function makeVar(name, init) {
  varCounter += 1;
  return { id: "v" + varCounter, name: name, init: String(init === undefined ? "0" : init) };
}

function makeBlock(kind, overrides) {
  const def = BLOCK_DEFS[kind];
  if (!def) throw new Error("неизвестный блок: " + kind);
  const params = {};
  for (const p of def.params || []) {
    if (p.type === "cond") {
      params.cond = "has";
      params.a = CONDS.has.def[0];
      params.b = CONDS.has.def[1];
    } else if (p.type === "check") {
      params[p.name] = !!p.def;
    } else if (p.type === "varselect") {
      params[p.name] = activeVars.length ? activeVars[0].name : "";
    } else {
      params[p.name] = p.def !== undefined ? p.def : "";
    }
  }
  if (overrides) Object.assign(params, overrides);
  const b = { id: nextId(), kind, params };
  if (def.c || def.cat === "events") {
    b.body = [];
  }
  if (kind === "if") {
    b.hasElse = false;
    b.elseBody = [];
  }
  return b;
}

/* ─────────────────────────── генератор Lua ─────────────────────────── */

function luaStr(s) {
  const t = String(s === undefined || s === null ? "" : s);
  return '"' + t
    .replace(/\\/g, "\\\\")
    .replace(/"/g, '\\"')
    .replace(/\n/g, "\\n")
    .replace(/\r/g, "\\r")
    .replace(/\t/g, "\\t") + '"';
}

function varKnown(name) {
  return activeVars.some((v) => v.name === name);
}

/* Подставляет {имя} → имя переменной (если переменная объявлена в проекте). */
function exprWithVars(v, fallback) {
  let t = String(v === undefined || v === null ? "" : v).trim();
  if (!t) t = String(fallback === undefined ? "" : fallback);
  return t.replace(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g, (m, name) => (varKnown(name) ? name : m));
}

function expr(v, fallback) {
  const t = String(v === undefined || v === null ? "" : v).trim();
  return t || fallback;
}

/* Текст для world.say: {переменная} превращается в конкатенацию "..". */
function sayExpr(text) {
  const t = String(text === undefined || text === null ? "" : text);
  if (!/\{[A-Za-z_][A-Za-z0-9_]*\}/.test(t)) return luaStr(t);
  const parts = [];
  const re = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  let last = 0;
  let m;
  while ((m = re.exec(t)) !== null) {
    if (m.index > last) parts.push(luaStr(t.slice(last, m.index)));
    parts.push(varKnown(m[1]) ? m[1] : luaStr(m[0]));
    last = re.lastIndex;
  }
  if (last < t.length) parts.push(luaStr(t.slice(last)));
  return parts.join(" .. ");
}

function condLua(b) {
  const p = b.params || {};
  const c = p.cond || "has";
  const a = p.a !== undefined ? p.a : "";
  const bb = p.b !== undefined ? p.b : "";
  switch (c) {
    case "has":        return "world.has(" + luaStr(a) + ")";
    case "count_ge":   return "world.count(" + luaStr(a) + ") >= " + exprWithVars(bb, "1");
    case "hp_le":      return "world.player.hp <= " + exprWithVars(a, "5");
    case "hp_lt":      return "world.player.hp < " + exprWithVars(a, "5");
    case "items_left": return "world.items_left == 0";
    case "hostiles":   return "world.hostiles_left == 0";
    case "inv_full":   return "world.inventory.full";
    case "potions":    return "#world.potions > 0";
    case "item_eq":    return "item == " + luaStr(a);
    case "victim_eq":  return "victim == " + luaStr(a);
    case "key_eq":     return "key == " + luaStr("char:" + a);
    case "turn_mod":   return "world.turn % " + exprWithVars(a, "10") + " == 0";
    case "won":        return "won";
    case "damage_ge":  return "damage >= " + exprWithVars(a, "1");
    case "weapon":     return "world.equipment.weapon ~= nil";
    case "always":     return "true";
    case "var_ge":     return (varKnown(a) ? a : "0") + " >= " + exprWithVars(bb, "3");
    case "var_eq":     return (varKnown(a) ? a : "0") + " == " + exprWithVars(bb, "0");
    default:           return "true";
  }
}

function varRef(b) {
  const name = (b.params || {}).var || "";
  return varKnown(name) ? name : (activeVars.length ? activeVars[0].name : "0");
}

function genSpawn(b, ind) {
  const p = b.params || {};
  const parts = [];
  parts.push("tile = " + luaStr(expr(p.tile, "goblin")));
  parts.push("x = " + exprWithVars(p.x, "world.player.x"));
  parts.push("y = " + exprWithVars(p.y, "world.player.y"));
  if (String(p.name || "").trim()) parts.push("name = " + luaStr(p.name));
  if (String(p.hp || "").trim()) parts.push("hp = " + exprWithVars(p.hp, "1"));
  if (String(p.attack || "").trim()) parts.push("attack = " + exprWithVars(p.attack, "0"));
  if (String(p.defense || "").trim()) parts.push("defense = " + exprWithVars(p.defense, "0"));
  if (p.hostile) parts.push("hostile = true");
  if (p.item) parts.push("item = true");

  // Разбиваем поля на строки по 3 — так Lua-код читабельнее.
  const rows = [];
  for (let i = 0; i < parts.length; i += 3) {
    rows.push(ind + "  " + parts.slice(i, i + 3).join(", ") + ",");
  }
  return ind + "world.spawn({\n" + rows.join("\n") + "\n" + ind + "})\n";
}

function genBlock(b, level) {
  const ind = "  ".repeat(level);
  const p = b.params || {};
  switch (b.kind) {
    case "say":    return ind + "world.say(" + sayExpr(p.text) + ")\n";
    case "sfx":    return ind + "world.sfx(" + luaStr(p.name) + ")\n";
    case "give":   return ind + "world.give(" + luaStr(p.name) + ", " + exprWithVars(p.count, "1") + ")\n";
    case "take":   return ind + "world.take(" + luaStr(p.name) + ", " + exprWithVars(p.count, "1") + ")\n";
    case "equip":  return ind + "world.equip(" + luaStr(p.name) + ")\n";
    case "unequip": return ind + "world.unequip(" + luaStr(p.slot || "weapon") + ")\n";
    case "drink":  return ind + "world.drink(" + luaStr(p.name) + ")\n";
    case "open_door": return ind + "world.open_door(" + exprWithVars(p.x, "world.player.x") + ", " + exprWithVars(p.y, "world.player.y") + ")\n";
    case "spawn":  return genSpawn(b, ind);
    case "despawn": return ind + "world.despawn(" + exprWithVars(p.id, "0") + ")\n";
    case "set_hp": return ind + "world.set_hp(" + exprWithVars(p.id, "0") + ", " + exprWithVars(p.v, "1") + ")\n";
    case "set_attack": return ind + "world.set_attack(" + exprWithVars(p.id, "0") + ", " + exprWithVars(p.v, "1") + ")\n";
    case "set_defense": return ind + "world.set_defense(" + exprWithVars(p.id, "0") + ", " + exprWithVars(p.v, "1") + ")\n";
    case "set_var": return ind + varRef(b) + " = " + exprWithVars(p.value, "0") + "\n";
    case "change_var": return ind + varRef(b) + " = " + varRef(b) + " + " + exprWithVars(p.value, "1") + "\n";
    case "if": {
      const body = genBlockList(b.body || [], level + 1);
      if (b.hasElse) {
        const els = genBlockList(b.elseBody || [], level + 1);
        return ind + "if " + condLua(b) + " then\n" + body + ind + "else\n" + els + ind + "end\n";
      }
      return ind + "if " + condLua(b) + " then\n" + body + ind + "end\n";
    }
    case "repeat": {
      const body = genBlockList(b.body || [], level + 1);
      return ind + "for _ = 1, " + exprWithVars(p.n, "1") + " do\n" + body + ind + "end\n";
    }
    case "while": {
      const body = genBlockList(b.body || [], level + 1);
      return ind + "while " + condLua(b) + " do\n" + body + ind + "end\n";
    }
    case "ret": return ind + "return\n";
    case "brk": return ind + "break\n";
    default:    return ind + "-- неизвестный блок: " + b.kind + "\n";
  }
}

function genBlockList(blocks, level) {
  return (blocks || []).map((b) => genBlock(b, level)).join("");
}

function generateEvent(stack) {
  const sig = EVENT_SIG[stack.kind] || (stack.kind + "(world)");
  const body = genBlockList(stack.body || [], 1);
  if (!body) return "function " + sig + "\nend";
  return "function " + sig + "\n" + body + "end";
}

function generateLua(stacks, vars) {
  activeVars = vars || [];
  const lines = ["-- Сгенерировано визуальным редактором rl-engine", ""];
  if (activeVars.length) {
    for (const v of activeVars) {
      const init = String(v.init === undefined || v.init === null || v.init === "" ? "0" : v.init).trim();
      lines.push("local " + v.name + " = " + init);
    }
    lines.push("");
  }
  for (const stack of stacks || []) {
    lines.push(generateEvent(stack));
    lines.push("");
  }
  return lines.join("\n").replace(/\n+$/, "") + "\n";
}

/* ─────────────────────────── пример проекта ─────────────────────────── */

function exampleProject() {
  const vars = [makeVar("kills", "0")];
  activeVars = vars;
  const stacks = [];

  // on_start — приветствие и звук.
  let st = makeBlock("on_start");
  st.body.push(makeBlock("say", { text: "Герой входит в подземелье..." }));
  st.body.push(makeBlock("sfx", { name: "spell" }));
  stacks.push(st);

  // on_pickup — реакция на золото.
  st = makeBlock("on_pickup");
  let cond = makeBlock("if", { cond: "item_eq", a: "Gold", b: "" });
  cond.body.push(makeBlock("say", { text: "Золото блестит!" }));
  cond.body.push(makeBlock("sfx", { name: "pickup" }));
  st.body.push(cond);
  stacks.push(st);

  // on_kill — за скелета даём кость и считаем убийства.
  st = makeBlock("on_kill");
  cond = makeBlock("if", { cond: "victim_eq", a: "Skeleton", b: "" });
  cond.body.push(makeBlock("say", { text: "Скелет рассыпался! Забираю кость." }));
  cond.body.push(makeBlock("give", { name: "Bone", count: "1" }));
  cond.body.push(makeBlock("change_var", { var: "kills", value: "1" }));
  st.body.push(cond);
  stacks.push(st);

  // on_hurt — на малом HP пьём зелье, если оно есть.
  st = makeBlock("on_hurt");
  cond = makeBlock("if", { cond: "hp_le", a: "5", b: "" });
  const inner = makeBlock("if", { cond: "has", a: "Potion", b: "" });
  inner.body.push(makeBlock("say", { text: "Раны глубоки — пью зелье." }));
  inner.body.push(makeBlock("drink", { name: "Potion" }));
  cond.body.push(inner);
  st.body.push(cond);
  stacks.push(st);

  // on_turn — каждые 10 ходов отчитываемся о счётчике.
  st = makeBlock("on_turn");
  cond = makeBlock("if", { cond: "turn_mod", a: "10", b: "" });
  cond.body.push(makeBlock("say", { text: "Убито скелетов: {kills}" }));
  st.body.push(cond);
  stacks.push(st);

  return { stacks, vars };
}

/* Для тестов через jsc: load("editor/lua.js"); var p = exampleProject(); print(generateLua(p.stacks, p.vars)); */
