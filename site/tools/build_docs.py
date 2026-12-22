#!/usr/bin/env python3
"""build_docs.py — сборка site/js/docs.js из markdown-документации rl-engine.

Документация сайта не правится вручную: инструмент берёт страницы из docs/
(по умолчанию ../../docs относительно rl-engine) и переписывает
site/js/docs.js. Шапка, стили и логика сайта при этом не трогаются.

Запуск (из корня движка):
    python3 site/tools/build_docs.py
    python3 site/tools/build_docs.py --docs /path/to/docs --out site/js/docs.js

Правила конвертации markdown → HTML:
    #/##/###/#### -> h1 (уходит в заголовок страницы) / h2..h5
    таблицы       -> <div class="table-wrap"><table>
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

HERE = pathlib.Path(__file__).resolve()
DEFAULT_DOCS = HERE.parents[2] / "docs"
DEFAULT_OUT = HERE.parents[1] / "js" / "docs.js"

# Порядок страниц на сайте.
PAGES = [
    "getting-started",
    "first-project-guide",
    "rgl-language",
    "runtime-api",
    "scripting",
    "ui-toolkit",
    "architecture",
    "changelog",
]

WIKI_HEAD = re.compile(r"^>\s*📜\s*Страница вики")


# ─────────────────────────── экранирование ───────────────────────────
def esc_html(s: str) -> str:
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
        if ".md" in url:
            page = url.partition("#")[0].split("/")[-1][:-3]
            return f'<a href="#/{page}">{text}</a>'
        return text

    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, s)
    s = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"(?<!\*)\*([^*\s][^*]*?)\*(?!\*)", r"<em>\1</em>", s)
    return s


def split_row(line: str) -> "list[str]":
    line = line.strip().lstrip("|").rstrip("|")
    line = line.replace("\\|", "\x00")
    return [c.strip().replace("\x00", "|") for c in line.split("|")]


# ─────────────────────────── markdown → html ───────────────────────────
def convert(md: str) -> str:
    """Тело markdown-страницы в HTML (без h1)."""
    lines = md.split("\n")
    out: "list[str]" = []
    i, n = 0, len(lines)
    first_h1_done = False

    while i < n:
        stripped = lines[i].strip()

        if not stripped:
            i += 1
            continue

        if WIKI_HEAD.match(stripped):
            while i < n and lines[i].strip().startswith(">"):
                i += 1
            continue

        if stripped == "---":
            i += 1
            continue

        if stripped.startswith("```"):
            lang = stripped[3:].strip() or "text"
            i += 1
            buf = []
            while i < n and not lines[i].strip().startswith("```"):
                buf.append(esc_html(lines[i]))
                i += 1
            i += 1
            code = esc_js("\n".join(buf))
            out.append(
                '      <div class="code-block"><div class="code-head"><span>'
                + lang
                + '</span><button class="code-copy" type="button">копировать</button></div>'
                + "<pre><code>"
                + code
                + "</code></pre></div>"
            )
            continue

        m = re.match(r"^(#{1,4})\s+(.*)$", stripped)
        if m:
            level = len(m.group(1))
            text = inline(m.group(2))
            if level == 1 and not first_h1_done:
                first_h1_done = True
                i += 1
                continue
            tag = "h%d" % min(level, 6)
            out.append("      <" + tag + ">" + esc_js(text) + "</" + tag + ">")
            i += 1
            continue

        if stripped.startswith("|") and i + 1 < n and re.match(r"^\|[\s:|-]+\|?$", lines[i + 1].strip()):
            header = split_row(stripped)
            i += 2
            rows = []
            while i < n and lines[i].strip().startswith("|"):
                rows.append(split_row(lines[i]))
                i += 1
            parts = ['      <div class="table-wrap"><table>']
            parts.append("<tr>" + "".join("<th>" + inline(c) + "</th>" for c in header) + "</tr>")
            for r in rows:
                parts.append("<tr>" + "".join("<td>" + inline(c) + "</td>" for c in r) + "</tr>")
            parts.append("</table></div>")
            out.append(esc_js("\n".join(parts)))
            continue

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
                '      <div class="callout '
                + kind
                + '"><div class="callout-icon">'
                + icon
                + "</div><p>"
                + esc_js(inline(text))
                + "</p></div>"
            )
            continue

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
            out.append(
                "      <" + tag + ">" + "".join("<li>" + inline(x) + "</li>" for x in items) + "</" + tag + ">"
            )
            continue

        if stripped:
            buf = [stripped]
            i += 1
            while i < n:
                nxt = lines[i].strip()
                if not nxt or nxt.startswith((">", "|", "```", "#", "---")) or re.match(r"^([-*]|\d+\.)\s+", nxt):
                    break
                buf.append(nxt)
                i += 1
            out.append("      <p>" + esc_js(inline(" ".join(buf))) + "</p>")
            continue

    return "\n".join(out)


# ─────────────────────────── заголовок страницы ───────────────────────────
def parse_header(md: str) -> "tuple[str, str, str]":
    """Из первой строки '# <эмодзи> <название> — <подзаголовок>'."""
    m = re.search(r"^#\s+(.*)$", md, re.M)
    if not m:
        return "", "", ""
    text = m.group(1).strip()
    icon = ""
    em = re.match(r"^(\S+?)[\s\uFE0F]+", text)
    if em and not em.group(1).isascii():
        icon = em.group(1)
        text = text[em.end():].strip()
    title, _, subtitle = text.partition("—")
    return icon, title.strip(), subtitle.strip()


def js_str(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def build_page(page_id: str, md: str) -> str:
    icon, title, subtitle = parse_header(md)
    body = convert(md)
    return (
        "  {\n"
        "    id: " + js_str(page_id) + ",\n"
        "    icon: " + js_str(icon) + ",\n"
        "    title: " + js_str(title) + ",\n"
        "    subtitle: " + js_str(subtitle) + ",\n"
        "    html: `\n" + body + "\n    `\n"
        "  }"
    )


def main() -> int:
    ap = argparse.ArgumentParser(description="Сборка site/js/docs.js из markdown-документации")
    ap.add_argument("--docs", type=pathlib.Path, default=DEFAULT_DOCS, help="каталог с *.md")
    ap.add_argument("--out", type=pathlib.Path, default=DEFAULT_OUT, help="куда писать docs.js")
    args = ap.parse_args()

    if not args.docs.is_dir():
        print(f"не найден каталог документации: {args.docs}", file=sys.stderr)
        return 1

    pages = []
    for pid in PAGES:
        md_path = args.docs / (pid + ".md")
        if not md_path.exists():
            print(f"пропуск: нет файла {md_path}", file=sys.stderr)
            continue
        pages.append(build_page(pid, md_path.read_text(encoding="utf-8")))

    out = (
        "/* Сгенерировано site/tools/build_docs.py — не править вручную. */\n"
        "const DOCS_PAGES = [\n"
        + ",\n".join(pages)
        + ",\n];\n"
    )
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(out, encoding="utf-8")
    print(f"записано: {args.out} ({len(pages)} страниц)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
