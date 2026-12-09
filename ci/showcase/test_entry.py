import json
import os
import unittest

from entry import assets, prefix, scenario_entry, stills

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = "https://github.com/Ludus-Montis/abhelm/releases/download/showcase-2026-12"


def capture(**moments):
    with open(os.path.join(HERE, "fixtures", "capture.json"), encoding="utf-8") as f:
        made = json.load(f)
    made["moments"].update(moments)
    return made


class Entry(unittest.TestCase):
    def test_the_prefix_names_the_pr_its_short_head_and_the_scenario(self):
        self.assertEqual(prefix(42, "0123456789abcdef", "two-wolves"), "pr42-0123456-two-wolves")

    def test_a_still_is_cut_at_each_capture_moments_screen(self):
        self.assertEqual(
            stills(capture()),
            [("first", 0), ("key", 0), ("midpoint", 5), ("last", 10)],
        )

    def test_a_moment_without_a_screen_has_no_still(self):
        self.assertEqual([m for m, _ in stills(capture(key=None))], ["first", "midpoint", "last"])

    def test_the_entry_names_the_clip_the_stills_and_the_run(self):
        made = scenario_entry(capture(key=None), BASE, "pr42-0123456-core-tech-two-wolves")
        self.assertEqual(made["name"], "core-tech-two-wolves")
        self.assertEqual(made["seed"], 7)
        self.assertEqual(made["last_tick"], 300)
        self.assertEqual(made["screens"], 11)
        self.assertEqual(made["clip"], f"{BASE}/pr42-0123456-core-tech-two-wolves.webm")
        self.assertEqual(sorted(made["stills"]), ["first", "last", "midpoint"])
        self.assertEqual(made["last_screen"], "tick 300\nstopped: the script's last tick")

    def test_the_assets_are_the_clip_then_the_stills(self):
        made = scenario_entry(capture(key=None), BASE, "p")
        self.assertEqual(assets(made), ["p.webm", "p-first.webp", "p-midpoint.webp", "p-last.webp"])


if __name__ == "__main__":
    unittest.main()
