import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path

from comment import FOOTER, MARKER, body, failed, main

RUN = "https://github.com/Ludus-Montis/abhelm/actions/runs/1"
SITE = "https://ludus-montis.github.io/Abhelm/showcase/"


def made(name, stills=("first", "key", "midpoint", "last")):
    return {
        "name": name,
        "clip": f"https://x/{name}.webm",
        "stills": {m: f"https://x/{name}-{m}.webp" for m in stills},
        "last_tick": 300,
        "screens": 11,
    }


CAPTURE = {
    "commit": "0123456789abcdef",
    "run": RUN,
    "scenarios": [made("core-tech-two-wolves"), made("lone-wolf", ("first", "midpoint", "last"))],
}


class Comment(unittest.TestCase):
    def test_the_comment_shows_a_row_per_scenario(self):
        text = body(CAPTURE, SITE)
        self.assertTrue(text.startswith(MARKER))
        rows = [line for line in text.splitlines() if line.startswith("| `")]
        self.assertEqual(len(rows), 2)
        self.assertIn("![key](https://x/core-tech-two-wolves-key.webp)", rows[0])
        self.assertNotIn("-key.webp", rows[1])
        self.assertIn("[clip](https://x/lone-wolf.webm)", rows[1])

    def test_a_row_shows_every_still_in_the_entry_order(self):
        stills = ("first", "key", "midpoint", "last", "inspect00", "inspect01")
        row = [line for line in body({**CAPTURE, "scenarios": [made("seen", stills)]}, SITE)
               .splitlines() if line.startswith("| `")][0]
        shown = [row.index(f"![{m}](") for m in stills]
        self.assertEqual(shown, sorted(shown))

    def test_each_captioned_still_shows_its_caption_and_a_shown_or_not_shown_mark(self):
        seen = made("seen", ("first", "likened"))
        seen["captions"] = {"screenshot01": [{"caption": "A rat is likened", "status": "shown"},
                                             {"caption": "No owl", "status": "not_shown"}]}
        text = body({**CAPTURE, "scenarios": [seen]}, SITE)
        self.assertIn("✅ A rat is likened", text)
        self.assertIn("❌ No owl", text)
        self.assertIn("`screenshot01`", text)

    def test_the_comment_links_the_run_and_the_showcase_tab_and_ends_with_the_footer(self):
        text = body(CAPTURE, SITE)
        self.assertIn(RUN, text)
        self.assertIn(SITE, text)
        self.assertIn("0123456", text)
        self.assertTrue(text.rstrip().endswith(FOOTER.rstrip()))

    def test_a_capture_failure_says_so_and_leaves_the_checks(self):
        text = failed(RUN, "0123456789abcdef")
        self.assertTrue(text.startswith(MARKER))
        self.assertIn("capture failed", text)
        self.assertIn(RUN, text)
        self.assertIn("checks are unchanged", text)


RAT = {
    "at": {"x": 18, "y": 3},
    "tier": "kind",
    "subject": "rat",
    "truth": {
        "kind": "giant_rat",
        "size": 0.7,
        "traits": ["carries_sickness", "furred"],
        "parts": {"head": 1, "heart": 1},
        "seen": ["trait:furred", "part:head"],
    },
}
TRUTH = {"core-tech-two-wolves": {"moments": {"last": {"tick": 300, "percepts": [RAT]}}}}


class Truth(unittest.TestCase):
    """Spec 0275 step 4: a collapsed belief-versus-truth table per scenario with a truth."""

    def test_a_scenario_with_truth_gets_a_collapsed_table_of_its_last_moment(self):
        text = body(CAPTURE, SITE, TRUTH)
        self.assertEqual(text.count("<details>"), 1)
        self.assertIn("<summary>Belief and truth: <code>core-tech-two-wolves</code>", text)
        row = [line for line in text.splitlines() if line.startswith("| (18, 3)")][0]
        self.assertIn("kind `rat`", row)
        self.assertIn("`giant_rat`", row)
        self.assertIn("furred (seen)", row)
        self.assertIn("carries_sickness", row)
        self.assertNotIn("carries_sickness (seen)", row)
        self.assertIn("heart 1", row)
        self.assertNotIn("heart 1 (seen)", row)
        self.assertIn("head 1 (seen)", row)
        self.assertIn("0.7", row)

    def test_without_truth_there_is_no_table(self):
        self.assertNotIn("<details>", body(CAPTURE, SITE))

    def test_the_command_reads_the_truth_beside_the_capture(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            (folder / "capture.json").write_text(json.dumps(CAPTURE))
            (folder / "truth.json").write_text(json.dumps(TRUTH))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(main(["body", str(folder / "capture.json"), SITE]), 0)
        self.assertIn("`giant_rat`", out.getvalue())


if __name__ == "__main__":
    unittest.main()
