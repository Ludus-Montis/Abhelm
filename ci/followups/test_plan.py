"""Tests for plan.py: the follow-up issues a merged PR's open findings call for
(spec 0057 step 4, Decision 0057-1)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import findings
import plan
import replies
from findings import DOUBT, NIT, Finding

PR_URL = "https://github.com/Ludus-Montis/Abhelm/pull/61"
COMMENT_URL = f"{PR_URL}#issuecomment-2"
THREAD_URL = f"{PR_URL}#discussion_r7"


def issue(number, milestone=None):
    """A closing issue as `pr_filing` reads it: its number and milestone."""
    return {"number": number, "milestone": {"number": milestone, "title": f"M{milestone}"} if milestone else None}


def pull_request(*closing, number=61):
    return {
        "number": number,
        "html_url": f"https://github.com/Ludus-Montis/Abhelm/pull/{number}",
        "closing": list(closing),
    }


S1_1 = Finding(
    findings.STEP_REVIEW,
    "S1.1",
    NIT,
    "The `gather` order is untested. A shuffled input would show it.",
    COMMENT_URL,
    "| 1 | nit | … |",
    where="`ci/x.py:12`",
    fix="Add a test that shuffles the input.",
)
D2 = Finding(findings.RUBRIC_JUDGE, "D2", DOUBT, "Ties between same-timestamp replies may need a rule later.")
C1 = Finding(findings.CLAUDE_REVIEW, "C1", NIT, "Rename `x` to `count`.", COMMENT_URL, "- Rename `x` to `count`.")
THREAD = Finding(findings.THREAD, None, NIT, "Why not a set here?", THREAD_URL, "Why not a set here?")


class PlanFollowUps(unittest.TestCase):
    def test_open_nit_is_one_tech_debt_issue_under_the_triggering_issue(self):
        [planned] = plan.plan_follow_ups(pull_request(issue(34, milestone=2)), [S1_1], set())
        self.assertEqual(planned.marker, "pr 61 nit S1.1")
        self.assertTrue(planned.title.startswith("Nit: The `gather` order is untested."))
        self.assertNotIn("shuffled", planned.title)
        self.assertEqual(planned.labels, ("tech-debt", "needs-triage"))
        self.assertEqual(planned.parent, 34)
        self.assertEqual(planned.milestone, 2)
        self.assertIn("<!-- review-followup: pr 61 nit S1.1 -->", planned.body)
        self.assertIn(PR_URL, planned.body)
        self.assertIn(COMMENT_URL, planned.body)
        self.assertIn("#34", planned.body)
        self.assertIn(S1_1.text, planned.body)

    def test_open_doubt_is_labelled_doubt_never_tech_debt(self):
        [planned] = plan.plan_follow_ups(pull_request(issue(34)), [D2], set())
        self.assertEqual(planned.labels, ("doubt", "needs-triage"))
        self.assertTrue(planned.title.startswith("Doubt: "))
        self.assertIn("<!-- review-followup: pr 61 doubt D2 -->", planned.body)
        self.assertIn(PR_URL, planned.body)  # a PR-body block links the PR itself

    def test_first_closing_issue_is_the_parent_and_the_others_are_named(self):
        [planned] = plan.plan_follow_ups(pull_request(issue(34, 2), issue(35, 3)), [S1_1], set())
        self.assertEqual(planned.parent, 34)
        self.assertEqual(planned.milestone, 2)
        self.assertIn("#35", planned.body)

    def test_pr_closing_nothing_has_no_parent_and_no_milestone(self):
        [planned] = plan.plan_follow_ups(pull_request(), [S1_1], set())
        self.assertIsNone(planned.parent)
        self.assertIsNone(planned.milestone)
        self.assertIn(PR_URL, planned.body)

    def test_existing_marker_is_not_planned_again(self):
        planned = plan.plan_follow_ups(pull_request(issue(34)), [S1_1, C1], {"pr 61 nit S1.1"})
        self.assertEqual([p.marker for p in planned], ["pr 61 nit C1"])

    def test_unreadable_finding_is_a_nit_quoting_its_raw_text(self):
        raw = "| 4 | blocker | `x` | ``` odd ``` |"
        broken = findings.unreadable(findings.STEP_REVIEW, raw, COMMENT_URL, "S1.4")
        [planned] = plan.plan_follow_ups(pull_request(issue(34)), [broken], set())
        self.assertEqual(planned.labels, ("tech-debt", "needs-triage"))
        self.assertTrue(planned.title.startswith("Nit: "))
        self.assertIn("could not be read", planned.body.lower())
        self.assertIn(raw, planned.body)
        self.assertTrue(planned.marker.startswith("pr 61 nit S1.4"))

    def test_unreadable_findings_without_an_id_get_distinct_stable_markers(self):
        one = findings.unreadable(findings.RUBRIC_JUDGE, "{not json")
        two = findings.unreadable(findings.CLAUDE_REVIEW, "stray line", COMMENT_URL)
        first = plan.plan_follow_ups(pull_request(), [one, two], set())
        again = plan.plan_follow_ups(pull_request(), [two, one], set())
        self.assertEqual(len({p.marker for p in first}), 2)
        self.assertEqual(first, again)

    def test_findings_sharing_a_marker_each_get_their_own(self):
        bad = findings.unreadable(replies.REPLY, "| S9.9 | Done |", COMMENT_URL, "S9.9")
        planned = plan.plan_follow_ups(pull_request(), [bad, bad, bad], set())
        markers = [p.marker for p in planned]
        self.assertEqual(len(set(markers)), 3)
        self.assertEqual(markers, sorted(markers))
        again = plan.plan_follow_ups(pull_request(), [bad, bad, bad], {markers[0]})
        self.assertEqual([p.marker for p in again], markers[1:])

    def test_thread_is_known_by_its_thread_id(self):
        [planned] = plan.plan_follow_ups(pull_request(issue(34)), [THREAD], set())
        self.assertEqual(planned.marker, "pr 61 nit discussion_r7")
        self.assertIn(THREAD_URL, planned.body)

    def test_title_is_at_most_80_characters(self):
        long = Finding(findings.CLAUDE_REVIEW, "C2", NIT, "word " * 40, COMMENT_URL)
        [planned] = plan.plan_follow_ups(pull_request(), [long], set())
        self.assertLessEqual(len(planned.title), 80)
        self.assertTrue(planned.title.startswith("Nit: word word"))

    def test_pr_61_fixture_plans_one_nit_for_s1_1(self):
        review = {
            "body": (Path(__file__).resolve().parent / "fixtures" / "pr61-step-review.md").read_text(),
            "html_url": COMMENT_URL,
        }
        still_open = replies.open_findings(findings.parse_findings("", [review], []), [review])
        planned = plan.plan_follow_ups(pull_request(issue(34, milestone=2)), still_open, set())
        self.assertEqual([p.marker for p in planned], ["pr 61 nit S1.1"])
        self.assertEqual((planned[0].parent, planned[0].milestone), (34, 2))

    def test_same_findings_in_reversed_order_give_the_same_plan(self):
        found = [S1_1, D2, C1, THREAD]
        forward = plan.plan_follow_ups(pull_request(issue(34, 2)), found, set())
        backward = plan.plan_follow_ups(pull_request(issue(34, 2)), list(reversed(found)), set())
        self.assertEqual(forward, backward)
        self.assertEqual([p.marker for p in forward], sorted(p.marker for p in forward))


if __name__ == "__main__":
    unittest.main()
