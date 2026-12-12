"""Tests that cliff.toml groups Conventional Commits into Keep a Changelog sections."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

CLIFF_CONFIG = Path(__file__).resolve().parent.parent / "cliff.toml"


def git(repo: Path, *args: str):
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True)


@unittest.skipUnless(shutil.which("git-cliff"), "git-cliff is not installed")
class CliffConfigTests(unittest.TestCase):
    def changelog_for(self, *messages: str) -> str:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            git(repo, "init", "-q", "-b", "main")
            git(repo, "config", "user.email", "test@example.invalid")
            git(repo, "config", "user.name", "Test")
            for message in messages:
                git(repo, "commit", "-q", "--allow-empty", "-m", message)
            result = subprocess.run(
                ["git-cliff", "--config", str(CLIFF_CONFIG), "--unreleased"],
                cwd=repo,
                check=True,
                capture_output=True,
                text=True,
            )
            return result.stdout

    def test_feat_and_fix_become_added_and_fixed(self):
        changelog = self.changelog_for("feat: a", "fix: b")
        self.assertRegex(changelog, r"### Added\n+- A\b")
        self.assertRegex(changelog, r"### Fixed\n+- B\b")

    def test_chores_stay_out_of_the_changelog(self):
        changelog = self.changelog_for("feat: a", "chore: tidy the hooks")
        self.assertNotIn("tidy the hooks", changelog)

    def test_a_breaking_chore_still_appears(self):
        changelog = self.changelog_for("chore!: drop the old save format")
        self.assertIn("**Breaking:** Drop the old save format", changelog)

    def test_bump_rules_keep_a_breaking_change_below_one_point_oh(self):
        config = CLIFF_CONFIG.read_text()
        self.assertIn("features_always_bump_minor = true", config)
        self.assertIn("breaking_always_bump_major = false", config)


if __name__ == "__main__":
    unittest.main()
