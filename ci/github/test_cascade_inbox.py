"""Tests for cascade_inbox.py: a finished cascade's inbox PR is closed by GitHub, not by the
owner (spec 0410 step 3, Decision 0410-2)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cascade_inbox
from fake_client import FakeClient

INBOX = "https://github.com/o/r/pull/99"


class InboxCloseTest(unittest.TestCase):
    def setUp(self):
        self.client = FakeClient()
        self.client.heads[99] = "chore/cascade-inbox-20"

    def record(self, state="done", wake=INBOX, labels=("cascade",)):
        body = f"**State:** {state}\n" + (f"**Wake:** {wake}\n" if wake else "")
        self.client.add_issue("Cascade", body, labels=list(labels), number=20)

    def test_a_done_record_closes_its_inbox_pr_and_deletes_its_branch(self):
        self.record()
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [99])
        self.assertEqual(self.client.deleted_branches, ["chore/cascade-inbox-20"])

    def test_a_running_record_keeps_its_inbox_pr(self):
        self.record(state="running")
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [])

    def test_a_paused_record_keeps_its_inbox_pr(self):
        self.record(state="paused on usage limit until 18:00")
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [])

    def test_a_record_with_no_wake_closes_nothing(self):
        self.record(wake=None)
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [])

    def test_an_issue_without_the_cascade_label_closes_nothing(self):
        self.record(labels=("chore",))
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [])

    def test_a_wake_that_is_not_an_inbox_branch_is_never_closed(self):
        self.record()
        self.client.heads[99] = "feature/real-work"
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [])
        self.assertEqual(self.client.deleted_branches, [])

    def test_a_second_run_changes_nothing_more(self):
        self.record()
        cascade_inbox.close_inbox(self.client, 20)
        cascade_inbox.close_inbox(self.client, 20)
        self.assertEqual(self.client.closed_pulls, [99])


if __name__ == "__main__":
    unittest.main()
