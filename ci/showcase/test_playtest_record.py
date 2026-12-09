"""The playtest record (spec 0003 step 12): the agent playtester's recorded scripts,
replayed through the showcase capture, each with its playtest report."""
import json
import os
import tempfile
import unittest

from entry import prefix, scenario_entry
from playtest_record import record, removed

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = "https://github.com/Ludus-Montis/abhelm/releases/download/playtests"


def replay(name="wolf-den", sha="0123456789abcdef"):
    with open(os.path.join(HERE, "fixtures", "capture.json"), encoding="utf-8") as f:
        made = json.load(f)
    made["scenario"] = name
    entry = scenario_entry(made, BASE, prefix("playtest", sha, name))
    return {"commit": sha, "date": "2026-12-09T00:00:00Z", "release": "playtests",
            "run": "https://example.invalid/run/1", "scenarios": [entry]}


class Record(unittest.TestCase):
    def test_a_playtest_replay_is_named_for_the_playtester_not_a_pr(self):
        self.assertEqual(prefix("playtest", "0123456789abcdef", "wolf-den"),
                         "playtest-0123456-wolf-den")

    def test_each_replay_carries_its_clip_and_its_report(self):
        with tempfile.TemporaryDirectory() as folder:
            with open(os.path.join(folder, "wolf-den.md"), "w", encoding="utf-8") as f:
                f.write("Learned: wolves flee fire.\n")
            made = record(replay(), folder)
        self.assertEqual(made["version"], 1)
        self.assertEqual(made["commit"], "0123456789abcdef")
        [playtest] = made["playtests"]
        self.assertEqual(playtest["name"], "wolf-den")
        self.assertEqual(playtest["clip"], f"{BASE}/playtest-0123456-wolf-den.webm")
        self.assertEqual(playtest["report"], "Learned: wolves flee fire.\n")

    def test_a_script_without_a_report_says_so(self):
        with tempfile.TemporaryDirectory() as folder:
            [playtest] = record(replay(), folder)["playtests"]
        self.assertIsNone(playtest["report"])

    def test_the_last_record_s_assets_are_let_go_unless_kept(self):
        with tempfile.TemporaryDirectory() as folder:
            old = record(replay(sha="aaaaaaa0"), folder)
            new = record(replay(sha="bbbbbbb0"), folder)
            self.assertIn("playtest-aaaaaaa-wolf-den.webm", removed(old, new))
            self.assertNotIn("playtest-bbbbbbb-wolf-den.webm", removed(old, new))
            self.assertEqual(removed(new, new), [])


if __name__ == "__main__":
    unittest.main()
