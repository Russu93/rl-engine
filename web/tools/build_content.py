#!/usr/bin/env python3
"""build_content.py — сборка web/js/content.js из docs/*.md.

Быстрое обновление контента веб-доков летописи. Инструмент берёт markdown-
страницы из ``docs/`` и обновляет соответствующие блоки в ``web/js/content.js``,
НЕ трогая ручные страницы (``home``) и шапки (icon/title/subtitle/h1/subtitle) —
меняется только текстовое тело страницы.

Режимы:
    python3 web/tools/build_content.py              # обновить все docs-страницы
    python3 web/tools/build_content.py --page id    # обновить одну страницу
    python3 web/tools/build_content.py --check      # проверить, не устарел ли content.js

Правила конвертации markdown → HTML совпадают с ретро-разметкой летописи:
    #/##/###/#### -> page-header (первый h1) / h2..h5
    таблицы       -> <div class="table-wrap">
    блоки кода    -> <div class="code-block"> с кнопкой копирования
    blockquote    -> <div class="callout gold|blood"> с иконкой
    списки        -> <ul>/<ol>
    ссылки x.md   -> #/x
"""
from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTENT_JS = ROOT / "web" / "js" / "content.js"
DOCS_DIR = ROOT / "docs"

# id страницы в летописи -> файл в docs/. Порядок = порядок блоков в content.js.
# Страница "home" пишется вручную и здесь не участвует.
PAGES = {
    "getting-started": "getting-started.md",
    "rgl-language": "rgl-language.md",
    "runtime-api": "runtime-api.md",
    "scripting": "scripting.md",
    "ui-toolkit": "ui-toolkit.md",
    "architecture": "architecture.md",
    "first-project-guide": "first-project-guide.md",
    "changelog": "changelog.md",
}

WIKI_HEAD = re.compile(r"^>\s*📜\s*Страница вики")


# ─────────────────────────── экранирование ───────────────────────────
def esc_html(s: str) -> str:
    """HTML-спецсимволы в исходном тексте (до inline-разметки)."""
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def esc_js(s: str) -> str:
    """Опасное для JS-шаблонного литерала: ` и ${."""
    return s.replace("`", "\\`").replace("${", "\\${")


def inline(s: str) -> str:
    """Инлайн-разметка: `код`, [ссылки](путь), **жирный**, *курсив*."""
    s = esc_html(s)
    s = re.sub(r"`([^`]+)`", lambda m: "<code>" + m.group(1) + "</code>", s)

    def link(m: "re.Match[str]") -> str:
        text, url = m.group(1), m.group(2)
        if url.startswith("#"):
            return f'<a href="{url}">{text}</a>'
        if url.startswith("http"):
            return f'<a href="{url}">{text}</a>'
        if ".md" in url:  # на другую страницу летописи
            page = url.partition("#")[0].split("/")[-1][:-3]
            return f'<a href="#/{page}">{text}</a>'
        return text  # ссылки на файлы/якоря внутри страницы — просто текст

    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, s)
    s = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"(?<!\*)\*([^*\s][^*]*?)\*(?!\*)", r"<em>\1</em>", s)
    return s


def split_row(line: str) -> "list[str]":
    """Ячейки строки таблицы; `\\|` в markdown — литеральный pipe."""
    line = line.strip().lstrip("|").rstrip("|")
    line = line.replace("\\|", "\x00")
    return [c.strip().replace("\x00", "|") for c in line.split("|")]


# ─────────────────────────── markdown → html ───────────────────────────
def convert(md: str) -> str:
    """Преобразует тело markdown-страницы в HTML (без page-header)."""
    lines = md.split("\n")
    out: "list[str]" = []
    i, n = 0, len(lines)
    first_h1_done = False

    while i < n:
        stripped = lines[i].strip()

        if not stripped:
            i += 1
            continue

        # Вики-шапку (навигацию) отбрасываем целиком.
        if WIKI_HEAD.match(stripped):
            while i < n and lines[i].strip().startswith(">"):
                i += 1
            continue

        # Разделитель ---
        if stripped == "---":
            i += 1
            continue

        # Блок кода
        if stripped.startswith("```"):
            lang = stripped[3:].strip() or "text"
            i += 1
            buf = []
            while i < n and not lines[i].strip().startswith("```"):
                buf.append(esc_html(lines[i]))
                i += 1
            i += 1  # закрывающий ```
            code = esc_js("\n".join(buf))
            out.append(
                f'    <div class="code-block"><div class="code-head"><span>{lang}</span>'
                f'<button class="code-copy">копировать</button></div>'
                f'<pre><code>{code}</code></pre></div>'
            )
            continue

        # Заголовки
        m = re.match(r"^(#{1,4})\s+(.*)$", stripped)
        if m:
            level = len(m.group(1))
            text = inline(m.group(2))
            if level == 1 and not first_h1_done:
                first_h1_done = True  # уходит в page-header
                i += 1
                continue
            tag = "h%d" % min(level, 6)
            out.append(f"    <{tag}>{esc_js(text)}</{tag}>")
            i += 1
            continue

        # Таблица
        if stripped.startswith("|") and i + 1 < n and re.match(r"^\|[\s:|-]+\|?$", lines[i + 1].strip()):
            header = split_row(stripped)
            i += 2
            rows = []
            while i < n and lines[i].strip().startswith("|"):
                rows.append(split_row(lines[i]))
                i += 1
            parts = ['    <div class="table-wrap"><table>']
            parts.append("<tr>" + "".join(f"<th>{inline(c)}</th>" for c in header) + "</tr>")
            for r in rows:
                parts.append("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r) + "</tr>")
            parts.append("</table></div>")
            out.append(esc_js("\n".join(parts)))
            continue

        # Blockquote -> callout
        if stripped.startswith(">"):
            buf = []
            while i < n and lines[i].strip().startswith(">"):
                buf.append(lines[i].strip().lstrip(">").strip())
                i += 1
            text = " ".join(x for x in buf if x)
            kind, icon = "gold", "💡"
            em = re.match(r"^(\S+?)[\s\uFE0F]+", text)
            if em and not em.group(1).isascii():
                icon = em.group(1)
                text = text[em.end():].strip()
            if icon.startswith("⚠"):
                kind = "blood"
            out.append(
                f'    <div class="callout {kind}"><div class="callout-icon">{icon}</div>'
                f'<p>{esc_js(inline(text))}</p></div>'
            )
            continue

        # Списки (с continuation перенесённых строк)
        if re.match(r"^([-*]|\d+\.)\s+", stripped):
            ordered = bool(re.match(r"^\d+\.\s+", stripped))
            items = [re.sub(r"^([-*]|\d+\.)\s+", "", stripped)]
            i += 1
            while i < n:
                nxt = lines[i].strip()
                if not nxt:
                    break
                if re.match(r"^([-*]|\d+\.)\s+", nxt):
                    items.append(re.sub(r"^([-*]|\d+\.)\s+", "", nxt))
                    i += 1
                elif nxt.startswith((">", "|", "```", "#", "---")):
                    break
                else:
                    items[-1] += " " + nxt
                    i += 1
            tag = "ol" if ordered else "ul"
            out.append("    <" + tag + ">" + "".join(f"<li>{inline(x)}</li>" for x in items) + "</" + tag + ">")
            continue

        # Абзац: перенесённые строки склеиваются в один <p>
        if stripped:
            buf = [stripped]
            i += 1
            while i < n:
                nxt = lines[i].strip()
                if not nxt or nxt.startswith((">", "|", "```", "#", "---")) or re.match(r"^([-*]|\d+\.)\s+", nxt):
                    break
                buf.append(nxt)
                i += 1
            out.append(f"    <p>{esc_js(inline(' '.join(buf)))}</p>")
            continue

    return "\n\n".join(out)


# ─────────────────────────── работа с content.js ───────────────────────────
def find_block(src: str, page_id: str) -> "tuple[int, int] | None":
    """Границы блока страницы: от '{' до закрывающей '}' объекта (включительно)."""
    m = re.search(r'\n\{\n  id: "' + re.escape(page_id) + r'",', src)
    if not m:
        return None
    start = m.start() + 1  # к '{'
    # Конец блока: следующий блок или конец массива.
    nxt = re.search(r'\n\{\n  id: "|\n\n\];', src[start:])
    region_end = start + nxt.start() if nxt else len(src)
    region = src[start:region_end]
    close = region.rfind("\n}")  # закрывающая '}' объекта
    if close < 0:
        return None
    return start, start + close + 2  # +2 включает '\n}'


def extract_header(block: str) -> "tuple[str, str]":
    """h1 и подзаголовок из существующего page-header блока."""
    h1 = re.search(r'<h1 class="page-title">(.*?)</h1>', block, re.S)
    sub = re.search(r'<p class="page-subtitle">(.*?)</p>', block, re.S)
    return (h1.group(1) if h1 else "", sub.group(1) if sub else "")


def build_body(h1: str, h1sub: str, body: str) -> str:
    """Полное содержимое html-шаблона страницы (между backtick)."""
    header = (
        '<div class="page-header">\n'
        f'      <h1 class="page-title">{h1}</h1>\n'
        f'      <p class="page-subtitle">{h1sub}</p>\n'
        "    </div>\n\n"
    )
    return header + body + "\n  "


def replace_html(src: str, page_id: str, new_body: str) -> "tuple[str, bool]":
    """Подменяет html-тело страницы, сохраняя остальную структуру блока."""
    span = find_block(src, page_id)
    if span is None:
        return src, False
    start, end = span
    block = src[start:end]
    open_m = re.search(r"html: `", block)
    if not open_m:
        return src, False
    open_idx = open_m.end()
    # Закрывающий (неэкранированный) backtick.
    j = open_idx
    while j < len(block):
        if block[j] == "`" and block[j - 1] != "\\":
            break
        j += 1
    new_block = block[:open_idx] + new_body + block[j:]
    if new_block == block:
        return src, False
    return src[:start] + new_block + src[end:], True


def main() -> int:
    ap = argparse.ArgumentParser(description="Сборка web/js/content.js из docs/*.md")
    ap.add_argument("--page", help="обновить только страницу с этим id")
    ap.add_argument("--check", action="store_true", help="не писать, вернуть код 1 если content.js устарел")
    args = ap.parse_args()

    if not CONTENT_JS.exists():
        print(f"не найден {CONTENT_JS}", file=sys.stderr)
        return 1

    src = CONTENT_JS.read_text(encoding="utf-8")
    ids = [args.page] if args.page else list(PAGES)

    updated = 0
    for pid in ids:
        if pid not in PAGES:
            print(f"пропуск: неизвестная страница '{pid}'", file=sys.stderr)
            continue
        md_path = DOCS_DIR / PAGES[pid]
        if not md_path.exists():
            print(f"пропуск: нет файла {md_path}", file=sys.stderr)
            continue
        span = find_block(src, pid)
        if span is None:
            print(f"пропуск: блок '{pid}' не найден в content.js", file=sys.stderr)
            continue
        h1, h1sub = extract_header(src[span[0]:span[1]])
        new_body = build_body(h1, h1sub, convert(md_path.read_text(encoding="utf-8")))
        src, changed = replace_html(src, pid, new_body)
        if changed:
            updated += 1
            print(f"обновлено: {pid}")

    if args.check:
        if updated:
            print(f"\ncontent.js устарел: {updated} страниц(ы) изменились.", file=sys.stderr)
            return 1
        print("content.js актуален.")
        return 0

    if updated:
        CONTENT_JS.write_text(src, encoding="utf-8")
        print(f"\nзаписано: {CONTENT_JS.relative_to(ROOT)} ({updated} страниц)")
    else:
        print("\nничего не изменилось.")
    return 0


if __name__ == "__main__":
    sys.exit(main())