"""The Devlog tab (spec 0003 step 8): every `devlog/YYYY-MM-DD-<slug>.md` entry, newest
first, each on its own page. `markdown` renders the subset an entry uses
(`devlog/README.md`): headings, paragraphs, lists, links, images, `code`, **strong** and
_emphasis_. `<!-- owner: … -->` markers are left out. All other HTML is escaped."""
import re
from html import escape

from page import layout, link

COMMENT = re.compile(r"<!--.*?-->", re.S)
INLINE = (
    (re.compile(r"`([^`]+)`"), lambda m: f"<code>{m.group(1)}</code>"),
    (re.compile(r"!\[([^\]]*)\]\(([^)\s]+)\)"),
     lambda m: f'<img src="{m.group(2)}" alt="{m.group(1)}">'),
    (re.compile(r"\[([^\]]+)\]\(([^)\s]+)\)"), lambda m: f'<a href="{m.group(2)}">{m.group(1)}</a>'),
    (re.compile(r"\*\*([^*]+)\*\*"), lambda m: f"<strong>{m.group(1)}</strong>"),
    (re.compile(r"(?<![\w*])[_*]([^_*]+)[_*](?![\w*])"), lambda m: f"<em>{m.group(1)}</em>"),
)


def _inline(text: str) -> str:
    text = escape(text, quote=True)
    for pattern, replace in INLINE:
        text = pattern.sub(replace, text)
    return text


def markdown(text: str) -> str:
    html, paragraph, items = [], [], []

    def flush():
        if paragraph:
            html.append(f"<p>{_inline(' '.join(paragraph))}</p>")
            paragraph.clear()
        if items:
            html.append("<ul>" + "".join(f"<li>{_inline(i)}</li>" for i in items) + "</ul>")
            items.clear()

    for line in COMMENT.sub("", text).splitlines():
        stripped = line.strip()
        heading = re.match(r"(#{1,4}) (.*)", stripped)
        if not stripped:
            flush()
        elif heading:
            flush()
            level = len(heading.group(1))
            html.append(f"<h{level}>{_inline(heading.group(2))}</h{level}>")
        elif stripped[:2] in ("- ", "* "):
            if paragraph:
                flush()
            items.append(stripped[2:])
        elif items and line.startswith("  "):
            items[-1] += " " + stripped
        else:
            if items:
                flush()
            paragraph.append(stripped)
    flush()
    return "\n".join(html)


def title(entry: dict) -> str:
    heading = re.search(r"^# (.+)$", entry["text"], re.M)
    return heading.group(1).strip() if heading else entry["slug"]


def pages(entries: list) -> dict:
    """{folder under the site: page} for the tab and each entry."""
    if entries:
        rows = "".join(
            f'<li><a href="{link("devlog/" + e["slug"])}">{escape(title(e))}</a> '
            f'<span class="when">{escape(e["date"])}</span></li>'
            for e in entries
        )
        listing = f'<ul class="entries">{rows}</ul>'
    else:
        listing = '<p class="empty">No devlog entries yet.</p>'
    built = {"devlog": layout("Devlog", "devlog", "<h1>Devlog</h1>" + listing)}
    for entry in entries:
        built[f"devlog/{entry['slug']}"] = layout(
            title(entry), "devlog",
            f'<article><p class="when">{escape(entry["date"])}</p>{markdown(entry["text"])}'
            "</article>")
    return built
