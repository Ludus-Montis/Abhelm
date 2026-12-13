"""Tests for cascade_report.py: a merged or closed step PR is reported on its cascade record
(spec 0410 step 2, Decision 0410-1)."""

import contextlib
import io
import sys
import unittest
import urllib.error
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cascade_report
from fake_client import FakeClient

PR_URL = "https://github.com/o/r/pull/50"


def step_issue(client, number, step_id, blocks=()):
    body = f"A step.\n\n<!-- github-sync: step {step_id} -->\n"
    client.add_issue("Step", body, labels=["implementation"], number=number)
    client.blocking[number] = list(blocks)


def record(client, number, state="open", wake=None):
    body = "**State:** running\n"
    if wake:
        body += f"**Wake:** {wake}\n"
    client.add_issue("Cascade", body, labels=["cascade"], number=number)
    client.records[number]["state"] = state


class ReportTest(unittest.TestCase):
    def setUp(self):
        self.client = FakeClient()
        self.client.add_pull_request(50, PR_URL, body="Does it.\n\nCloses #11\n")
        record(self.client, 20)
        step_issue(self.client, 11, "0410-2", blocks=[20])

    def run_report(self, action="closed", merged=True):
        return cascade_report.report(self.client, 50, action, merged)

    def test_a_merged_step_pr_is_reported_on_the_record(self):
        self.run_report()
        self.assertEqual(self.client.comments, [(20, f"Step 2: merged — {PR_URL}")])

    def test_a_pr_closed_unmerged_is_reported_as_such(self):
        self.run_report(merged=False)
        self.assertEqual(self.client.comments, [(20, f"Step 2: closed unmerged — {PR_URL}")])

    def test_a_pr_that_closes_no_step_issue_comments_nothing(self):
        self.client.pulls[50]["pull"]["body"] = "No issue."
        self.run_report()
        self.assertEqual(self.client.comments, [])

    def test_a_step_issue_blocking_no_open_record_comments_nothing(self):
        self.client.records[20]["state"] = "closed"
        self.run_report()
        self.assertEqual(self.client.comments, [])

    def test_a_step_issue_blocking_a_non_cascade_issue_comments_nothing(self):
        record(self.client, 21)
        self.client.records[21]["labels"] = ["chore"]
        self.client.blocking[11] = [21]
        self.run_report()
        self.assertEqual(self.client.comments, [])

    def test_a_step_issue_blocking_two_records_comments_on_each(self):
        record(self.client, 21)
        self.client.blocking[11] = [20, 21]
        self.run_report()
        self.assertEqual({number for number, _ in self.client.comments}, {20, 21})

    def test_a_second_run_posts_nothing(self):
        self.run_report()
        self.run_report()
        self.assertEqual(len(self.client.comments), 1)

    def test_ready_for_review_posts_no_record_comment(self):
        self.run_report(action="ready_for_review", merged=False)
        self.assertEqual(self.client.comments, [])

    def test_a_closed_issue_without_a_sync_marker_is_not_a_step(self):
        self.client.add_issue("Plain", "no marker", number=12)
        self.client.blocking[12] = [20]
        self.client.pulls[50]["pull"]["body"] = "Closes #12"
        self.run_report()
        self.assertEqual(self.client.comments, [])


INBOX_URL = "https://github.com/o/r/pull/99"


class InboxTest(unittest.TestCase):
    """The inbox PR is the coordinator's wake (spec 0410 step 3, Decision 0410-2)."""

    def setUp(self):
        self.client = FakeClient()
        self.client.add_pull_request(50, PR_URL, body="Does it.\n\nCloses #11\n")
        record(self.client, 20, wake=INBOX_URL)
        step_issue(self.client, 11, "0410-2", blocks=[20])

    def inbox(self):
        return [body for number, body in self.client.comments if number == 99]

    def test_a_step_pr_marked_ready_is_reported_on_the_inbox_pr(self):
        cascade_report.report(self.client, 50, "ready_for_review", False)
        self.assertEqual(self.inbox(), [f"Step 2: ready — {PR_URL}"])

    def test_a_merged_step_pr_is_reported_on_the_inbox_pr_and_the_record(self):
        cascade_report.report(self.client, 50, "closed", True)
        self.assertEqual(self.inbox(), [f"Step 2: merged — {PR_URL}"])
        self.assertIn((20, f"Step 2: merged — {PR_URL}"), self.client.comments)

    def test_a_ready_pr_posts_nothing_on_the_record(self):
        cascade_report.report(self.client, 50, "ready_for_review", False)
        self.assertEqual([n for n, _ in self.client.comments], [99])

    def test_a_second_run_posts_nothing_more_on_the_inbox_pr(self):
        cascade_report.report(self.client, 50, "ready_for_review", False)
        cascade_report.report(self.client, 50, "ready_for_review", False)
        self.assertEqual(len(self.inbox()), 1)

    def test_a_record_with_no_wake_has_no_inbox_comment(self):
        self.client.records[20]["body"] = "**State:** running\n"
        cascade_report.report(self.client, 50, "ready_for_review", False)
        self.assertEqual(self.client.comments, [])

    def test_a_wake_that_is_not_a_pr_link_is_ignored(self):
        self.client.records[20]["body"] = "**Wake:** trig_abc\n"
        cascade_report.report(self.client, 50, "ready_for_review", False)
        self.assertEqual(self.client.comments, [])

    def test_a_refused_inbox_comment_does_not_fail_the_report(self):
        real = self.client.comment

        def refuse_inbox(number, body):
            if number == 99:
                raise urllib.error.HTTPError(INBOX_URL, 403, "Forbidden", {}, None)
            real(number, body)

        self.client.comment = refuse_inbox
        with contextlib.redirect_stdout(io.StringIO()) as out:
            cascade_report.report(self.client, 50, "closed", True)
        self.assertIn((20, f"Step 2: merged — {PR_URL}"), self.client.comments)
        self.assertIn("comment refused (403)", out.getvalue())

    def test_an_inbox_error_other_than_a_refusal_still_fails(self):
        def broken(number, body):
            raise urllib.error.HTTPError(INBOX_URL, 500, "Server Error", {}, None)

        self.client.comment = broken
        with self.assertRaises(urllib.error.HTTPError):
            cascade_report.report(self.client, 50, "ready_for_review", False)

    def test_an_unrelated_action_posts_nothing(self):
        cascade_report.report(self.client, 50, "opened", False)
        self.assertEqual(self.client.comments, [])


if __name__ == "__main__":
    unittest.main()
