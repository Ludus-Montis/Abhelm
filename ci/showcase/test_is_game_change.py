import unittest

from is_game_change import is_game_change


class IsGameChange(unittest.TestCase):
    def test_a_pr_touching_crates_changes_the_game(self):
        self.assertTrue(is_game_change(["crates/abhelm-sim/src/lib.rs"]))

    def test_frontends_content_scenarios_and_the_manifest_change_the_game(self):
        for path in ("frontends/abhelm-glyph/src/screen.rs", "content/actors.json",
                     "scenarios/core-tech-two-wolves.json", "Cargo.lock", "Cargo.toml"):
            self.assertTrue(is_game_change([path]), path)

    def test_a_pr_touching_only_docs_is_skipped(self):
        self.assertFalse(is_game_change(["docs/pitch.md", "docs/process/workflow.md"]))

    def test_ci_specs_xtask_and_markdown_alone_are_skipped(self):
        self.assertFalse(is_game_change([
            "ci/showcase/comment.py", "specs/0003-infrastructure.md", "xtask/src/main.rs",
            "crates/abhelm-sim/README.md", ".github/workflows/ci.yml",
        ]))


if __name__ == "__main__":
    unittest.main()
