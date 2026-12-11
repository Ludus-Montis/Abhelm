import contextlib
import io
import json
import os
import tempfile
import unittest

from behaviours import NOT_SHOWN, SHOWN, UNKNOWN, check_scenario, load_specs, main, matches

HERE = os.path.dirname(os.path.abspath(__file__))
SPECS = os.path.join(HERE, "..", "..", "specs")


def percept(**fields):
    return {"at": {"x": 1, "y": 2}, "tier": "kind", "subject": "rat", "facts": {}, **fields}


def view(*percepts):
    return {"percepts": list(percepts)}


def behaviour(identifier, expect, at=None, moment="last"):
    return {
        "id": identifier,
        "check": {
            "moment": moment,
            "select": {"in": "percepts", "where": {"at": at or {"x": 1, "y": 2}}},
            "expect": expect,
        },
    }


class Matches(unittest.TestCase):
    def test_objects_match_by_subset_lists_and_scalars_by_equality(self):
        self.assertTrue(matches({"a": 1, "b": {"c": 2, "d": 3}}, {"b": {"c": 2}}))
        self.assertTrue(matches({"l": ["x"]}, {"l": ["x"]}))
        self.assertFalse(matches({"l": ["x", "y"]}, {"l": ["x"]}))
        self.assertFalse(matches({"a": 1}, {"b": 1}))
        self.assertTrue(matches({"a": None}, {"a": None}))


class Checks(unittest.TestCase):
    def test_a_record_that_matches_is_shown(self):
        views = {"last": view(percept(facts={"trait:x": "seen"}))}
        specs = {"0001": [behaviour("a", {"facts": {"trait:x": "seen"}})]}
        self.assertEqual(check_scenario(["0001/a"], views, specs)["0001/a"]["status"], SHOWN)

    def test_a_mark_the_record_lacks_is_not_shown(self):
        views = {"last": view(percept())}
        specs = {"0001": [behaviour("a", {"facts": {"trait:x": "seen"}})]}
        self.assertEqual(check_scenario(["0001/a"], views, specs)["0001/a"]["status"], NOT_SHOWN)

    def test_a_missing_moment_or_record_is_not_shown(self):
        specs = {"0001": [behaviour("a", {}, at={"x": 9, "y": 9}), behaviour("b", {}, moment="key")]}
        result = check_scenario(["0001/a", "0001/b"], {"last": view(percept()), "key": None}, specs)
        self.assertEqual([r["status"] for r in result.values()], [NOT_SHOWN, NOT_SHOWN])

    def test_an_unknown_spec_or_id_names_the_spec_and_the_id(self):
        specs = {"0001": []}
        result = check_scenario(["0999/none", "0001/gone"], {}, specs)
        self.assertEqual(result["0999/none"]["status"], UNKNOWN)
        self.assertIn("0999", result["0999/none"]["reason"])
        self.assertIn("none", result["0999/none"]["reason"])
        self.assertIn("0001", result["0001/gone"]["reason"])
        self.assertIn("gone", result["0001/gone"]["reason"])

    def test_reversed_entries_and_shows_give_the_same_results(self):
        views = {"last": view(percept(subject="rat"))}
        entries = [behaviour("a", {"subject": "rat"}), behaviour("b", {"subject": "owl"})]
        forward = check_scenario(["0001/a", "0001/b"], views, {"0001": entries})
        backward = check_scenario(["0001/b", "0001/a"], views, {"0001": entries[::-1]})
        self.assertEqual(forward, backward)
        self.assertEqual(sorted(forward), list(forward))


class Selected(unittest.TestCase):
    def test_a_shown_result_gives_its_sentence_and_the_selected_percepts_index(self):
        views = {"last": view(percept(at={"x": 5, "y": 5}), percept(subject="rat"))}
        entry = behaviour("a", {"subject": "rat"})
        entry["shows"] = "A rat is seen"
        result = check_scenario(["0001/a"], views, {"0001": [entry]})["0001/a"]
        self.assertEqual((result["shows"], result["percept"]), ("A rat is seen", 1))

    def test_a_check_not_shown_or_not_at_the_last_moment_selects_no_percept(self):
        views = {"last": view(percept()), "key": view(percept())}
        specs = {"0001": [behaviour("a", {"subject": "owl"}), behaviour("b", {}, moment="key")]}
        result = check_scenario(["0001/a", "0001/b"], views, specs)
        self.assertNotIn("percept", result["0001/a"])
        self.assertNotIn("percept", result["0001/b"])


class Spec0137(unittest.TestCase):
    def test_the_three_behaviours_of_spec_0137_are_shown_by_its_recorded_view(self):
        with open(os.path.join(HERE, "fixtures", "views-know-your-enemy-seen.json"), encoding="utf-8") as f:
            views = json.load(f)
        shows = ["0137/recognised", "0137/likened", "0137/categorised"]
        results = check_scenario(shows, views, load_specs(SPECS))
        self.assertEqual({n: r["status"] for n, r in results.items()}, dict.fromkeys(shows, SHOWN))


class Spec0297(unittest.TestCase):
    def test_the_three_behaviours_of_spec_0297_are_shown_by_its_recorded_view(self):
        with open(os.path.join(HERE, "fixtures", "views-know-your-enemy-seen.json"), encoding="utf-8") as f:
            views = json.load(f)
        shows = ["0297/carried-keeps-held", "0297/described", "0297/category-described"]
        results = check_scenario(shows, views, load_specs(SPECS))
        self.assertEqual({n: r["status"] for n, r in results.items()}, dict.fromkeys(shows, SHOWN))


class Advisory(unittest.TestCase):
    """Checks are advisory (Decision 0275-1): a bad block or no view is `unknown`, not a crash."""

    def specs_dir(self, tmp, text):
        with open(os.path.join(tmp, "0001-x.md"), "w", encoding="utf-8") as f:
            f.write(text)
        return load_specs(tmp)

    def test_a_block_that_is_not_valid_json_makes_each_named_behaviour_unknown_with_the_reason(self):
        with tempfile.TemporaryDirectory() as tmp:
            specs = self.specs_dir(tmp, "```json behaviours\n[{not json\n```\n")
        results = check_scenario(["0001/a", "0001/b"], {}, specs)
        for name in ("0001/a", "0001/b"):
            self.assertEqual(results[name]["status"], UNKNOWN)
            self.assertIn("not valid JSON", results[name]["reason"])
            self.assertIn("0001", results[name]["reason"])

    def test_a_duplicate_id_is_unknown_with_the_reason_and_the_others_still_run(self):
        views = {"last": view(percept())}
        specs = {"0001": [behaviour("a", {"subject": "rat"}), behaviour("a", {"subject": "owl"}),
                          behaviour("b", {"subject": "rat"})]}
        results = check_scenario(["0001/a", "0001/b"], views, specs)
        self.assertEqual(results["0001/a"]["status"], UNKNOWN)
        self.assertIn("duplicate", results["0001/a"]["reason"])
        self.assertEqual(results["0001/b"]["status"], SHOWN)

    def test_a_missing_views_file_makes_each_behaviour_unknown_and_the_command_succeeds(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.specs_dir(tmp, "```json behaviours\n" + json.dumps([behaviour("a", {})]) + "\n```\n")
            scenario = os.path.join(tmp, "s.json")
            with open(scenario, "w", encoding="utf-8") as f:
                json.dump({"shows": ["0001/a"]}, f)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = main(["check", scenario, os.path.join(tmp, "views.json"), tmp])
        self.assertEqual(code, 0)
        result = json.loads(out.getvalue())["0001/a"]
        self.assertEqual(result["status"], UNKNOWN)
        self.assertIn("views.json", result["reason"])


class ShowcaseScenario(unittest.TestCase):
    def test_know_your_enemy_seen_shows_the_five_behaviours_its_recorded_view_proves(self):
        with open(os.path.join(HERE, "..", "..", "scenarios", "know-your-enemy-seen.json"), encoding="utf-8") as f:
            shows = json.load(f)["shows"]
        with open(os.path.join(HERE, "fixtures", "views-know-your-enemy-seen.json"), encoding="utf-8") as f:
            views = json.load(f)
        self.assertEqual(
            shows,
            [
                "0137/recognised",
                "0137/likened",
                "0137/categorised",
                "0275/seen-not-known",
                "0275/category-evidence",
                "0297/carried-keeps-held",
                "0297/described",
                "0297/category-described",
            ],
        )
        results = check_scenario(shows, views, load_specs(SPECS))
        self.assertEqual({n: r["status"] for n, r in results.items()}, dict.fromkeys(shows, SHOWN))


if __name__ == "__main__":
    unittest.main()
