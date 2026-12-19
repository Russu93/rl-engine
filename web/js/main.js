/* ============================================================
   rl-engine — летопись движка
   Логика приложения: загрузка, навигация, роутинг, звук
   ============================================================ */

(function () {
  "use strict";

  // ---------- Состояние ----------

  var state = {
    page: "home",
    soundOn: false,
    audioCtx: null
  };

  // ---------- Утилиты ----------

  function $(sel) { return document.querySelector(sel); }
  function $all(sel) { return Array.prototype.slice.call(document.querySelectorAll(sel)); }

  function findPage(id) {
    for (var i = 0; i < PAGES.length; i++) {
      if (PAGES[i].id === id) return PAGES[i];
    }
    return null;
  }

  function pageIndex(id) {
    for (var i = 0; i < PAGES.length; i++) {
      if (PAGES[i].id === id) return i;
    }
    return -1;
  }

  // ---------- Звук (Web Audio, 8-bit бипы) ----------

  function ensureAudio() {
    if (!state.audioCtx) {
      var Ctx = window.AudioContext || window.webkitAudioContext;
      if (Ctx) state.audioCtx = new Ctx();
    }
    if (state.audioCtx && state.audioCtx.state === "suspended") {
      state.audioCtx.resume();
    }
  }

  function beep(freq, dur, type, vol) {
    if (!state.soundOn) return;
    ensureAudio();
    var ctx = state.audioCtx;
    if (!ctx) return;
    var osc = ctx.createOscillator();
    var gain = ctx.createGain();
    osc.type = type || "square";
    osc.frequency.value = freq;
    gain.gain.value = vol || 0.04;
    gain.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + (dur || 0.08));
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + (dur || 0.08));
  }

  function sfxMove()  { beep(220, 0.05, "square", 0.03); }
  function sfxSelect() { beep(440, 0.07, "square", 0.04); beep(660, 0.09, "square", 0.04); }
  function sfxBoot()   { beep(330, 0.1, "triangle", 0.05); setTimeout(function(){ beep(494, 0.12, "triangle", 0.05); }, 120); }

  function toggleSound() {
    state.soundOn = !state.soundOn;
    var btn = $("#sound-toggle");
    btn.textContent = state.soundOn ? "🔊" : "🔇";
    if (state.soundOn) { ensureAudio(); sfxSelect(); }
  }

  // ---------- Загрузочный экран ----------

  function runBoot(done) {
    var fill = $("#boot-fill");
    var text = $("#boot-text");
    var messages = [
      "Заряжаем руны парсера...",
      "Полируем пиксели...",
      "Точим мечи таблиц...",
      "Разжигаем факелы...",
      "Открываем врата подземелья..."
    ];
    var step = 0;
    var total = 10;

    var timer = setInterval(function () {
      step++;
      fill.style.width = Math.min(100, step * 10) + "%";
      if (step <= messages.length) {
        text.textContent = messages[step - 1];
      }
      if (step >= total) {
        clearInterval(timer);
        text.textContent = "Готово! Спускаемся в подземелье...";
        sfxBoot();
        setTimeout(function () {
          $("#boot-screen").classList.add("done");
          setTimeout(function () {
            $("#boot-screen").remove();
            done();
          }, 500);
        }, 350);
      }
    }, 160);
  }

  // ---------- Навигация ----------

  function buildNav() {
    var list = $("#nav-list");
    list.innerHTML = "";
    PAGES.forEach(function (page) {
      var li = document.createElement("li");
      var btn = document.createElement("button");
      btn.className = "nav-item";
      btn.dataset.page = page.id;
      btn.innerHTML =
        '<span class="nav-icon">' + page.icon + "</span>" +
        "<span>" + page.title.split("—")[0].trim() + "</span>";
      btn.addEventListener("click", function () {
        navigate(page.id);
        closeSidebarMobile();
      });
      btn.addEventListener("mouseenter", sfxMove);
      li.appendChild(btn);
      list.appendChild(li);
    });
  }

  function markActiveNav() {
    $all(".nav-item").forEach(function (btn) {
      btn.classList.toggle("active", btn.dataset.page === state.page);
    });
  }

  function navigate(id, noHash) {
    if (!findPage(id)) id = "home";
    state.page = id;
    if (!noHash && location.hash !== "#/" + id) {
      location.hash = "#/" + id;
      return; // хеш-EventListener сам вызовет navigate
    }
    markActiveNav();
    renderPage();
    $("#content").scrollTop = 0;
    window.scrollTo(0, 0);
  }

  // ---------- Рендер страницы ----------

  function renderPage() {
    var page = findPage(state.page);
    var content = $("#content");

    // Соседние страницы для навигации «назад/вперёд».
    var idx = pageIndex(page.id);
    var prev = idx > 0 ? PAGES[idx - 1] : null;
    var next = idx < PAGES.length - 1 ? PAGES[idx + 1] : null;

    var navHtml = '<div class="page-nav">';
    if (prev) {
      navHtml +=
        '<a href="#/' + prev.id + '">' +
        '<span class="nav-dir">◀ назад</span>' +
        '<span class="nav-name">' + prev.icon + " " + prev.title.split("—")[0].trim() + "</span></a>";
    } else {
      navHtml += "<span></span>";
    }
    if (next) {
      navHtml +=
        '<a class="next" href="#/' + next.id + '">' +
        '<span class="nav-dir">вперёд ▶</span>' +
        '<span class="nav-name">' + next.icon + " " + next.title.split("—")[0].trim() + "</span></a>";
    }
    navHtml += "</div>";

    content.innerHTML =
      '<div class="page">' +
      page.html +
      navHtml +
      "</div>";

    document.title = page.title + " — rl-engine";
    bindCodeCopyButtons();
    updateReadProgress();
  }

  // ---------- Кнопки «копировать» ----------

  function bindCodeCopyButtons() {
    $all(".code-copy").forEach(function (btn) {
      btn.addEventListener("click", function () {
        var pre = btn.closest(".code-block").querySelector("pre");
        var text = pre.innerText || pre.textContent;
        function ok() {
          btn.textContent = "готово!";
          setTimeout(function () { btn.textContent = "копировать"; }, 1200);
          sfxSelect();
        }
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(ok, function () { fallbackCopy(text); ok(); });
        } else {
          fallbackCopy(text);
          ok();
        }
      });
    });
  }

  function fallbackCopy(text) {
    var ta = document.createElement("textarea");
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch (e) { /* игнорируем */ }
    document.body.removeChild(ta);
  }

  // ---------- Прогресс чтения (HP-полоса) ----------

  function updateReadProgress() {
    var content = $("#content");
    var fill = $("#hp-fill");
    var percent = $("#read-percent");

    function calc() {
      var scrollable = content.scrollHeight - content.clientHeight;
      var p = scrollable > 0 ? Math.round((content.scrollTop / scrollable) * 100) : 100;
      fill.style.width = p + "%";
      percent.textContent = p + "%";
    }

    // Считаем по прокрутке окна и контент-области.
    window.addEventListener("scroll", calc, { passive: true });
    content.addEventListener("scroll", calc, { passive: true });
    setTimeout(calc, 50);
  }

  // ---------- Мобильное меню ----------

  function isMobile() {
    return window.matchMedia("(max-width: 860px)").matches;
  }

  function toggleSidebar() {
    var sidebar = $("#sidebar");
    var backdrop = $("#sidebar-backdrop");
    if (isMobile()) {
      // На мобильных меню выезжает поверх контента с затемнением.
      var open = sidebar.classList.toggle("open");
      backdrop.hidden = !open;
    } else {
      // На десктопе просто скрываем/показываем боковую колонку.
      sidebar.classList.toggle("desktop-hidden");
    }
  }

  function closeSidebarMobile() {
    $("#sidebar").classList.remove("open");
    $("#sidebar-backdrop").hidden = true;
  }

  // ---------- Горячие клавиши ----------

  function onKeydown(e) {
    // Не перехватываем ввод в полях.
    var tag = (e.target.tagName || "").toLowerCase();
    if (tag === "input" || tag === "textarea") return;

    switch (e.key) {
      case "m":
      case "M":
      case "ь": // русская раскладка
      case "Ь":
        toggleSidebar();
        sfxMove();
        break;
      case "s":
      case "S":
      case "ы":
      case "Ы":
        toggleSound();
        break;
      case "ArrowDown":
      case "ArrowUp": {
        // Перемещение по разделам с Ctrl или на пустом месте.
        if (e.ctrlKey) {
          e.preventDefault();
          movePage(e.key === "ArrowDown" ? 1 : -1);
        }
        break;
      }
      case "Enter": {
        // Enter на активной кнопке меню — открыть.
        var active = document.querySelector(".nav-item.active");
        if (active && document.activeElement === active) {
          navigate(active.dataset.page);
        }
        break;
      }
    }
  }

  function movePage(delta) {
    var idx = pageIndex(state.page) + delta;
    if (idx >= 0 && idx < PAGES.length) {
      navigate(PAGES[idx].id);
      sfxMove();
    }
  }

  // ---------- Хеш-роутинг ----------

  function pageFromHash() {
    var h = location.hash.replace(/^#\/?/, "");
    return h || "home";
  }

  // ---------- Старт ----------

  function init() {
    buildNav();

    $("#burger").addEventListener("click", toggleSidebar);
    $("#sidebar-backdrop").addEventListener("click", closeSidebarMobile);
    $("#sound-toggle").addEventListener("click", toggleSound);
    document.addEventListener("keydown", onKeydown);

    // При переходе на мобильную ширину скрываем десктопный сайдбар,
    // чтобы он не блокировал контент (клавиша M снова покажет его как оверлей).
    var mq = window.matchMedia("(max-width: 860px)");
    var onMq = function (e) {
      if (e.matches) $("#sidebar").classList.remove("desktop-hidden");
    };
    if (mq.addEventListener) mq.addEventListener("change", onMq);
    else if (mq.addListener) mq.addListener(onMq);
    onMq(mq);
    window.addEventListener("hashchange", function () {
      navigate(pageFromHash(), true);
    });

    // Первый вход: показываем загрузку, потом приложение.
    runBoot(function () {
      $("#app").hidden = false;
      navigate(pageFromHash(), true);
      $("#content").focus();
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();