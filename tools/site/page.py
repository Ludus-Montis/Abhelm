"""The site's shell (spec 0003 step 8): every page is the same frame, a header with the tabs
and the tab's content. A tab is a folder, so every page is a plain static file."""
from html import escape

# The project's Pages address is https://ludus-montis.github.io/Abhelm/. The path keeps the
# repository's case: /abhelm/ does not serve the site's files.
BASE = "/Abhelm"
TABS = (("showcase", "Showcase"), ("playtests", "Playtests"), ("metrics", "Metrics"),
        ("devlog", "Devlog"))


def link(path: str) -> str:
    """The site address of <path> (a folder, without slashes at either end)."""
    return f"{BASE}/{path}/" if path else f"{BASE}/"


def layout(title: str, tab: str, body: str) -> str:
    tabs = "".join(
        f'<a href="{link(name)}"{" class=\"here\"" if name == tab else ""}>{label}</a>'
        for name, label in TABS
    )
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(title)} · Abhelm</title>
<link rel="stylesheet" href="{BASE}/style.css">
</head>
<body>
<header><a class="name" href="{link("")}">Abhelm</a><nav>{tabs}</nav></header>
<main>
{body}
</main>
</body>
</html>
"""
