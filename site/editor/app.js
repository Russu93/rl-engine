/* ============================================================
   app.js — интерфейс визуального редактора rl-engine.
   Рендер палитры и рабочего поля, drag & drop блоков, переменные,
   превью Lua, сохранение проекта в localStorage.
   ============================================================ */

const STORAGE_KEY = "rl_engine_visual_editor_v2";

const workspaceEl = document.getElementById("workspace");
const stacksEl = document.getElementById("stacks");
const paletteEl = document.getElementById("palette");
const codeEl = document.getElementById("code");
const codeStatusEl = document.getElementById("code-status");
const emptyHintEl = document.getElementById("empty-hint");
const toastEl = document.getElementById("toast");

let state = { stacks: [], vars: [] };
let drag = null; // { source: "palette", kind } | { source: "field", id }
let toastTimer = null;

/* ─────────────────────────── утилиты ─────────────────────────── */

function esc(s) {
  return String(s === undefined || s === null ? "" : s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function toast(msg) {
  toastEl.textContent = msg;
  toastEl.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove("show"), 2400);
}

function syncVars() {
  activeVars = state.vars || [];
}

/* ─────────────────────────── поиск в модели ─────────────────────────── */

/* list === undefined — искать в корне проекта; null/[] — пустой список. */
function findBlock(id, list, parent, field) {
  if (!list) return null;
  for (let i = 0; i < list.length; i++) {
    const b = list[i];
    if (b.id === id) return { block: b, list: list, index: i, parent: parent || null, field: field || null };
    let r = findBlock(id, b.body, b, "body");
    if (r) return r;
    r = findBlock(id, b.elseBody, b, "elseBody");
    if (r) return r;
  }
  return null;
}

function findInState(id) {
  return findBlock(id, state.stacks, null, null);
}

function containsId(block, id) {
  for (const list of [block.body || [], block.elseBody || []]) {
    for (const b of list) {
      if (b.id === id || containsId(b, id)) return true;
    }
  }
  return false;
}

function isDescendant(ancestorId, id) {
  const f = findInState(ancestorId);
  return !!f && containsId(f.block, id);
}

function stackIndexOf(blockId) {
  for (let i = 0; i < state.stacks.length; i++) {
    if (state.stacks[i].id === blockId || containsId(state.stacks[i], blockId)) return i;
  }
  return -1;
}

/* ─────────────────────────── палитра ─────────────────────────── */

function varChipsHtml() {
  if (!state.vars.length) return '<div class="var-empty">переменных пока нет</div>';
  return state.vars
    .map(
      (v) =>
        '<span class="var-chip" title="' + esc(v.name) + " = " + esc(v.init) + '">' +
        "<b>" + esc(v.name) + "</b>" +
        '<button class="var-del" type="button" data-var-del="' + esc(v.id) + '" title="Удалить переменную">×</button>' +
        "</span>"
    )
    .join("");
}

function renderPalette() {
  let html = "";
  for (const cat of CATEGORIES) {
    const kinds = Object.keys(BLOCK_DEFS).filter((k) => BLOCK_DEFS[k].cat === cat.id);
    html += '<div class="pal-group">';
    html += '<div class="pal-title" style="--cat:' + cat.color + '">' + cat.title + "</div>";

    if (cat.id === "vars") {
      html +=
        '<div class="var-create">' +
        '<input id="var-name" class="var-input" placeholder="имя" spellcheck="false" autocomplete="off">' +
        '<input id="var-init" class="var-input var-init" placeholder="= 0" spellcheck="false" autocomplete="off">' +
        '<button id="var-add" class="var-add" type="button" title="Создать переменную">＋</button>' +
        "</div>" +
        '<div class="var-list">' + varChipsHtml() + "</div>";
    }

    for (const kind of kinds) {
      const def = BLOCK_DEFS[kind];
      const isEv = def.cat === "events";
      const label = isEv ? (EVENT_TITLES[kind] || kind) : def.label;
      const tip = isEv ? EVENT_SIG[kind] : def.label;
      html +=
        '<div class="pal-block cat-' + cat.id + '" draggable="true" data-kind="' + kind + '" title="' + esc(tip) + '">' +
        '<span class="pal-label">' + esc(label) + "</span>" +
        "</div>";
    }
    html += "</div>";
  }
  paletteEl.innerHTML = html;
}

/* ─────────────────────────── рендер блоков ─────────────────────────── */

function varOptions(cur) {
  if (!state.vars.length) return '<option value="">— нет переменных —</option>';
  return state.vars
    .map(
      (v) =>
        '<option value="' + esc(v.name) + '"' + (v.name === cur ? " selected" : "") + ">" + esc(v.name) + "</option>"
    )
    .join("");
}

function renderCond(b) {
  const cur = b.params.cond && CONDS[b.params.cond] ? b.params.cond : "has";
  const def = CONDS[cur];
  const opts = Object.keys(CONDS)
    .map((k) => '<option value="' + k + '"' + (k === cur ? " selected" : "") + ">" + esc(CONDS[k].label) + "</option>")
    .join("");
  let html = '<select class="p-select p-cond" data-param="cond">' + opts + "</select>";
  def.fields.forEach((f, i) => {
    const v = b.params[f] !== undefined ? b.params[f] : "";
    if (f === "a" && def.varA) {
      html += '<select class="p-select p-var" data-param="a">' + varOptions(v) + "</select>";
    } else {
      html +=
        '<input class="p-input' + (f === "b" ? " p-small" : "") + '" data-param="' + f + '" value="' + esc(v) +
        '" placeholder="' + esc(def.ph[i] || "") + '" spellcheck="false">';
    }
  });
  return html;
}

function renderParams(b, def) {
  let html = "";
  for (const p of def.params || []) {
    const v = b.params[p.name] !== undefined ? b.params[p.name] : "";
    if (p.type === "text") {
      html +=
        '<input class="p-input' + (p.small ? " p-small" : "") + (p.wide ? " p-wide" : "") +
        '" data-param="' + p.name + '" value="' + esc(v) +
        '" placeholder="' + esc(p.ph || "") + '" spellcheck="false">';
    } else if (p.type === "select") {
      html +=
        '<select class="p-select" data-param="' + p.name + '">' +
        p.options
          .map((o) => '<option value="' + esc(o) + '"' + (String(o) === String(v) ? " selected" : "") + ">" + esc(o) + "</option>")
          .join("") +
        "</select>";
    } else if (p.type === "varselect") {
      html += '<select class="p-select p-var" data-param="' + p.name + '">' + varOptions(v) + "</select>";
    } else if (p.type === "check") {
      html +=
        '<label class="p-check"><input type="checkbox" data-param="' + p.name + '"' +
        (v ? " checked" : "") + "> " + esc(p.label || "") + "</label>";
    } else if (p.type === "cond") {
      html += renderCond(b);
    }
  }
  return html;
}

function blockHtml(b) {
  const def = BLOCK_DEFS[b.kind];
  if (!def) return "";
  const cat = def.cat;
  const del = '<button class="block-del" title="Удалить" tabindex="-1">×</button>';

  // Событие — шапка стека + тело. В шапке человекочитаемое имя,
  // код обработчика — в подсказке при наведении (title).
  if (cat === "events") {
    const bodyHtml = (b.body || []).map(blockHtml).join("");
    return (
      '<div class="stack" data-stack="' + b.id + '">' +
        '<div class="block block-event cat-events" data-id="' + b.id + '" draggable="true" title="' + esc(EVENT_SIG[b.kind] || b.kind) + '">' +
          '<div class="block-line">' +
            '<span class="b-icon">⚡</span>' +
            '<span class="b-label">' + esc(EVENT_TITLES[b.kind] || def.label) + "</span>" +
            del +
          "</div>" +
        "</div>" +
        '<div class="block-body stack-body" data-owner="' + b.id + '" data-field="body">' + bodyHtml + "</div>" +
      "</div>"
    );
  }

  // Управляющий блок с вложенными блоками.
  if (def.c) {
    let head;
    if (b.kind === "repeat") {
      head = '<span class="b-label">повторить</span>' + renderParams(b, def) + '<span class="b-label">раз</span>';
    } else if (b.kind === "while") {
      head = '<span class="b-label">пока</span>' + renderParams(b, def) + '<span class="b-label">делать</span>';
    } else {
      head = '<span class="b-label">если</span>' + renderParams(b, def) + '<span class="b-label">то</span>';
    }
    const bodyHtml = (b.body || []).map(blockHtml).join("");
    let html = '<div class="block block-c cat-' + cat + '" data-id="' + b.id + '" draggable="true">';
    html += '<div class="block-line">' + head + del + "</div>";
    html += '<div class="block-body" data-owner="' + b.id + '" data-field="body">' + bodyHtml + "</div>";

    if (b.kind === "if") {
      if (b.hasElse) {
        const els = (b.elseBody || []).map(blockHtml).join("");
        html += '<div class="block-else-label"><span>иначе</span>' +
          '<button class="else-toggle" type="button" title="Убрать ветку «иначе»">−</button></div>';
        html += '<div class="block-body" data-owner="' + b.id + '" data-field="elseBody">' + els + "</div>";
      } else {
        html += '<div class="block-else-add"><button class="else-toggle" type="button" title="Добавить ветку «иначе»">＋ иначе</button></div>';
      }
    }

    html += '<div class="block-foot">' + esc(def.foot || "конец") + "</div>";
    html += "</div>";
    return html;
  }

  // Обычная команда.
  return (
    '<div class="block cat-' + cat + '" data-id="' + b.id + '" draggable="true">' +
      '<div class="block-line">' +
        '<span class="b-label">' + esc(def.label) + "</span>" +
        renderParams(b, def) +
        del +
      "</div>" +
    "</div>"
  );
}

function renderStacks() {
  stacksEl.innerHTML = state.stacks.map(blockHtml).join("");
  emptyHintEl.style.display = state.stacks.length ? "none" : "flex";
}

function updateCode() {
  syncVars();
  const lua = generateLua(state.stacks, state.vars);
  codeEl.textContent = lua;
  const lines = lua.split("\n").length - 1;
  codeStatusEl.textContent = state.stacks.length + " событ. · " + lines + " строк";
  save();
}

/* ─────────────────────────── сохранение ─────────────────────────── */

function save() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch (e) {
    /* localStorage может быть недоступен при file:// в некоторых браузерах */
  }
}

function migrateStacks(list) {
  for (const b of list || []) {
    // Старое сохранение: отдельный блок ifelse → единый «если» с веткой «иначе».
    if (b.kind === "ifelse") {
      b.kind = "if";
      b.hasElse = true;
    }
    if (b.kind === "if") {
      if (b.hasElse === undefined) b.hasElse = !!(b.elseBody && b.elseBody.length);
      if (!b.elseBody) b.elseBody = [];
    }
    migrateStacks(b.body);
    migrateStacks(b.elseBody);
  }
}

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (parsed && Array.isArray(parsed.stacks)) {
        state = parsed;
        if (!Array.isArray(state.vars)) state.vars = [];
        migrateStacks(state.stacks);
        syncVars();
        syncUidCounter(state.stacks, state.vars);
        return;
      }
    }
  } catch (e) {
    /* повреждённое сохранение — начнём с примера */
  }
  state = exampleProject();
  syncVars();
  syncUidCounter(state.stacks, state.vars);
}

/* ─────────────────────────── drop-цели ─────────────────────────── */

/* Идём от e.target вверх: ближайший .block — цель «на блок»,
   ближайший .block-body — цель «внутрь тела», иначе пустое поле. */
function dropTarget(e) {
  let el = e.target;
  while (el && el !== workspaceEl) {
    if (el.classList) {
      if (el.classList.contains("block-body")) return { type: "body", el };
      if (el.classList.contains("block")) return { type: "block", el };
    }
    el = el.parentElement;
  }
  return { type: "empty", el: workspaceEl };
}

function clearDropMarkers() {
  workspaceEl.querySelectorAll(".drop-before, .drop-after, .drop-inside").forEach((el) => {
    el.classList.remove("drop-before", "drop-after", "drop-inside");
  });
  workspaceEl.classList.remove("drop-end");
}

function draggedEventKind() {
  if (!drag) return null;
  if (drag.source === "palette") return isEvent(drag.kind) ? drag.kind : null;
  const f = findInState(drag.id);
  return f && isEvent(f.block.kind) ? f.block.kind : null;
}

/* ─────────────────────────── drag & drop на поле ─────────────────────────── */

workspaceEl.addEventListener("dragstart", (e) => {
  if (e.target.closest("input, select, button, label, textarea")) {
    e.preventDefault();
    return;
  }
  const el = e.target.closest(".block[data-id]");
  if (!el) return;
  drag = { source: "field", id: el.dataset.id };
  e.dataTransfer.effectAllowed = "move";
  try {
    e.dataTransfer.setData("text/plain", "rl-block");
  } catch (_) {
    /* IE-подобные браузеры требуют setData — уже сделано */
  }
  el.classList.add("dragging");
});

workspaceEl.addEventListener("dragend", () => {
  drag = null;
  clearDropMarkers();
  workspaceEl.querySelectorAll(".dragging").forEach((el) => el.classList.remove("dragging"));
});

workspaceEl.addEventListener("dragover", (e) => {
  if (!drag) return;
  e.preventDefault();
  clearDropMarkers();
  const t = dropTarget(e);

  if (t.type === "empty") {
    if (draggedEventKind()) workspaceEl.classList.add("drop-end");
    return;
  }

  if (t.type === "body") {
    const ownerId = t.el.dataset.owner;
    if (drag.source === "field") {
      const f = findInState(drag.id);
      if (!f) return;
      if (isEvent(f.block.kind)) return; // событие — только на верхний уровень
      if (drag.id === ownerId || isDescendant(drag.id, ownerId)) return; // в себя нельзя
    } else if (isEvent(drag.kind)) {
      return;
    }
    t.el.classList.add("drop-inside");
    return;
  }

  // drop на блок
  const id = t.el.dataset.id;
  const tf = findInState(id);
  if (!tf) return;
  const rect = t.el.getBoundingClientRect();
  const before = e.clientY < rect.top + rect.height / 2;

  if (drag.source === "field") {
    if (drag.id === id || isDescendant(drag.id, id)) return;
    const f = findInState(drag.id);
    if (f && isEvent(f.block.kind)) {
      t.el.classList.add(before ? "drop-before" : "drop-after");
      return;
    }
  } else if (isEvent(drag.kind)) {
    t.el.classList.add(before ? "drop-before" : "drop-after");
    return;
  }

  // Команду бросили на шапку события — вставим в её тело.
  if (isEvent(tf.block.kind)) {
    const stackEl = t.el.closest(".stack");
    const bodyEl = stackEl ? stackEl.querySelector(".stack-body") : null;
    if (bodyEl) bodyEl.classList.add("drop-inside");
    return;
  }

  t.el.classList.add(before ? "drop-before" : "drop-after");
});

workspaceEl.addEventListener("drop", (e) => {
  if (!drag) return;
  e.preventDefault();
  clearDropMarkers();
  const t = dropTarget(e);
  const d = drag;
  drag = null;

  const evKind = d.source === "palette" ? (isEvent(d.kind) ? d.kind : null)
    : (() => { const f = findInState(d.id); return f && isEvent(f.block.kind) ? f.block.kind : null; })();

  // 1. Пустое поле: событие создаёт новый стек, команда — подсказка.
  if (t.type === "empty") {
    if (!evKind) {
      toast("Сначала перетащите событие на поле, а команды кладите внутрь него.");
      return;
    }
    let block;
    if (d.source === "palette") {
      block = makeBlock(d.kind);
    } else {
      const f = findInState(d.id);
      if (!f) return;
      block = f.block;
      f.list.splice(f.index, 1);
    }
    state.stacks.push(block);
    renderStacks();
    updateCode();
    return;
  }

  // 2. Внутрь тела блока.
  if (t.type === "body") {
    const ownerId = t.el.dataset.owner;
    const field = t.el.dataset.field;
    let block;
    if (d.source === "palette") {
      if (isEvent(d.kind)) {
        toast("Событие нельзя вложить внутрь другого блока.");
        return;
      }
      block = makeBlock(d.kind);
    } else {
      const f = findInState(d.id);
      if (!f) return;
      if (isEvent(f.block.kind)) {
        toast("Событие кладётся только на верхний уровень.");
        return;
      }
      if (d.id === ownerId || isDescendant(d.id, ownerId)) return;
      block = f.block;
      f.list.splice(f.index, 1);
    }
    const o = findInState(ownerId);
    if (!o) return;
    if (!o.block[field]) o.block[field] = [];
    o.block[field].push(block);
    renderStacks();
    updateCode();
    return;
  }

  // 3. Drop на блок.
  const targetId = t.el.dataset.id;
  const rect = t.el.getBoundingClientRect();
  const before = e.clientY < rect.top + rect.height / 2;

  if (d.source === "field" && (d.id === targetId || isDescendant(d.id, targetId))) return;

  let block;
  if (d.source === "palette") {
    block = makeBlock(d.kind);
  } else {
    const f = findInState(d.id);
    if (!f) return;
    block = f.block;
    f.list.splice(f.index, 1);
  }

  const tf = findInState(targetId);
  if (!tf) return;

  if (isEvent(block.kind)) {
    // Событие — новый стек перед/после стека цели.
    const si = stackIndexOf(targetId);
    if (si < 0) return;
    state.stacks.splice(before ? si : si + 1, 0, block);
  } else if (isEvent(tf.block.kind)) {
    // Команда на шапку события — в начало/конец её тела.
    if (!tf.block.body) tf.block.body = [];
    if (before) tf.block.body.unshift(block);
    else tf.block.body.push(block);
  } else {
    tf.list.splice(before ? tf.index : tf.index + 1, 0, block);
  }
  renderStacks();
  updateCode();
});

/* ─────────────────────────── drag из палитры ─────────────────────────── */

paletteEl.addEventListener("dragstart", (e) => {
  const el = e.target.closest(".pal-block");
  if (!el) return;
  drag = { source: "palette", kind: el.dataset.kind };
  e.dataTransfer.effectAllowed = "copy";
  try {
    e.dataTransfer.setData("text/plain", "rl-palette");
  } catch (_) {
    /* не критично */
  }
  el.classList.add("dragging");
});

paletteEl.addEventListener("dragend", () => {
  drag = null;
  clearDropMarkers();
  paletteEl.querySelectorAll(".dragging").forEach((el) => el.classList.remove("dragging"));
});

/* ─────────────────────────── переменные проекта ─────────────────────────── */

function addVarFromForm() {
  const nameEl = document.getElementById("var-name");
  const initEl = document.getElementById("var-init");
  if (!nameEl) return;
  const name = String(nameEl.value || "").trim();
  const init = String((initEl && initEl.value) || "0").trim() || "0";

  if (!name) {
    toast("Введите имя переменной.");
    return;
  }
  if (!isValidVarName(name)) {
    toast("Имя: латиница, цифры, _, не с цифры и не ключевое слово Lua.");
    return;
  }
  if (state.vars.some((v) => v.name === name)) {
    toast("Переменная «" + name + "» уже есть.");
    return;
  }
  state.vars.push(makeVar(name, init));
  syncVars();
  renderPalette();
  renderStacks();
  updateCode();
  toast("Переменная «" + name + "» создана");
}

paletteEl.addEventListener("click", (e) => {
  const addBtn = e.target.closest("#var-add");
  if (addBtn) {
    addVarFromForm();
    return;
  }
  const delBtn = e.target.closest("[data-var-del]");
  if (delBtn) {
    const id = delBtn.dataset.varDel;
    const v = state.vars.find((x) => x.id === id);
    state.vars = state.vars.filter((x) => x.id !== id);
    syncVars();
    renderPalette();
    renderStacks();
    updateCode();
    if (v) toast("Переменная «" + v.name + "» удалена");
  }
});

paletteEl.addEventListener("keydown", (e) => {
  if (e.key !== "Enter") return;
  if (e.target && (e.target.id === "var-name" || e.target.id === "var-init")) {
    e.preventDefault();
    addVarFromForm();
  }
});

/* ─────────────────────────── редактирование и удаление ─────────────────────────── */

workspaceEl.addEventListener("input", (e) => {
  const el = e.target.closest("[data-param]");
  if (!el) return;
  if (el.tagName === "SELECT") return; // select обрабатываем в change
  const blockEl = e.target.closest(".block[data-id]");
  if (!blockEl) return;
  const f = findInState(blockEl.dataset.id);
  if (!f) return;
  const param = el.dataset.param;
  if (el.type === "checkbox") f.block.params[param] = el.checked;
  else f.block.params[param] = el.value;
  updateCode();
});

workspaceEl.addEventListener("change", (e) => {
  const el = e.target.closest("[data-param]");
  if (!el) return;
  const blockEl = e.target.closest(".block[data-id]");
  if (!blockEl) return;
  const f = findInState(blockEl.dataset.id);
  if (!f) return;
  const param = el.dataset.param;

  if (param === "cond") {
    const c = el.value;
    const def = CONDS[c] || CONDS.has;
    f.block.params.cond = c;
    f.block.params.a = def.fields.includes("a") ? def.def[0] : "";
    f.block.params.b = def.fields.includes("b") ? def.def[1] : "";
    renderStacks();
    updateCode();
    return;
  }

  if (el.type === "checkbox") f.block.params[param] = el.checked;
  else f.block.params[param] = el.value;
  updateCode();
});

workspaceEl.addEventListener("click", (e) => {
  const toggle = e.target.closest(".else-toggle");
  if (toggle) {
    const blockEl = toggle.closest(".block[data-id]");
    if (!blockEl) return;
    const f = findInState(blockEl.dataset.id);
    if (!f) return;
    f.block.hasElse = !f.block.hasElse;
    if (f.block.hasElse && !Array.isArray(f.block.elseBody)) f.block.elseBody = [];
    renderStacks();
    updateCode();
    return;
  }

  const btn = e.target.closest(".block-del");
  if (!btn) return;
  const blockEl = btn.closest(".block[data-id]");
  if (!blockEl) return;
  const f = findInState(blockEl.dataset.id);
  if (!f) return;
  f.list.splice(f.index, 1);
  renderStacks();
  updateCode();
});

/* ─────────────────────────── кнопки ─────────────────────────── */

function copyCode() {
  const text = codeEl.textContent;
  const fallback = () => {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try {
      ok = document.execCommand("copy");
    } catch (_) {
      ok = false;
    }
    ta.remove();
    toast(ok ? "Lua-код скопирован" : "Не удалось скопировать");
  };
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(() => toast("Lua-код скопирован"), fallback);
  } else {
    fallback();
  }
}

function downloadCode() {
  const blob = new Blob([codeEl.textContent], { type: "text/x-lua;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "visual_script.lua";
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  toast("Файл visual_script.lua сохранён");
}

document.getElementById("btn-example").addEventListener("click", () => {
  state = exampleProject();
  syncVars();
  syncUidCounter(state.stacks, state.vars);
  renderPalette();
  renderStacks();
  updateCode();
  toast("Загружен пример");
});

document.getElementById("btn-clear").addEventListener("click", () => {
  state = { stacks: [], vars: [] };
  syncVars();
  renderPalette();
  renderStacks();
  updateCode();
  toast("Поле очищено");
});

document.getElementById("btn-copy").addEventListener("click", copyCode);
document.getElementById("btn-download").addEventListener("click", downloadCode);

/* ─────────────────────────── тема ─────────────────────────── */

const THEME_KEY = "rl_engine_theme";

function applyTheme(theme) {
  const t = theme === "light" ? "light" : "dark";
  document.body.classList.toggle("theme-dark", t === "dark");
  document.body.classList.toggle("theme-light", t === "light");
  document.title = t === "dark"
    ? "Гримуар крови · визуальный редактор rl-engine"
    : "Гримуар света · визуальный редактор rl-engine";
  try {
    localStorage.setItem(THEME_KEY, t);
  } catch (_) {
    /* localStorage может быть недоступен при file:// */
  }
}

(function initTheme() {
  let saved = null;
  try {
    saved = localStorage.getItem(THEME_KEY);
  } catch (_) {}
  applyTheme(saved === "light" ? "light" : "dark");
})();

document.getElementById("btn-theme").addEventListener("click", () => {
  const next = document.body.classList.contains("theme-light") ? "dark" : "light";
  applyTheme(next);
  toast(next === "light" ? "Свет сошёл на алтарь" : "Тьма сгущается");
  // сообщаем странице-родителю (если редактор встроен в сайт)
  if (window.parent !== window) {
    try {
      parent.postMessage({ rlTheme: next }, "*");
    } catch (_) {}
  }
});

// смена темы с родительской страницы сайта
window.addEventListener("message", (e) => {
  if (e.data && (e.data.rlTheme === "dark" || e.data.rlTheme === "light")) {
    applyTheme(e.data.rlTheme);
  }
});

/* ─────────────────────────── старт ─────────────────────────── */

load();
renderPalette();
renderStacks();
updateCode();
