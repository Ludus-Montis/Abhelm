import unittest

from comment import FOOTER, MARKER, body, failed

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

    def test_a_row_shows_every_still_in_its_entrys_order(self):
        stills = ("first", "key", "midpoint", "last", "inspect00", "inspect01")
        row = [line for line in body({**CAPTURE, "scenarios": [made("seen", stills)]}, SITE)
               .splitlines() if line.startswith("| `")][0]
        shown = [row.index(f"![{m}](") for m in stills]
        self.assertEqual(shown, sorted(shown))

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


if __name__ == "__main__":
    unittest.main()
