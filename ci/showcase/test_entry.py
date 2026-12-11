import json
import os
import unittest

from entry import HOLD_FRAMES, assets, frames, prefix, scenario_entry, stills

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = "https://github.com/Ludus-Montis/abhelm/releases/download/showcase-2026-12"


def capture(inspect_screens=None, screen_digests=None, **moments):
    with open(os.path.join(HERE, "fixtures", "capture.json"), encoding="utf-8") as f:
        made = json.load(f)
    made["moments"].update(moments)
    if inspect_screens is not None:
        made["inspect_screens"] = inspect_screens
    if screen_digests is not None:
        made["screen_digests"] = screen_digests
    return made


def screen(index):
    return f"screen{index:08d}.ppm"


class Entry(unittest.TestCase):
    def test_the_prefix_names_the_pr_its_short_head_and_the_scenario(self):
        self.assertEqual(prefix(42, "0123456789abcdef", "two-wolves"), "pr42-0123456-two-wolves")

    def test_a_still_is_cut_at_each_capture_moments_screen(self):
        self.assertEqual(
            stills(capture()),
            [("first", screen(0)), ("key", screen(0)), ("midpoint", screen(5)), ("last", screen(10))],
        )

    def test_the_clip_is_the_clock_screens_then_each_inspect_screen_held(self):
        clock = [screen(i) for i in range(11)]
        held = [f"inspect{i:02d}.ppm" for i in range(3) for _ in range(HOLD_FRAMES)]
        self.assertEqual(frames(capture(inspect_screens=3)), clock + held)

    def test_each_inspect_screen_has_a_still_after_the_clock_moments(self):
        self.assertEqual(
            stills(capture(inspect_screens=3))[4:],
            [("inspect00", "inspect00.ppm"), ("inspect01", "inspect01.ppm"), ("inspect02", "inspect02.ppm")],
        )

    def test_without_inspect_screens_the_clip_and_stills_are_the_clock_screens(self):
        for made in (capture(), capture(inspect_screens=0)):
            self.assertEqual(frames(made), [screen(i) for i in range(11)])
            self.assertEqual([m for m, _ in stills(made)], ["first", "key", "midpoint", "last"])

    def test_the_assets_name_the_inspect_stills_after_the_clock_ones(self):
        made = scenario_entry(capture(inspect_screens=2, key=None), BASE, "p")
        self.assertEqual(
            assets(made),
            ["p.webm", "p-first.webp", "p-midpoint.webp", "p-last.webp", "p-inspect00.webp", "p-inspect01.webp"],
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

    def test_the_entry_lists_the_behaviours_results_when_there_are_any(self):
        results = {"0137/likened": {"status": "shown"}}
        self.assertEqual(scenario_entry(capture(), BASE, "p", results)["behaviours"], results)
        self.assertNotIn("behaviours", scenario_entry(capture(), BASE, "p"))


DIGESTS = ["a", "a", "a", "a", "a", "b", "b", "b", "b", "b", "b"]


def results(**by_name):
    return {n: {"status": s, "shows": f"{n} shown", "percept": i} for n, (s, i) in by_name.items()}


KNOWN = {"0137/recognised": ("shown", 0), "0137/likened": ("shown", 1),
         "0275/seen-not-known": ("shown", 1), "0137/categorised": ("shown", 2),
         "0275/category-evidence": ("not_shown", 2)}


class KnowYourEnemy(unittest.TestCase):
    def test_the_rats_and_snakes_stills_list_every_behaviour_they_show(self):
        from behaviours import check_scenario, load_specs
        root = os.path.join(HERE, "..", "..")
        with open(os.path.join(root, "scenarios", "know-your-enemy-seen.json"), encoding="utf-8") as f:
            shows = json.load(f)["shows"]
        with open(os.path.join(HERE, "fixtures", "views-know-your-enemy-seen.json"), encoding="utf-8") as f:
            views = json.load(f)
        found = check_scenario(shows, views, load_specs(os.path.join(root, "specs")))
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        listed = scenario_entry(made, BASE, "p", found)["captions"]
        self.assertEqual(list(listed), ["recognised", "screenshot01", "screenshot02"])
        self.assertEqual(sum(len(c) for c in listed.values()), len(shows))
        self.assertTrue(all(c["status"] == "shown" for lines in listed.values() for c in lines))
        self.assertEqual(len(listed["recognised"]), 1)


class Named(unittest.TestCase):
    def test_a_clock_still_equal_to_the_one_before_it_is_left_out(self):
        made = capture(screen_digests=DIGESTS)
        self.assertEqual([m for m, _ in stills(made)], ["first", "midpoint"])
        made = capture(screen_digests=["a"] * 11)
        self.assertEqual([m for m, _ in stills(made)], ["first"])

    def test_without_digests_every_clock_still_stays(self):
        self.assertEqual([m for m, _ in stills(capture())], ["first", "key", "midpoint", "last"])

    def test_a_behaviour_names_the_inspect_still_of_the_percept_it_selected(self):
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        found = stills(made, results(**{"0137/likened": ("shown", 1)}))
        self.assertEqual(found, [("first", screen(0)), ("inspect00", "inspect00.ppm"),
                                 ("likened", "inspect01.ppm"), ("inspect02", "inspect02.ppm")])

    def test_a_still_showing_one_behaviour_is_named_after_it(self):
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        found = results(**{"0137/recognised": ("shown", 0), "0137/likened": ("shown", 1),
                           "0137/categorised": ("shown", 2)})
        self.assertEqual([m for m, _ in stills(made, found)],
                         ["first", "recognised", "likened", "categorised"])

    def test_a_still_showing_several_behaviours_is_named_screenshot_and_its_inspect_index(self):
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        found = results(**KNOWN)
        self.assertEqual([m for m, _ in stills(made, found)],
                         ["first", "recognised", "screenshot01", "screenshot02"])
        self.assertEqual([f for _, f in stills(made, found)][1:],
                         ["inspect00.ppm", "inspect01.ppm", "inspect02.ppm"])

    def test_a_several_behaviour_still_lists_every_behaviour_in_name_order(self):
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        found = scenario_entry(made, BASE, "p", results(**KNOWN))
        self.assertEqual(found["captions"]["screenshot01"], [
            {"caption": "0137/likened shown", "status": "shown"},
            {"caption": "0275/seen-not-known shown", "status": "shown"}])
        self.assertEqual([c["caption"] for c in found["captions"]["screenshot02"]],
                         ["0137/categorised shown", "0275/category-evidence shown"])
        self.assertEqual(len(found["captions"]["recognised"]), 1)
        self.assertIn("screenshot01", found["stills"])

    def test_reversed_behaviours_give_the_same_stills_names_and_captions(self):
        made = capture(inspect_screens=3, screen_digests=["a"] * 11)
        forward = results(**KNOWN)
        backward = dict(reversed(list(forward.items())))
        self.assertEqual(stills(made, forward), stills(made, backward))
        self.assertEqual(scenario_entry(made, BASE, "p", forward)["captions"],
                         scenario_entry(made, BASE, "p", backward)["captions"])

    def test_an_unknown_behaviour_is_not_a_still_and_the_entry_still_builds(self):
        found = scenario_entry(capture(), BASE, "p", {"0001/x": {"status": "unknown", "reason": "r"}})
        self.assertEqual(found["captions"], {})
        self.assertEqual(found["behaviours"]["0001/x"]["status"], "unknown")

    def test_the_clip_still_holds_each_inspect_screen_by_its_file(self):
        held = frames(capture(inspect_screens=2))[11:]
        self.assertEqual(held[0], "inspect00.ppm")
        self.assertEqual(held[-1], "inspect01.ppm")

    def test_a_named_still_is_captioned_with_its_sentence_and_result(self):
        made = capture(inspect_screens=2, screen_digests=["a"] * 11)
        found = scenario_entry(made, BASE, "p", results(**{"0137/likened": ("shown", 0)}))
        self.assertEqual(found["captions"], {"likened": [{"caption": "0137/likened shown", "status": "shown"}]})
        self.assertIn("likened", found["stills"])
        self.assertEqual(assets(found)[-1], "p-inspect01.webp")

    def test_a_behaviour_with_no_percept_has_no_still_and_no_caption(self):
        found = scenario_entry(capture(), BASE, "p", {"0137/x": {"status": "not_shown"}})
        self.assertEqual(found["captions"], {})


if __name__ == "__main__":
    unittest.main()
