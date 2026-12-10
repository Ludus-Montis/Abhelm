import json
import os
import unittest

from manifest import add_capture, close, filing, merge, new_record, shown_names

HERE = os.path.dirname(os.path.abspath(__file__))


def event(**changes):
    with open(os.path.join(HERE, "fixtures", "event.json"), encoding="utf-8") as f:
        pull = json.load(f)["pull_request"]
    pull.update(changes)
    return {"pull_request": pull}


def capture(commit, date, release="showcase-2026-12"):
    return {
        "commit": commit, "date": date, "release": release, "run": "r",
        "scenarios": [{
            "name": "s", "clip": f"https://x/{commit}.webm",
            "stills": {"first": f"https://x/{commit}-first.webp"},
        }],
    }


class Filing(unittest.TestCase):
    def test_the_record_carries_the_milestone_areas_and_type(self):
        self.assertEqual(filing(event()), {
            "pr": 42,
            "title": "feat(sim): wolves circle their prey",
            "url": "https://github.com/Ludus-Montis/abhelm/pull/42",
            "milestone": "Spec 0137: Know your enemy, seen",
            "areas": ["frontend", "sim"],
            "type": "feat",
        })

    def test_a_pr_without_a_milestone_or_conventional_title_has_none(self):
        got = filing(event(milestone=None, title="Wolves", labels=[]))
        self.assertIsNone(got["milestone"])
        self.assertIsNone(got["type"])
        self.assertEqual(got["areas"], [])


class Retention(unittest.TestCase):
    def test_an_open_pr_keeps_its_last_two_captures(self):
        record = new_record(event())
        removed = []
        for i in range(3):
            record, gone = add_capture(record, capture(f"c{i}", f"2026-12-0{i + 1}"))
            removed += gone
        self.assertEqual([c["commit"] for c in record["captures"]], ["c1", "c2"])
        self.assertEqual(removed, [("showcase-2026-12", "c0.webm"),
                                   ("showcase-2026-12", "c0-first.webp")])

    def test_a_recapture_of_a_commit_replaces_it(self):
        record, _ = add_capture(new_record(event()), capture("c0", "2026-12-01"))
        record, removed = add_capture(record, capture("c0", "2026-12-02"))
        self.assertEqual([c["date"] for c in record["captures"]], ["2026-12-02"])
        self.assertEqual(removed, [])

    def test_a_closed_pr_keeps_its_last_capture_and_refreshes_its_filing(self):
        record = new_record(event())
        for i in range(2):
            record, _ = add_capture(record, capture(f"c{i}", f"2026-12-0{i + 1}"))
        closing = event(merged=True, closed_at="2026-12-09T10:00:00Z",
                        milestone={"title": "Spec 0138: Renamed"})
        record, removed = close(record, closing)
        self.assertEqual(record["state"], "merged")
        self.assertEqual(record["closed_at"], "2026-12-09T10:00:00Z")
        self.assertEqual(record["milestone"], "Spec 0138: Renamed")
        self.assertEqual([c["commit"] for c in record["captures"]], ["c1"])
        self.assertEqual(len(removed), 2)


class Merge(unittest.TestCase):
    def test_the_manifest_lists_every_capture_newest_first_with_its_filing(self):
        a, _ = add_capture(new_record(event()), capture("a", "2026-12-01"))
        b, _ = add_capture(new_record(event(number=43, labels=[])), capture("b", "2026-12-02"))
        manifest = merge([a, b])
        self.assertEqual(manifest["version"], 1)
        self.assertEqual([c["commit"] for c in manifest["captures"]], ["b", "a"])
        self.assertEqual(manifest["captures"][1]["milestone"], "Spec 0137: Know your enemy, seen")
        self.assertEqual(manifest["captures"][1]["areas"], ["frontend", "sim"])
        self.assertEqual(manifest["captures"][0]["pr"], 43)


def showing(commit, date, *names):
    made = capture(commit, date)
    made["scenarios"][0]["behaviours"] = {n: {"status": "shown"} for n in names}
    return made


def record_of(*captures, pr=42):
    record = new_record(event(number=pr))
    record["captures"] = list(captures)
    return record


def display(manifest):
    return {c["commit"]: c["display"] for c in manifest["captures"]}


class Milestones(unittest.TestCase):
    def test_the_first_and_latest_showing_are_shown_and_those_between_fold(self):
        a, b, c = (showing(k, d, "0137/likened")
                   for k, d in (("aaaaaaa1", "2026-12-01"), ("bbbbbbb2", "2026-12-02"),
                                ("ccccccc3", "2026-12-03")))
        self.assertEqual(display(merge([record_of(a, b, c)])),
                         {"aaaaaaa1": "shown", "bbbbbbb2": "folded", "ccccccc3": "shown"})
        self.assertEqual(display(merge([record_of(a, b)])),
                         {"aaaaaaa1": "shown", "bbbbbbb2": "shown"})

    def test_a_capture_in_remove_folds_even_if_it_first_shows_a_behaviour(self):
        a = showing("aaaaaaa1", "2026-12-01", "0137/likened")
        b = showing("bbbbbbb2", "2026-12-02", "0137/likened")
        got = merge([record_of(a, b)], {"add": [], "remove": ["aaaaaaa"]})
        self.assertEqual(display(got)["aaaaaaa1"], "folded")

    def test_a_capture_in_add_is_shown_though_it_shows_nothing(self):
        a = showing("aaaaaaa1", "2026-12-01")
        self.assertEqual(display(merge([record_of(a)]))["aaaaaaa1"], "folded")
        got = merge([record_of(a)], {"add": ["aaaaaaa"], "remove": []})
        self.assertEqual(display(got)["aaaaaaa1"], "shown")

    def test_the_records_in_reverse_order_show_the_same_captures(self):
        a = showing("aaaaaaa1", "2026-12-01", "0137/likened")
        b = showing("bbbbbbb2", "2026-12-02", "0137/likened")
        c = showing("ccccccc3", "2026-12-03", "0137/likened")
        forward = merge([record_of(a, pr=1), record_of(b, pr=2), record_of(c, pr=3)])
        reverse = merge([record_of(c, pr=3), record_of(b, pr=2), record_of(a, pr=1)])
        self.assertEqual(display(forward), display(reverse))

    def test_only_shown_results_count(self):
        made = showing("aaaaaaa1", "2026-12-01", "0137/likened")
        made["scenarios"][0]["behaviours"]["0137/other"] = {"status": "not_shown"}
        self.assertEqual(shown_names(made), {"0137/likened"})


if __name__ == "__main__":
    unittest.main()
