"""Tests for the guard_git_branch hook's rules (problem()), with the branch stubbed."""

import importlib.util
import shlex
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("guard", Path(__file__).with_name("guard_git_branch.py"))
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


def check(command, branch):
    for segment in guard.SEPARATORS.split(guard.REDIRECT.sub(" ", command)):
        reason = guard.problem(shlex.split(segment), branch_of=lambda cwd: branch)
        if reason:
            return reason
    return None


class GuardGitBranchTests(unittest.TestCase):
    def test_allowed(self):
        for command, branch in [
            ("git commit -m 'feat: x'", "feature/scheduler"),
            ("git push -u origin chore/project-initialisation", "chore/project-initialisation"),
            ("git push", "fix/wound-depth"),
            ("git push origin HEAD", "feature/journal-view"),
            ("git status", "main"),
            ("git checkout -b feature/x", "main"),
            ("git pull origin main", "main"),
            ("git push -u origin chore/x 2>&1 | tail -2", "chore/x"),
            ("git push origin fix/y > /tmp/log 2>> err", "fix/y"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNone(check(command, branch))

    def test_blocked(self):
        for command, branch in [
            ("git commit -m 'feat: x'", "main"),
            ("git -C /repo commit -am x", "main"),
            ("git push origin main", "feature/x"),
            ("git push origin HEAD:main", "feature/x"),
            ("git push origin feature/x:refs/heads/main", "feature/x"),
            ("git push", "main"),
            ("git push -u origin claude/festive-hopper", "claude/festive-hopper"),
            ("git push", "my-branch"),
            ("git push origin HEAD", "Feature/Bad_Name"),
            ("git log && git push origin main 2>&1", "feature/x"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNotNone(check(command, branch))


if __name__ == "__main__":
    unittest.main()
