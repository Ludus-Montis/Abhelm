"""The Showcase tab (spec 0003 step 8; Decision 0075-2), from the showcase manifest that
`ci/showcase/manifest.py merge` builds: each PR's captures under its milestone, "Unfiled"
without one. Newest first throughout: the milestone with the newest capture comes first
("Unfiled" last), and within it the PR with the newest capture, then that PR's captures
newest first.

Filters are pages, one per value (`showcase/area/<area>/`, `type/<type>/`,
`state/<state>/`), so the site stays static and needs no script.
"""
import re
from html import escape

from page import layout, link

UNFILED = "Unfiled"
MOMENTS = ("first", "key", "midpoint", "last")
# A filter value is a folder name: anything else is left without a page.
SAFE = re.compile(r"[A-Za-z0-9][A-Za-z0-9_-]*")
FACETS = (("area", "Area"), ("type", "Type"), ("state", "State"))


def _values(capture: dict, facet: str) -> list:
    if facet == "area":
        return capture.get("areas") or []
    value = capture.get(facet)
    return [value] if value else []


def milestone_groups(captures: list) -> list:
    """[(milestone, captures newest PR first, newest first within a PR)], newest milestone
    first and "Unfiled" last. A PR's place is its newest capture."""
    groups = {}
    for capture in captures:
        groups.setdefault(capture.get("milestone") or UNFILED, []).append(capture)
    newest = {name: max(c["date"] for c in group) for name, group in groups.items()}
    order = sorted(groups, key=lambda name: newest[name], reverse=True)
    order.sort(key=lambda name: name == UNFILED)
    return [(name, _newest_pr_first(groups[name])) for name in order]


def _newest_pr_first(captures: list) -> list:
    newest_first = sorted(captures, key=lambda c: c["date"], reverse=True)
    newest = {}
    for capture in newest_first:
        newest.setdefault(capture["pr"], capture["date"])
    return sorted(newest_first, key=lambda c: (newest[c["pr"]], c["pr"]), reverse=True)


def filter_pages(captures: list) -> dict:
    """{(facet, value): the captures that have it}, for every value some capture has."""
    pages = {}
    for capture in captures:
        for facet, _ in FACETS:
            for value in filter(SAFE.fullmatch, _values(capture, facet)):
                pages.setdefault((facet, value), []).append(capture)
    return pages


def _filters(pages: dict, chosen) -> str:
    rows = []
    for facet, label in FACETS:
        values = sorted(value for f, value in pages if f == facet)
        if not values:
            continue
        links = " ".join(
            f'<a href="{link(f"showcase/{facet}/{value}")}"'
            f'{" class=\"here\"" if chosen == (facet, value) else ""}>{escape(value)}</a>'
            for value in values
        )
        rows.append(f"<p><span>{label}:</span> {links}</p>")
    every = f'<p><a href="{link("showcase")}">All captures</a></p>' if chosen else ""
    return f'<div class="filters">{"".join(rows)}{every}</div>'


MARKS = {"shown": "shown", "not_shown": "not shown"}


def _captions(made: dict, moment: str) -> list:
    """[(sentence, result)] for a still: its caption, then the sentence of every other
    behaviour that selected the same percept (a still is shared, Decision 0275-2)."""
    caption = (made.get("captions") or {}).get(moment)
    if not caption:
        return []
    behaviours = made.get("behaviours") or {}
    percepts = {b.get("percept") for b in behaviours.values()
                if b.get("shows") == caption["caption"] and b.get("percept") is not None}
    shared = [(b.get("shows") or name, b["status"]) for name, b in sorted(behaviours.items())
              if b.get("percept") in percepts and b.get("shows") != caption["caption"]]
    return [(caption["caption"], caption["status"])] + shared


def _still(made: dict, moment: str) -> str:
    lines = "".join(
        f'<br><span class="result {escape(status)}">{escape(MARKS.get(status, status))}</span> '
        f'{escape(sentence)}' for sentence, status in _captions(made, moment))
    return (f'<figure><img src="{escape(made["stills"][moment])}" '
            f'alt="{escape(made["name"])}: {escape(moment)}" loading="lazy">'
            f'<figcaption>{escape(moment)}{lines}</figcaption></figure>')


def scenario_capture(made: dict) -> str:
    """One scenario's capture: its clip, played on the page, its named stills (clock
    moments first, then the inspect stills), each with the captions and results of the
    behaviours it shows, the clip's link, last tick and screens. The Playtests tab shows a
    replay the same way. The clip is a release asset served as a download; a <video>
    plays it all the same, so it is embedded, with the first still as its poster and
    nothing fetched until it is played."""
    named = made.get("stills", {})
    order = [m for m in MOMENTS if m in named] + sorted(m for m in named if m not in MOMENTS)
    stills = "".join(_still(made, m) for m in order)
    first = named.get("first")
    poster = f'poster="{escape(first)}" ' if first else ""
    return (
        f'<div class="scenario"><h4>{escape(made["name"])}</h4>'
        f'<video controls preload="none" {poster}src="{escape(made["clip"])}"></video>'
        f'<div class="stills">{stills}</div>'
        f'<p><a href="{escape(made["clip"])}">Download clip</a> · last tick {made.get("last_tick", "–")}'
        f' · {made.get("screens", "–")} screens</p></div>'
    )


def _capture_block(c: dict) -> str:
    return (
        f'<div class="capture"><p class="when">{escape(c["date"][:10])} · '
        f'<code>{escape(c["commit"][:7])}</code> · <a href="{escape(c["run"])}">run</a></p>'
        f'{"".join(scenario_capture(made) for made in c["scenarios"])}</div>'
    )


def _pull(captures: list) -> str:
    first = captures[0]
    tags = " ".join(escape(tag) for tag in [first.get("type"), first.get("state"),
                                            *(first.get("areas") or [])] if tag)
    shown = "".join(_capture_block(c) for c in captures)
    return (
        f'<section class="pull"><h3><a href="{escape(first["url"])}">#{first["pr"]}</a> '
        f'{escape(first["title"])}</h3><p class="tags">{tags}</p>{shown}</section>'
    )


def _pulls(captures: list) -> str:
    pulls = {}
    for capture in captures:
        pulls.setdefault(capture["pr"], []).append(capture)
    return "".join(_pull(made) for made in pulls.values())


def _listing(captures: list) -> str:
    if not captures:
        return '<p class="empty">No captures yet.</p>'
    parts = []
    for milestone, group in milestone_groups(captures):
        parts.append(f'<h2>{escape(milestone)}</h2>' + _pulls(
            [c for c in group if c.get("display") != "folded"]))
        folded = [c for c in group if c.get("display") == "folded"]
        if folded:
            parts.append(f'<details class="history"><summary>History ({len(folded)})</summary>'
                         + _pulls(folded) + "</details>")
    return "".join(parts)


def pages(manifest: dict) -> dict:
    """{folder under the site: page} for the tab and every filter."""
    captures = manifest.get("captures") or []
    filters = filter_pages(captures)
    built = {"showcase": layout("Showcase", "showcase",
                                "<h1>Showcase</h1>" + _filters(filters, None) + _listing(captures))}
    for (facet, value), chosen in filters.items():
        title = f"Showcase: {facet} {value}"
        built[f"showcase/{facet}/{value}"] = layout(
            title, "showcase",
            f"<h1>{escape(title)}</h1>" + _filters(filters, (facet, value)) + _listing(chosen))
    return built
