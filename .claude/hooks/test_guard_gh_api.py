"""Tests for the guard_gh_api hook, run as the harness runs it."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

HOOK = Path(__file__).with_name("guard_gh_api.py")
R = "repos/Ludus-Montis/abhelm"


def run_command(command: str) -> subprocess.CompletedProcess:
    event = {"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": command}}
    return subprocess.run(
        [sys.executable, str(HOOK)], input=json.dumps(event), text=True, capture_output=True, check=False
    )


class GuardGhApiTests(unittest.TestCase):
    def assert_allowed(self, commands):
        for command in commands:
            with self.subTest(command=command):
                result = run_command(command)
                self.assertEqual(result.returncode, 0, result.stderr)

    def assert_blocked(self, commands):
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(run_command(command).returncode, 2)

    def test_reads_are_allowed(self):
        self.assert_allowed([
            f"gh api {R}/pulls/12",
            f"gh api -X GET search/code -f q='spec repo:Ludus-Montis/abhelm' --jq .total_count",
            f"gh api --paginate {R}/issues --jq '.[].number'",
            "git status && gh api user",
            f"gh api '{R}/pulls/12/files?per_page=100' --jq '.[] | select(.filename==\"a\") | .patch'",
            f"gh api '{R}/issues?state=open&labels=needs-triage&per_page=100' --jq '.[] | \"\\(.number) \\(.title)\"'",
            "echo no gh here",
        ])

    def test_workflow_writes_are_allowed(self):
        self.assert_allowed([
            f"gh api {R}/pulls -f title='feat: x' -f head=feature/x -f base=main -f body=b",
            f"gh api -X PATCH {R}/pulls/12 -f body='new body'",
            f"gh api {R}/issues -f title=t -f body=b -f 'labels[]=question'",
            f"gh api {R}/issues/12/comments -f body=hi",
            f"gh api {R}/issues/12/labels -f 'labels[]=needs-triage'",
            f"gh api -X POST {R}/pulls/12/ccr/ready_for_review",
            f"gh api -X POST {R}/actions/runs/99/rerun-failed-jobs",
            f"gh api -X DELETE {R}/issues/12/labels/needs-triage",
        ])

    def test_owner_actions_are_blocked(self):
        self.assert_blocked([
            f"gh api -X PUT {R}/pulls/12/merge",
            f"gh api -X PUT {R}/pulls/12/ccr/auto_merge -f merge_method=squash",
            f"gh api -X PATCH {R}/issues/4 -f state=closed",
            f"gh api -X PATCH {R} -f default_branch=x",
            f"gh api {R}/rulesets --input r.json",
            f"gh api -X PUT {R}/branches/main/protection --input p.json",
            f"gh api {R}/labels -f name=new",
            f"gh api {R}/milestones -f title=m",
            f"gh api {R}/actions/workflows/ci.yml/dispatches -f ref=main",
            f"gh api -X DELETE {R}/issues/comments/5",
            f"gh api -X DELETE {R}/issues/12/labels",
            f"gh api {R}/git/refs -f ref=refs/heads/x -f sha=abc",
            f"gh api -X PATCH {R}/issues/4 --input body.json",
        ])

    def test_hidden_or_unparseable_calls_fail_closed(self):
        self.assert_blocked([
            f"timeout 60 gh api -X PUT {R}/pulls/1/merge",
            f"bash -c 'gh api -X PUT {R}/pulls/1/merge'",
            f"echo $(gh api -X DELETE {R}/issues/comments/1)",
            f"gh api --bogus {R}",
            "gh api 'unterminated",
        ])

    def test_unreadable_event_is_blocked(self):
        result = subprocess.run([sys.executable, str(HOOK)], input="not json", text=True,
                                capture_output=True, check=False)
        self.assertEqual(result.returncode, 2)


if __name__ == "__main__":
    unittest.main()
