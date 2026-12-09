"""Tests for run.py: the merge-time job that files a merged PR's open findings as follow-up
issues (spec 0057 step 5, Decision 0057-1), end to end against fake_client.py."""

import io
import re
import sys
import unittest
import unittest.mock
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(1, str(Path(__file__).resolve().parents[1] / "github"))
import labels
import run
import sync
from fake_client import FakeClient

ROOT = Path(__file__).resolve().parents[2]
REPO = "Ludus-Montis/Abhelm"
PR_URL = f"https://github.com/{REPO}/pull/61"
WORKFLOW = ROOT / ".github" / "workflows" / "review-followups.yml"

STEP_REVIEW = """### Step review (round 1): approve

| # | Severity | Where | Finding | Suggested fix |
|---|---|---|---|---|
| 1 | nit | `ci/x.py` | The `gather` order is untested. | Add a test that shuffles the input. |
| 2 | nit | `ci/y.py` | `title` cuts bytes, not characters. | Slice the string. |
"""

REPLIES = """### Replies
| Id | Response |
|---|---|
| S1.2 | Fixed in 1a2b3c4: it slices the string. |
"""

BODY = """## Summary
x

<!-- rubric-judge -->
{"verdict": "warn", "doubts": ["The marker assumes a PR number never changes."]}
<!-- /rubric-judge -->
"""


def merged_pr():
    """PR #61 closing #34 (milestone 5): open nit S1.1, closed nit S1.2, open doubt D1."""
    client = FakeClient()
    client.add_issue("Spec 0004 step 1", number=34, milestone={"number": 5, "title": "Spec 0004"})
    client.add_pull_request(
        61,
        PR_URL,
        BODY,
        comments=[
            {"html_url": f"{PR_URL}#issuecomment-1", "body": STEP_REVIEW, "created_at": "2026-01-01T00:00:00Z"},
            {"html_url": f"{PR_URL}#issuecomment-2", "body": REPLIES, "created_at": "2026-01-02T00:00:00Z"},
        ],
        closing=[{"number": 34, "milestone": {"number": 5, "title": "Spec 0004"}}],
    )
    return client


def quiet(function, *args, **kwargs):
    with redirect_stdout(io.StringIO()) as out:
        result = function(*args, **kwargs)
    return result, out.getvalue()


def follow_ups(client):
    return {n: r for n, r in client.records.items() if n != 34}


class RunTest(unittest.TestCase):
    def test_a_merged_pr_files_one_issue_per_open_finding(self):
        # Given a merged PR with one open nit, one closed nit and one open doubt
        client = merged_pr()
        # When the job runs
        quiet(run.apply, client, client, REPO, 61)
        # Then exactly two issues exist, each a sub-issue of #34 in its milestone
        filed = follow_ups(client)
        self.assertEqual(len(filed), 2)
        self.assertEqual(sorted(client.sub_issues), sorted((34, n) for n in filed))
        self.assertTrue(all(r["milestone"] == 5 for r in filed.values()))
        # with the labels of step 4: one type label each, and needs-triage
        self.assertEqual(
            sorted(tuple(r["labels"]) for r in filed.values()),
            [("doubt", "needs-triage"), ("tech-debt", "needs-triage")],
        )
        self.assertTrue(any("pr 61 nit S1.1" in r["body"] for r in filed.values()))
        self.assertTrue(any("pr 61 doubt D1" in r["body"] for r in filed.values()))

    def test_a_second_run_creates_no_new_issue(self):
        # Given the same PR, already run once
        client = merged_pr()
        quiet(run.apply, client, client, REPO, 61)
        before = dict(client.records)
        # When the job runs a second time
        quiet(run.apply, client, client, REPO, 61)
        # Then no new issue is created
        self.assertEqual(client.records, before)
        self.assertEqual(len(client.sub_issues), 2)

    def test_the_job_summary_has_one_line_per_created_issue(self):
        client = merged_pr()
        summary = io.StringIO()
        quiet(run.apply, client, client, REPO, 61, summary=summary)
        lines = [line for line in summary.getvalue().splitlines() if line.startswith("- ")]
        self.assertEqual(len(lines), 2)
        self.assertTrue(all("under #34" in line for line in lines))

    def test_dry_run_prints_the_plan_and_writes_nothing(self):
        # Given --dry-run
        client = merged_pr()
        before = dict(client.records)
        _, out = quiet(run.apply, client, client, REPO, 61, dry_run=True)
        # Then the plan is printed
        self.assertIn("Nit: The `gather` order is untested.", out)
        self.assertIn("Doubt: The marker assumes a PR number never changes.", out)
        self.assertIn("pr 61 nit S1.1", out)
        # and the fake client records no writes
        self.assertEqual(client.records, before)
        self.assertEqual(client.sub_issues, [])
        self.assertEqual(client.created_labels, [])

    def test_dry_run_is_parsed_from_the_command_line(self):
        self.assertEqual(run.arguments(["--dry-run", "--pr", "61"]), (True, 61))
        self.assertEqual(run.arguments([]), (False, None))

    def test_a_missing_token_is_named(self):
        with unittest.mock.patch.dict("os.environ", {}, clear=True):
            with self.assertRaisesRegex(SystemExit, "GITHUB_TOKEN"):
                run.main(["--dry-run", "--pr", "61"])


class WorkflowTest(unittest.TestCase):
    def test_a_pr_closed_without_merging_is_skipped(self):
        # Given a PR closed without merging, then the workflow's guard skips the job
        text = WORKFLOW.read_text(encoding="utf-8")
        self.assertRegex(text, r"pull_request:\s*\n\s*types:\s*\[closed\]")
        guards = re.findall(r"^\s*if:\s*(.+)$", text, re.MULTILINE)
        self.assertIn("github.event.pull_request.merged == true", guards)

    def test_the_workflow_writes_issues_and_reads_pull_requests(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        self.assertRegex(text, r"issues:\s*write")
        self.assertRegex(text, r"pull-requests:\s*read")


class LabelsTest(unittest.TestCase):
    def test_the_fixed_labels_hold_tech_debt_and_doubt_and_sync_creates_them(self):
        # Given labels.FIXED
        names = [name for name, _, _ in labels.FIXED]
        # Then it holds tech-debt and doubt
        self.assertIn("tech-debt", names)
        self.assertIn("doubt", names)
        # and a sync against the fake client creates both
        client = FakeClient()
        quiet(sync.apply, client, sync.Plan(labels=list(labels.FIXED)))
        self.assertIn("tech-debt", client.created_labels)
        self.assertIn("doubt", client.created_labels)


if __name__ == "__main__":
    unittest.main()
