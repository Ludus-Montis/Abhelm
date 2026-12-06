"""Tests for the devlog entry skeleton: every gathered source item is cited with a link."""

import importlib.util
import json
import unittest
from datetime import date
from pathlib import Path

MODULE = Path(__file__).with_name("devlog_entry.py")
spec = importlib.util.spec_from_file_location("devlog_entry", MODULE)
devlog_entry = importlib.util.module_from_spec(spec)
spec.loader.exec_module(devlog_entry)

SEARCH_RESULT = {
    "items": [
        {
            "number": 12,
            "title": "feat(sim): resolve timed actions",
            "html_url": "https://github.com/Ludus-Montis/abhelm/pull/12",
        },
        {
            "number": 15,
            "title": "fix(glyph): keep the cursor on the map",
            "html_url": "https://github.com/Ludus-Montis/abhelm/pull/15",
        },
    ]
}


class FixedSource:
    section = "Decisions"

    def __init__(self, citations):
        self.citations = citations

    def gather(self, since):
        return self.citations


class DevlogEntryTests(unittest.TestCase):
    def test_merged_pulls_since_the_last_entry_are_each_cited_with_a_link(self):
        pulls = devlog_entry.MergedPullsSource(
            search=lambda since: json.dumps(SEARCH_RESULT)
        )
        entry = devlog_entry.draft_entry("Timed actions", date(2026, 12, 1), [pulls])
        self.assertIn(
            "[#12 feat(sim): resolve timed actions](https://github.com/Ludus-Montis/abhelm/pull/12)",
            entry,
        )
        self.assertIn(
            "[#15 fix(glyph): keep the cursor on the map](https://github.com/Ludus-Montis/abhelm/pull/15)",
            entry,
        )

    def test_every_section_appears_even_without_a_source(self):
        entry = devlog_entry.draft_entry("Quiet fortnight", date(2026, 12, 1), [])
        for heading in devlog_entry.SECTIONS:
            self.assertIn(f"## {heading}\n", entry)
        self.assertIn("<!-- owner:", entry)

    def test_each_source_fills_its_own_section(self):
        decisions = FixedSource(
            [
                devlog_entry.Citation(
                    "0012-1 Ticks are 0.1 s", "docs/decisions/0012-1-tick-length.md"
                )
            ]
        )
        entry = devlog_entry.draft_entry("Ticks", date(2026, 12, 1), [decisions])
        section = entry.split("## Decisions\n", 1)[1].split("\n## ", 1)[0]
        self.assertIn(
            "[0012-1 Ticks are 0.1 s](docs/decisions/0012-1-tick-length.md)", section
        )

    def test_added_decisions_are_cited_with_a_link_that_resolves_from_the_devlog(self):
        added = "docs/decisions/0012-1-tick-length.md\ndocs/decisions/INDEX.md\n"
        decisions = devlog_entry.DecisionsSource(added_paths=lambda since: added)
        entry = devlog_entry.draft_entry("Ticks", date(2026, 12, 1), [decisions])
        self.assertIn(
            "[0012-1-tick-length](https://github.com/Ludus-Montis/abhelm/blob/main/docs/decisions/0012-1-tick-length.md)",
            entry,
        )
        self.assertNotIn("INDEX", entry)


if __name__ == "__main__":
    unittest.main()
