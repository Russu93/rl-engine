/* ============================================================
   docs-app.js — отрисовка документации из DOCS_PAGES (js/docs.js).
   Навигация по хэшу: #/page-id.
   ============================================================ */

(function () {
  var nav = document.getElementById("docs-nav");
  var article = document.getElementById("doc-article");
  if (!nav || !article || typeof DOCS_PAGES === "undefined") return;

  // боковая навигация
  nav.innerHTML = DOCS_PAGES.map(function (p) {
    return (
      '<a class="docs-nav-link" href="#/' + p.id + '" data-id="' + p.id + '">' +
      '<span class="docs-nav-ico">' + (p.icon || "📜") + "</span>" +
      "<span>" + escapeHtml(p.title) + "</span></a>"
    );
  }).join("");

  function escapeHtml(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function currentId() {
    var m = location.hash.match(/^#\/([\w-]+)/);
    var id = m ? m[1] : "";
    var exists = DOCS_PAGES.some(function (p) { return p.id === id; });
    return exists ? id : DOCS_PAGES[0].id;
  }

  function render() {
    var id = currentId();
    var page = DOCS_PAGES.filter(function (p) { return p.id === id; })[0];

    // активная ссылка
    Array.prototype.forEach.call(nav.children, function (a) {
      a.classList.toggle("is-active", a.dataset.id === id);
    });

    article.innerHTML =
      '<h1 class="doc-title">' + (page.icon ? page.icon + " " : "") + escapeHtml(page.title) + "</h1>" +
      (page.subtitle ? '<p class="doc-subtitle">' + escapeHtml(page.subtitle) + "</p>" : "") +
      page.html;

    document.title = page.title + " · rl-engine";
    window.scrollTo(0, 0);
  }

  // копирование кода
  article.addEventListener("click", function (e) {
    var btn = e.target.closest(".code-copy");
    if (!btn) return;
    var pre = btn.closest(".code-block").querySelector("pre");
    if (!pre) return;
    var text = pre.textContent;
    function done() {
      btn.textContent = "скопировано";
      setTimeout(function () { btn.textContent = "копировать"; }, 1400);
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, function () {});
    } else {
      var ta = document.createElement("textarea");
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand("copy"); done(); } catch (_) {}
      document.body.removeChild(ta);
    }
  });

  // переходы по внутренним ссылкам на страницы
  article.addEventListener("click", function (e) {
    var a = e.target.closest("a[href^='#/']");
    if (!a) return;
    e.preventDefault();
    location.hash = a.getAttribute("href").slice(1);
  });

  window.addEventListener("hashchange", render);
  render();
})();
