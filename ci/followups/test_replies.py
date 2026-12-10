"""Tests for replies.py: which review findings are still open once the reply tables and
`Response` columns are folded in (spec 0057 step 2, Decision 0057-2). The PR #56 and #61
fixtures are copied verbatim from merged PRs."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import findings
import replies
from findings import DOUBT, NIT, Finding

FIXTURES = Path(__file__).resolve().parent / "fixtures"
REVIEW_LINK = "https://github.com/o/r/pull/1#issuecomment-1"


def fixture(name):
    return (FIXTURES / name).read_text()


def comment(body, n=1, created_at="2026-01-01T00:00:00Z", updated_at=None):
    """An issue comment as the REST API gives it, reduced to what the fold reads."""
    return {
        "body": body,
        "html_url": f"https://github.com/o/r/pull/1#issuecomment-{n}",
        "created_at": created_at,
        "updated_at": updated_at or created_at,
    }


def reply_table(*rows):
    lines = "\n".join(f"| {finding_id} | {response} |" for finding_id, response in rows)
    return f"### Replies\n\n| Id | Response |\n|---|---|\n{lines}\n"


def nit(finding_id, fix="Do it.", source=findings.STEP_REVIEW):
    return Finding(source, finding_id, NIT, f"Finding {finding_id}", REVIEW_LINK, fix=fix)


def doubt(finding_id):
    return Finding(findings.RUBRIC_JUDGE, finding_id, DOUBT, f"Doubt {finding_id}")


def open_ids(found):
    return [f.finding_id for f in found if not f.unreadable]


class ReplyTableTests(unittest.TestCase):
    def test_fixed_and_kept_close_and_later_leaves_open(self):
        found = [nit("S1.1"), nit("S1.2"), nit("S1.3")]
        table = reply_table(
            ("S1.1", "Fixed in abc1234"),
            ("S1.2", "Kept: spec 0004 step 1 says so"),
            ("S1.3", "Later: needs the scheduler"),
        )
        self.assertEqual(open_ids(replies.open_findings(found, [comment(table, 2)])), ["S1.3"])

    def test_recorded_in_closes_a_doubt_and_no_reply_leaves_one_open(self):
        found = [doubt("D1"), doubt("D2")]
        table = reply_table(("D1", "Recorded in spec 0004 step 4"))
        open_ = replies.open_findings(found, [comment(table, 2)])
        self.assertEqual(open_ids(open_), ["D2"])
        self.assertEqual(open_[0].type, DOUBT)

    def test_none_needed_with_no_reply_is_closed(self):
        found = [nit("S1.1"), nit("S1.2", fix="None needed.")]
        self.assertEqual(open_ids(replies.open_findings(found, [])), ["S1.1"])

    def test_a_reply_reopens_a_none_needed_finding(self):
        found = [nit("S1.2", fix="None needed.")]
        table = reply_table(("S1.2", "Later: worth a look after all"))
        self.assertEqual(open_ids(replies.open_findings(found, [comment(table, 2)])), ["S1.2"])

    def test_the_latest_reply_by_created_at_wins_in_either_list_order(self):
        found = [nit("C1", source=findings.CLAUDE_REVIEW)]
        later = comment(reply_table(("C1", "Later: after step 3")), 2, "2026-01-02T00:00:00Z")
        fixed = comment(reply_table(("C1", "Fixed in def5678")), 3, "2026-01-03T00:00:00Z")
        self.assertEqual(replies.open_findings(found, [later, fixed]), [])
        self.assertEqual(replies.open_findings(found, [fixed, later]), [])

    def test_a_closing_reply_to_an_id_no_review_has_files_nothing(self):
        for response in ("Fixed in abc1234", "Kept: as the spec says", "Recorded in spec 1 step 2"):
            with self.subTest(response=response):
                table = reply_table(("S9.9", response))
                self.assertEqual(replies.open_findings([], [comment(table, 2)]), [])

    def test_a_later_reply_to_an_id_no_review_has_is_an_open_finding_quoting_it(self):
        table = reply_table(("S9.9", "Later: no title holds multi-byte text yet."), ("D1", "Later: ask the owner."))
        open_ = replies.open_findings([], [comment(table, 2)])
        self.assertEqual(
            [(f.finding_id, f.type, f.unreadable) for f in open_], [("D1", DOUBT, False), ("S9.9", NIT, False)]
        )
        self.assertEqual(open_[1].text, "Later: no title holds multi-byte text yet.")

    def test_the_latest_reply_to_an_id_no_review_has_decides(self):
        later = comment(reply_table(("S9.9", "Later: not yet")), 2, "2026-01-02T00:00:00Z")
        fixed = comment(reply_table(("S9.9", "Fixed in abc1234")), 3, "2026-01-03T00:00:00Z")
        self.assertEqual(replies.open_findings([], [fixed, later]), [])

    def test_a_reply_with_no_known_word_to_an_id_no_review_has_is_unreadable(self):
        table = reply_table(("S9.9", "Done"))
        open_ = replies.open_findings([], [comment(table, 2)])
        self.assertEqual(len(open_), 1)
        self.assertTrue(open_[0].unreadable)
        self.assertIn("S9.9", open_[0].raw)

    def test_pr247_reply_tables_leave_only_the_later_reply(self):
        comments = [
            comment(fixture(name), n, f"2026-01-0{n}T00:00:00Z")
            for n, name in enumerate(
                ("pr247-step-review-round1.md", "pr247-replies-round1.md", "pr247-step-review-round2.md"), start=1
            )
        ]
        found = findings.parse_findings("", comments, [])
        open_ = replies.open_findings(found, comments)
        self.assertEqual([(f.finding_id, f.unreadable) for f in open_], [("S2.4", False)])

    def test_a_bare_fixed_closes_a_finding(self):
        for response in ("Fixed", "Fixed: PR body deduplicated.", "**Fixed** by the rename"):
            with self.subTest(response=response):
                table = reply_table(("S1.1", response))
                self.assertEqual(replies.open_findings([nit("S1.1")], [comment(table, 2)]), [])

    def test_a_word_that_only_starts_with_fixed_is_unreadable(self):
        table = reply_table(("S1.1", "Fixedness unclear"))
        open_ = replies.open_findings([nit("S1.1")], [comment(table, 2)])
        self.assertTrue(open_[0].unreadable)

    def test_a_response_with_no_known_word_is_an_unreadable_finding_quoting_it(self):
        table = reply_table(("S1.1", "Done"))
        open_ = replies.open_findings([nit("S1.1")], [comment(table, 2)])
        self.assertEqual(len(open_), 1)
        self.assertTrue(open_[0].unreadable)
        self.assertEqual(open_[0].finding_id, "S1.1")
        self.assertIn("Done", open_[0].raw)

    def test_a_later_good_reply_closes_a_finding_after_an_unreadable_one(self):
        first = comment(reply_table(("S1.1", "Done")), 2, "2026-01-02T00:00:00Z")
        second = comment(reply_table(("S1.1", "Fixed in abc1234")), 3, "2026-01-03T00:00:00Z")
        self.assertEqual(replies.open_findings([nit("S1.1")], [second, first]), [])

    def test_threads_and_unreadable_findings_stay_open(self):
        thread = Finding(findings.THREAD, None, NIT, "x", "https://github.com/o/r/pull/1#r1")
        broken = findings.unreadable(findings.STEP_REVIEW, "| 4 | nit |", REVIEW_LINK, "S1.4")
        table = reply_table(("S1.4", "Fixed in abc1234"))
        self.assertEqual(replies.open_findings([thread, broken], [comment(table, 2)]), [broken, thread])

    def test_a_table_under_another_heading_is_not_a_reply_table(self):
        body = "### Notes\n\n| Id | Response |\n|---|---|\n| S1.1 | Fixed in abc1234 |\n"
        self.assertEqual(open_ids(replies.open_findings([nit("S1.1")], [comment(body, 2)])), ["S1.1"])


class ReplyTieTests(unittest.TestCase):
    AT = "2026-01-02T00:00:00Z"

    def test_a_disagreeing_tie_keeps_the_later_comment_and_shows_both(self):
        found = [nit("S1.1")]
        later_ = comment(reply_table(("S1.1", "Later: after step 3")), 9, self.AT)
        fixed = comment(reply_table(("S1.1", "Fixed in def5678")), 10, self.AT)
        for comments in ([later_, fixed], [fixed, later_]):
            self.assertEqual(replies.open_findings(found, comments), [])
            (tie,) = replies.reply_ties(found, comments)
            self.assertEqual(tie.finding_id, "S1.1")
            self.assertEqual(tie.accepted.response, "Fixed in def5678")
            self.assertEqual([r.response for r in tie.others], ["Later: after step 3"])

    def test_replies_at_different_times_or_agreeing_are_no_tie(self):
        found = [nit("S1.1"), nit("S1.2")]
        comments = [
            comment(reply_table(("S1.1", "Later: x")), 2, "2026-01-01T00:00:00Z"),
            comment(reply_table(("S1.1", "Fixed in abc1234"), ("S1.2", "Kept: y")), 3, self.AT),
            comment(reply_table(("S1.2", "Kept: y")), 4, self.AT),
        ]
        self.assertEqual(replies.reply_ties(found, comments), [])


class MergedPrTests(unittest.TestCase):
    def test_pr61_none_needed_rows_close_and_s1_1_stays_open(self):
        comments = [comment(fixture("pr61-step-review.md"))]
        found = findings.parse_findings("", comments, [])
        self.assertEqual(open_ids(replies.open_findings(found, comments)), ["S1.1"])

    def test_pr56_fixed_in_responses_close_their_rows(self):
        comments = [comment(fixture("pr56-step-review.md"), updated_at="2026-01-05T00:00:00Z")]
        found = findings.parse_findings("", comments, [])
        open_ = replies.open_findings(found, comments)
        closed = {f.finding_id for f in found} - {f.finding_id for f in open_}
        self.assertLessEqual({"S1.1", "S1.2", "S1.3"}, closed)
        # Row 4's Response, "No change needed", starts with none of the four words.
        self.assertEqual([(f.finding_id, f.unreadable) for f in open_], [("S1.4", True)])

    def test_pr16_a_reply_to_one_round_leaves_the_other_rounds_row_open(self):
        comments = [
            comment(fixture("pr16-step-review-round1.md"), 1),
            comment(fixture("pr16-step-review-round2.md"), 2),
        ]
        found = findings.parse_findings("", comments, [])
        replied = comments + [comment(reply_table(("S1.1", "Fixed in abc1234")), 3, "2026-01-09T00:00:00Z")]
        before = set(open_ids(replies.open_findings(found, comments)))
        after = set(open_ids(replies.open_findings(found, replied)))
        self.assertIn("S2.1", before & after)
        self.assertEqual(before - after, {"S1.1"} & before)


if __name__ == "__main__":
    unittest.main()
