/* ============================================================
   theme.js — общая тема для сайта и редактора.
   Ключ localStorage общий, выбор темы не теряется между страницами.
   Если на странице есть iframe (редактор), тема рассылается туда.
   ============================================================ */

const THEME_KEY = "rl_engine_theme";

function themeSave(t) {
  try {
    localStorage.setItem(THEME_KEY, t);
  } catch (_) {
    /* localStorage может быть недоступен при file:// */
  }
}

function themeApply(t) {
  document.body.classList.toggle("theme-dark", t === "dark");
  document.body.classList.toggle("theme-light", t === "light");
}

function themeBroadcast(t) {
  document.querySelectorAll("iframe").forEach(function (f) {
    try {
      f.contentWindow.postMessage({ rlTheme: t }, "*");
    } catch (_) {}
  });
}

function themeSet(t) {
  themeApply(t);
  themeSave(t);
  themeBroadcast(t);
}

(function initTheme() {
  let saved = null;
  try {
    saved = localStorage.getItem(THEME_KEY);
  } catch (_) {}
  const initial = saved === "light" ? "light" : "dark";
  themeApply(initial);

  const btn = document.getElementById("btn-theme");
  if (btn) {
    btn.addEventListener("click", function () {
      const next = document.body.classList.contains("theme-light") ? "dark" : "light";
      themeSet(next);
    });
  }

  // iframe (редактор) — досылаем тему после его загрузки и сразу,
  // если он уже успел загрузиться (на случай, если localStorage в iframe недоступен)
  function currentTheme() {
    return document.body.classList.contains("theme-light") ? "light" : "dark";
  }
  function sendToFrame(f) {
    try {
      f.contentWindow.postMessage({ rlTheme: currentTheme() }, "*");
    } catch (_) {}
  }
  document.querySelectorAll("iframe").forEach(function (f) {
    sendToFrame(f);
    f.addEventListener("load", function () {
      sendToFrame(f);
    });
  });

  // смена темы внутри iframe (редактор) — подхватываем
  window.addEventListener("message", function (e) {
    if (e.data && (e.data.rlTheme === "dark" || e.data.rlTheme === "light")) {
      themeApply(e.data.rlTheme);
      themeSave(e.data.rlTheme);
    }
  });
})();
