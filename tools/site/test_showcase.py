"""The Showcase tab (spec 0003 step 8; Decision 0075-2): built from the showcase manifest,
each PR's captures under its milestone ("Unfiled" without one), one page a filter."""
import os
import tempfile
import unittest

from build import build
from showcase_tab import filter_pages, milestone_groups


def capture(pr, *, milestone=None, areas=(), kind="feat", state="open", date="2026-12-09T10:00:00Z"):
    return {
        "pr": pr,
        "title": f"{kind}(sim): change {pr}",
        "state": state,
        "url": f"https://github.com/Ludus-Montis/abhelm/pull/{pr}",
        "milestone": milestone,
        "areas": list(areas),
        "type": kind,
        "commit": f"{pr:07d}abcdef",
        "date": date,
        "release": "showcase-2026-12",
        "run": "https://github.com/Ludus-Montis/abhelm/actions/runs/1",
        "scenarios": [{
            "name": "two-wolves",
            "clip": f"https://example.test/pr{pr}-two-wolves.webm",
            "stills": {m: f"https://example.test/pr{pr}-two-wolves-{m}.webp"
                       for m in ("first", "midpoint", "last")},
            "last_tick": 990,
            "screens": 31,
        }],
    }


def with_behaviours(made, display="shown"):
    """<made> with `know-your-enemy-seen`'s named stills, captions and behaviours."""
    base = "https://example.test/pr-know"
    scenario = dict(made["scenarios"][0], stills={
        "first": f"{base}-first.webp", "recognised": f"{base}-recognised.webp",
        "screenshot02": f"{base}-screenshot02.webp"},
        captions={
            "recognised": [{"caption": "A wolf is recognised", "status": "shown"}],
            "screenshot02": [
                {"caption": "The pup is likened to a wolf", "status": "not_shown"},
                {"caption": "It is categorised as a canid", "status": "shown"}]},
        behaviours={
            "0137/recognised": {"shows": "A wolf is recognised", "status": "shown", "percept": 0},
            "0137/likened": {"shows": "The pup is likened to a wolf", "status": "not_shown", "percept": 2},
            "0137/categorised": {"shows": "It is categorised as a canid", "status": "shown", "percept": 2}})
    return dict(made, display=display, scenarios=[scenario])


def built(captures):
    """The site built from a manifest of <captures>: {relative path: text}."""
    with tempfile.TemporaryDirectory() as out:
        build(out, {"version": 1, "captures": captures}, [], [])
        pages = {}
        for root, _, files in os.walk(out):
            for name in files:
                path = os.path.join(root, name)
                with open(path, encoding="utf-8") as f:
                    pages[os.path.relpath(path, out)] = f.read()
        return pages


class EmptyManifest(unittest.TestCase):
    def test_empty_manifest_says_there_are_no_captures_yet(self):
        page = built([])[os.path.join("showcase", "index.html")]
        self.assertIn("No captures yet", page)


class PublishedCapture(unittest.TestCase):
    def test_published_capture_shows_its_clip_and_stills_under_its_pr_and_milestone(self):
        page = built([capture(7, milestone="Spec 0137: Know your enemy, seen")])[
            os.path.join("showcase", "index.html")]
        milestone = page.index("Spec 0137: Know your enemy, seen")
        pr = page.index("#7")
        self.assertLess(milestone, pr)
        self.assertIn('href="https://example.test/pr7-two-wolves.webm"', page)
        for moment in ("first", "midpoint", "last"):
            self.assertIn(f'src="https://example.test/pr7-two-wolves-{moment}.webp"', page)
        self.assertGreater(page.index("pr7-two-wolves.webm"), pr)

    def test_clip_plays_on_the_page_with_its_first_still_as_poster(self):
        page = built([capture(7)])[os.path.join("showcase", "index.html")]
        self.assertIn(
            '<video controls preload="none" '
            'poster="https://example.test/pr7-two-wolves-first.webp" '
            'src="https://example.test/pr7-two-wolves.webm">', page)

    def test_pr_without_milestone_is_unfiled(self):
        groups = milestone_groups([capture(3), capture(4, milestone="Spec 0004: Core tech")])
        self.assertEqual([name for name, _ in groups], ["Spec 0004: Core tech", "Unfiled"])
        self.assertEqual([c["pr"] for c in dict(groups)["Unfiled"]], [3])

    def test_a_milestones_prs_read_newest_first(self):
        groups = milestone_groups([
            capture(5, milestone="M", date="2026-12-08T12:00:00Z"),
            capture(9, milestone="M", date="2026-12-09T12:00:00Z"),
            capture(5, milestone="M", date="2026-12-07T12:00:00Z"),
        ])
        self.assertEqual([c["pr"] for c in dict(groups)["M"]], [9, 5, 5])
        self.assertEqual([c["date"][:10] for c in dict(groups)["M"]],
                         ["2026-12-09", "2026-12-08", "2026-12-07"])

    def test_html_in_a_title_is_escaped(self):
        risky = capture(8)
        risky["title"] = "feat: <script>alert(1)</script>"
        page = built([risky])[os.path.join("showcase", "index.html")]
        self.assertNotIn("<script>alert", page)
        self.assertIn("&lt;script&gt;", page)


class Filters(unittest.TestCase):
    def setUp(self):
        self.captures = [
            capture(1, areas=["sim"], kind="feat"),
            capture(2, areas=["perception"], kind="fix", state="merged"),
            capture(3, areas=["sim", "perception"], kind="fix"),
        ]

    def test_area_filter_shows_only_prs_with_that_area_label(self):
        page = built(self.captures)[os.path.join("showcase", "area", "perception", "index.html")]
        self.assertNotIn("pull/1\"", page)
        self.assertIn("pull/2\"", page)
        self.assertIn("pull/3\"", page)

    def test_type_filter_shows_only_prs_of_that_type(self):
        page = built(self.captures)[os.path.join("showcase", "type", "feat", "index.html")]
        self.assertIn("pull/1\"", page)
        self.assertNotIn("pull/2\"", page)
        self.assertNotIn("pull/3\"", page)

    def test_state_filter_shows_only_prs_in_that_state(self):
        pages = filter_pages(self.captures)
        self.assertEqual([c["pr"] for c in pages[("state", "merged")]], [2])

    def test_every_filter_is_linked_from_the_tab(self):
        page = built(self.captures)[os.path.join("showcase", "index.html")]
        for link in ("area/sim/", "area/perception/", "type/feat/", "type/fix/",
                     "state/open/", "state/merged/"):
            self.assertIn(f'href="/Abhelm/showcase/{link}"', page)


class NamedStills(unittest.TestCase):
    def page(self, *captures):
        return built(list(captures))[os.path.join("showcase", "index.html")]

    def test_shown_capture_lists_each_named_still_with_its_caption_and_result(self):
        page = self.page(with_behaviours(capture(7)))
        self.assertIn("<figcaption>recognised", page)
        self.assertIn('class="result shown">shown</span> A wolf is recognised', page)
        for text in ("A wolf is recognised", "The pup is likened to a wolf",
                     "pr-know-recognised.webp"):
            self.assertIn(text, page)
        self.assertIn("not shown", page)

    def test_a_still_showing_several_behaviours_lists_each_with_its_mark(self):
        self.assertIn("It is categorised as a canid", self.page(with_behaviours(capture(7))))

    def test_inspect_stills_appear_on_the_tab(self):
        self.assertIn("pr-know-screenshot02.webp", self.page(with_behaviours(capture(7))))

    def test_folded_capture_is_inside_details_and_shown_one_is_not(self):
        shown = with_behaviours(capture(7, date="2026-12-09T10:00:00Z"))
        folded = with_behaviours(capture(8, date="2026-12-08T10:00:00Z"), display="folded")
        page = self.page(shown, folded)
        details = page.index("<details")
        self.assertLess(page.index("#7"), details)
        self.assertGreater(page.index("#8"), details)
        self.assertLess(page.index("#8"), page.index("</details>"))


if __name__ == "__main__":
    unittest.main()

