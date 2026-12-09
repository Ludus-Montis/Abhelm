"""The Playtests tab (spec 0003 step 12): each replay of a recorded playtest script, with its
clip, stills and playtest report."""
import os
import tempfile
import unittest

from build import build

BASE = "https://github.com/Ludus-Montis/abhelm/releases/download/playtests"
RECORD = {
    "version": 1, "commit": "0123456789abcdef", "date": "2026-12-09T00:00:00Z",
    "release": "playtests", "run": "https://example.invalid/run/1",
    "playtests": [{
        "name": "wolf-den", "seed": 7, "clip": f"{BASE}/playtest-0123456-wolf-den.webm",
        "stills": {"first": f"{BASE}/playtest-0123456-wolf-den-first.webp"},
        "last_tick": 300, "screens": 11, "last_screen": "tick 300",
        "report": "## Learned\n\nWolves **flee** fire.\n\n## Stuck\n\n- the river <crossing>\n",
    }],
}


def playtests_page(record):
    with tempfile.TemporaryDirectory() as out:
        build(out, {"version": 1, "captures": []}, [], [], record)
        with open(os.path.join(out, "playtests", "index.html"), encoding="utf-8") as f:
            return f.read()


class Playtests(unittest.TestCase):
    def test_a_replayed_script_shows_its_clip_and_report(self):
        page = playtests_page(RECORD)
        self.assertIn("wolf-den", page)
        self.assertIn(f'href="{BASE}/playtest-0123456-wolf-den.webm"', page)
        self.assertIn(f'src="{BASE}/playtest-0123456-wolf-den-first.webp"', page)
        self.assertIn("<strong>flee</strong>", page)
        self.assertIn("the river &lt;crossing&gt;", page)

    def test_a_replay_without_a_report_says_so(self):
        record = dict(RECORD, playtests=[dict(RECORD["playtests"][0], report=None)])
        self.assertIn("No report", playtests_page(record))

    def test_no_record_says_there_are_no_playtests_yet(self):
        self.assertIn("No playtests yet", playtests_page({}))

    def test_the_tab_is_linked_from_every_page(self):
        self.assertIn('href="/Abhelm/playtests/"', playtests_page({}))


if __name__ == "__main__":
    unittest.main()
