"""The Playtests tab (spec 0003 step 12): the last replay of each of the agent playtester's
recorded command scripts, from the playtest record (`ci/showcase/playtest_record.py`), shown as
the Showcase tab shows a scenario's capture, each with its playtest report (what it learned,
where it got stuck) rendered as a devlog entry is."""
from html import escape

from devlog_tab import markdown
from page import layout
from showcase_tab import scenario_capture


def _playtest(made: dict) -> str:
    report = made.get("report")
    shown = markdown(report) if report else '<p class="empty">No report.</p>'
    return (f'<section class="playtest">{scenario_capture(made)}'
            f'<div class="report">{shown}</div></section>')


def pages(record: dict) -> dict:
    """{folder under the site: page}: the tab's one page."""
    playtests = record.get("playtests") or []
    if not playtests:
        body = '<p class="empty">No playtests yet.</p>'
    else:
        body = (f'<p class="when">{escape(record["date"][:10])} · '
                f'<code>{escape(record["commit"][:7])}</code> · '
                f'<a href="{escape(record["run"])}">run</a></p>'
                + "".join(_playtest(made) for made in playtests))
    return {"playtests": layout("Playtests", "playtests", "<h1>Playtests</h1>" + body)}
