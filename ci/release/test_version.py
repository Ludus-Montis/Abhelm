"""Tests for ci/release/version.py: the next version comes from the commits."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import version  # noqa: E402


def git(repo: Path, *args: str):
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True)


@unittest.skipUnless(shutil.which("git-cliff"), "git-cliff is not installed")
class NextVersionTests(unittest.TestCase):
    def next_for(self, tag, *messages):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            git(repo, "init", "-q", "-b", "main")
            git(repo, "config", "user.email", "test@example.invalid")
            git(repo, "config", "user.name", "Test")
            (repo / "Cargo.toml").write_text('[workspace.package]\nversion = "0.1.0"\n')
            git(repo, "add", ".")
            git(repo, "commit", "-q", "-m", "chore: start")
            if tag:
                git(repo, "tag", tag)
            for message in messages:
                git(repo, "commit", "-q", "--allow-empty", "-m", message)
            return version.next_version(repo)

    def test_only_fixes_bump_the_patch(self):
        self.assertEqual(self.next_for("v0.2.0", "fix: a"), "0.2.1")

    def test_a_feature_bumps_the_minor(self):
        self.assertEqual(self.next_for("v0.2.0", "fix: a", "feat: b"), "0.3.0")

    def test_a_breaking_change_before_one_point_oh_bumps_the_minor(self):
        self.assertEqual(self.next_for("v0.2.0", "feat!: b"), "0.3.0")
        self.assertEqual(
            self.next_for("v0.2.0", "fix: b\n\nBREAKING CHANGE: gone"), "0.3.0"
        )

    def test_no_tag_gives_the_workspace_version(self):
        self.assertEqual(self.next_for(None, "feat: a"), "0.1.0")


class WorkspaceVersionTests(unittest.TestCase):
    def test_the_first_version_line_is_the_workspace_package_version(self):
        text = (version.ROOT / "Cargo.toml").read_text()
        first = next(line for line in text.splitlines() if line.startswith("version ="))
        self.assertTrue(first.endswith(f'"{version.workspace_version(version.ROOT)}"'))
        self.assertLess(text.index("[workspace.package]"), text.index(first))
        self.assertNotIn("\n[", text[text.index("[workspace.package]") + 1 : text.index(first)])


class BuildVersionTests(unittest.TestCase):
    def test_a_dev_build_carries_the_short_sha(self):
        self.assertEqual(version.build_version("dev", "abc1234", "0.3.0"), "0.3.0-dev+abc1234")

    def test_a_release_is_the_bare_version(self):
        self.assertEqual(version.build_version("release", "abc1234", "0.3.0"), "0.3.0")

    def test_an_unknown_kind_is_refused(self):
        with self.assertRaises(ValueError):
            version.build_version("nightly", "abc1234", "0.3.0")


if __name__ == "__main__":
    unittest.main()
