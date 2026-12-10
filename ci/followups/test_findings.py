"""Tests for findings.py: every review finding on a merged PR, read from its step reviews,
Claude review, rubric-judge doubts and unresolved threads (spec 0057 step 1,
Decision 0057-2). The step-review and PR-body fixtures are copied verbatim from merged PRs."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import findings
from findings import DOUBT, NIT

FIXTURES = Path(__file__).resolve().parent / "fixtures"


def fixture(name):
    return (FIXTURES / name).read_text()


def comment(body, n=1):
    """An issue comment as the REST API gives it, reduced to what the parser reads."""
    return {"body": body, "html_url": f"https://github.com/o/r/pull/1#issuecomment-{n}"}


def step_review(rows, round_=1, last_column="Suggested fix"):
    table = "\n".join(rows)
    return (
        f"### Step review (round {round_}): approve\n\n"
        f"| # | Severity | Where | Finding | {last_column} |\n|---|---|---|---|---|\n{table}\n"
    )


def rubric_body(json_text):
    return f"## Summary\n\nx\n\n## Rubric verdict\n<!-- rubric-judge -->\n{json_text}\n<!-- /rubric-judge -->\n"


def ids(found):
    return [f.finding_id for f in found]


class StepReviewTest(unittest.TestCase):
    def test_pr61_step_review_yields_three_nits_with_their_cells(self):
        found = findings.parse_findings("", [comment(fixture("pr61-step-review.md"))], [])
        self.assertEqual(ids(found), ["S1.1", "S1.2", "S1.3"])
        self.assertEqual({f.type for f in found}, {NIT})
        self.assertTrue(all(f.source == findings.STEP_REVIEW for f in found))
        first = found[0]
        self.assertEqual(first.where, "`crates/abhelm-sim/src/resolution/mod.rs`")
        self.assertTrue(first.text.startswith("`gather` promises results"))
        self.assertTrue(first.fix.startswith("Add a test that gathers"))
        self.assertEqual(found[1].fix, "None needed.")
        self.assertEqual(first.link, "https://github.com/o/r/pull/1#issuecomment-1")
        self.assertFalse(any(f.unreadable for f in found))

    def test_a_doubt_row_is_a_doubt_and_a_must_row_a_nit(self):
        body = step_review(["| 1 | doubt | a | b | c |", "| 2 | must | a | b | c |"])
        found = findings.parse_findings("", [comment(body)], [])
        self.assertEqual([f.type for f in found], [DOUBT, NIT])

    def test_pr16_rounds_get_distinct_ids(self):
        comments = [
            comment(fixture("pr16-step-review-round1.md"), 1),
            comment(fixture("pr16-step-review-round2.md"), 2),
        ]
        found = findings.parse_findings("", comments, [])
        self.assertEqual(ids(found), ["S1.1", "S1.2", "S1.3", "S1.4", "S1.5", "S1.6", "S2.1", "S2.2", "S2.3"])
        self.assertEqual([f.type for f in found[:2]], [NIT, NIT])

    def test_pr56_and_pr87_reviews_and_bodies_parse_without_unreadable_findings(self):
        for pr in (56, 87):
            with self.subTest(pr=pr):
                found = findings.parse_findings(
                    fixture(f"pr{pr}-body.md"), [comment(fixture(f"pr{pr}-step-review.md"))], []
                )
                self.assertFalse([f.raw for f in found if f.unreadable])
                self.assertTrue([f for f in found if f.source == findings.STEP_REVIEW])

    def test_pr56_response_column_is_kept_as_the_rows_response(self):
        found = findings.parse_findings("", [comment(fixture("pr56-step-review.md"))], [])
        self.assertEqual(ids(found), ["S1.1", "S1.2", "S1.3", "S1.4"])
        self.assertTrue(found[0].response.startswith("Fixed in 8199093"))
        self.assertEqual(found[0].fix, "")

    def test_a_row_with_a_missing_cell_is_one_unreadable_finding_quoting_it(self):
        bad = "| 2 | nit | only three cells |"
        body = step_review(["| 1 | nit | a | b | c |", bad])
        found = findings.parse_findings("", [comment(body)], [])
        self.assertEqual(len(found), 2)
        unreadable = [f for f in found if f.unreadable]
        self.assertEqual(len(unreadable), 1)
        self.assertEqual(unreadable[0].raw, bad)
        self.assertEqual(unreadable[0].type, NIT)

    def test_pr247_step_reviews_without_a_table_yield_nothing(self):
        comments = [
            {"body": fixture(name), "html_url": f"https://github.com/o/r/pull/1#issuecomment-{n}"}
            for n, name in enumerate(("pr247-step-review-round1.md", "pr247-step-review-round2.md"))
        ]
        self.assertEqual(findings.parse_findings("", comments, []), [])

    def test_an_unknown_severity_is_unreadable(self):
        found = findings.parse_findings("", [comment(step_review(["| 1 | major | a | b | c |"]))], [])
        self.assertTrue(found[0].unreadable)

    def test_an_escaped_pipe_stays_inside_its_cell(self):
        body = step_review([r"| 1 | nit | a | uses `a \| b` | c |"])
        found = findings.parse_findings("", [comment(body)], [])
        self.assertFalse(found[0].unreadable)
        self.assertEqual(found[0].text, "uses `a | b`")


class ClaudeReviewTest(unittest.TestCase):
    def test_none_yields_no_findings(self):
        self.assertEqual(findings.parse_findings("", [comment(fixture("claude-review-none.md"))], []), [])

    def test_two_bullets_yield_nits_c1_and_c2(self):
        found = findings.parse_findings("", [comment(fixture("claude-review-two.md"))], [])
        self.assertEqual(ids(found), ["C1", "C2"])
        self.assertEqual({f.type for f in found}, {NIT})
        self.assertTrue(found[0].text.startswith("`ci/followups/findings.py:40`"))

    def test_a_comment_without_the_marker_is_not_a_claude_review(self):
        text = fixture("claude-review-two.md").replace(findings.CLAUDE_REVIEW_MARKER, "")
        self.assertEqual(findings.parse_findings("", [comment(text)], []), [])


class RubricJudgeTest(unittest.TestCase):
    def test_two_doubts_yield_d1_and_d2(self):
        body = rubric_body('```json\n{"verdict": "warn", "doubts": ["first", "second"]}\n```')
        found = findings.parse_findings(body, [], [])
        self.assertEqual(ids(found), ["D1", "D2"])
        self.assertEqual({f.type for f in found}, {DOUBT})
        self.assertEqual([f.text for f in found], ["first", "second"])

    def test_empty_markers_yield_nothing(self):
        body = "x\n<!-- rubric-judge --><!-- /rubric-judge -->\n"
        self.assertEqual(findings.parse_findings(body, [], []), [])

    def test_invalid_json_is_one_unreadable_finding(self):
        body = rubric_body('```json\n{"doubts": [\n```')
        found = findings.parse_findings(body, [], [])
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].unreadable)
        self.assertIn('{"doubts": [', found[0].raw)

    def test_na_or_an_empty_fence_yields_nothing(self):
        for raw in ("N/A: a design round.", "`", "```\n```", "n/a"):
            with self.subTest(raw=raw):
                self.assertEqual(findings.parse_findings(rubric_body(raw), [], []), [])

    def test_pr183_na_block_yields_nothing(self):
        self.assertEqual(findings.parse_findings(fixture("pr183-rubric-judge.md"), [], []), [])

    def test_pr189_prose_after_the_json_fence_still_yields_its_doubt(self):
        found = findings.parse_findings(fixture("pr189-rubric-judge.md"), [], [])
        self.assertEqual(ids(found), ["D1"])
        self.assertFalse(found[0].unreadable)
        self.assertIn("body_plan and size are optional", found[0].text)

    def test_pr87_body_yields_its_three_doubts(self):
        found = findings.parse_findings(fixture("pr87-body.md"), [], [])
        self.assertEqual(ids(found), ["D1", "D2", "D3"])


class ThreadTest(unittest.TestCase):
    def test_only_the_unresolved_thread_is_a_finding_linked_to_its_url(self):
        threads = [
            {"id": "T_a", "isResolved": True, "body": "done", "url": "https://x/a"},
            {"id": "T_b", "isResolved": False, "body": "still open", "url": "https://x/b"},
        ]
        found = findings.parse_findings("", [], threads)
        self.assertEqual(len(found), 1)
        self.assertEqual((found[0].source, found[0].type), (findings.THREAD, NIT))
        self.assertEqual((found[0].text, found[0].link), ("still open", "https://x/b"))
        self.assertIsNone(found[0].finding_id)


class OrderTest(unittest.TestCase):
    def test_reversed_comments_and_threads_give_the_same_findings(self):
        comments = [
            comment(fixture("pr16-step-review-round1.md"), 1),
            comment(fixture("claude-review-two.md"), 2),
            comment(fixture("pr16-step-review-round2.md"), 3),
        ]
        threads = [
            {"id": "T_a", "isResolved": False, "body": "a", "url": "https://x/a"},
            {"id": "T_b", "isResolved": False, "body": "b", "url": "https://x/b"},
        ]
        body = fixture("pr87-body.md")
        forward = findings.parse_findings(body, comments, threads)
        backward = findings.parse_findings(body, comments[::-1], threads[::-1])
        self.assertEqual(forward, backward)


if __name__ == "__main__":
    unittest.main()
