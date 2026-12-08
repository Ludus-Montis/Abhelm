"""Tests for claude_review.py: the Claude review in CI turns Claude's review file into one
sticky comment and one verdict label, and passes with a notice without a secret
(spec 0003 step 10)."""

import io
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import claude_review

WORKFLOW = Path(__file__).resolve().parents[2] / ".github" / "workflows" / "claude-review.yml"

APPROVE_REVIEW = "## Claude review\n\nScope matches the step.\n\nVerdict: approve\n"
CHANGES_REVIEW = "## Claude review\n\nThe Architecture section is empty.\n\nVerdict: changes\n"


def outputs(text):
    """The name=value pairs a step wrote to $GITHUB_OUTPUT."""
    return dict(line.split("=", 1) for line in text.splitlines() if "=" in line)


class VerdictTest(unittest.TestCase):
    def test_an_approving_review_gets_the_approve_label_only(self):
        label, other = claude_review.verdict_labels(APPROVE_REVIEW)
        self.assertEqual(label, "ai-review:approve")
        self.assertEqual(other, "ai-review:changes")

    def test_a_review_asking_for_changes_gets_the_changes_label_only(self):
        label, other = claude_review.verdict_labels(CHANGES_REVIEW)
        self.assertEqual(label, "ai-review:changes")
        self.assertEqual(other, "ai-review:approve")

    def test_the_last_verdict_line_wins(self):
        review = "Verdict: approve was tempting, but\n\nVerdict: changes\n"
        self.assertEqual(claude_review.verdict_labels(review)[0], "ai-review:changes")

    def test_a_review_without_a_verdict_is_an_error(self):
        with self.assertRaises(ValueError):
            claude_review.verdict_labels("## Claude review\n\nLooks fine.\n")


class ReadyPrTest(unittest.TestCase):
    """Given a ready PR, when the workflow runs, then a single review comment and one
    verdict label are present."""

    def run_comment(self, review):
        with tempfile.TemporaryDirectory() as tmp:
            review_file = Path(tmp) / "review.md"
            review_file.write_text(review)
            output_file = Path(tmp) / "output"
            output_file.write_text("")
            stdout = io.StringIO()
            with redirect_stdout(stdout):
                code = claude_review.main(["comment", str(review_file)], {"GITHUB_OUTPUT": str(output_file)})
            return code, stdout.getvalue(), outputs(output_file.read_text())

    def test_the_comment_is_sticky_so_a_rerun_edits_the_one_comment(self):
        code, body, _ = self.run_comment(APPROVE_REVIEW)
        self.assertEqual(code, 0)
        self.assertTrue(body.startswith(claude_review.MARKER + "\n"))
        self.assertIn("Scope matches the step.", body)

    def test_one_verdict_label_is_added_and_the_other_removed(self):
        _, _, out = self.run_comment(CHANGES_REVIEW)
        self.assertEqual(out["label"], "ai-review:changes")
        self.assertEqual(out["other_label"], "ai-review:approve")

    def test_an_overlong_review_is_cut_to_fit_one_comment(self):
        review = "x" * 70_000 + "\nVerdict: approve\n"
        code, body, out = self.run_comment(review)
        self.assertEqual((code, out["label"]), (0, "ai-review:approve"))
        self.assertLessEqual(len(body), claude_review.COMMENT_LIMIT)
        self.assertIn("Verdict: approve", body)

    def test_a_missing_review_file_fails_the_step(self):
        stdout = io.StringIO()
        with redirect_stdout(stdout):
            code = claude_review.main(["comment", "/nonexistent/review.md"], {})
        self.assertEqual(code, 1)
        self.assertIn("::error", stdout.getvalue())

    def test_the_workflow_upserts_by_marker_and_swaps_the_label(self):
        text = WORKFLOW.read_text()
        self.assertIn(f'startswith("{claude_review.MARKER}")', text)
        self.assertRegex(text, r"issues/\$PR/labels/\$OTHER_LABEL")
        self.assertRegex(text, r"issues/\$PR/labels\b.*-f \"labels\[\]=\$LABEL\"")


class NoSecretTest(unittest.TestCase):
    """Given no secret, then the job passes with a notice."""

    def run_gate(self, env):
        with tempfile.TemporaryDirectory() as tmp:
            output_file = Path(tmp) / "output"
            output_file.write_text("")
            stdout = io.StringIO()
            with redirect_stdout(stdout):
                code = claude_review.main(["gate"], {**env, "GITHUB_OUTPUT": str(output_file)})
            return code, stdout.getvalue(), outputs(output_file.read_text())

    def test_without_a_secret_the_gate_passes_with_a_notice(self):
        code, printed, out = self.run_gate({"CLAUDE_CODE_OAUTH_TOKEN": "", "ANTHROPIC_API_KEY": ""})
        self.assertEqual(code, 0)
        self.assertIn("::notice", printed)
        self.assertEqual(out["enabled"], "false")

    def test_with_either_secret_the_review_runs(self):
        for name in ("CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_API_KEY"):
            code, printed, out = self.run_gate({name: "x"})
            self.assertEqual((code, out["enabled"]), (0, "true"))
            self.assertNotIn("::notice", printed)

    def test_every_claude_step_waits_on_the_gate(self):
        text = WORKFLOW.read_text()
        uses = re.findall(r"(?ms)^      - .*?(?=^      - |\Z)", text)
        claude_steps = [s for s in uses if "anthropics/claude-code-action@" in s]
        self.assertTrue(claude_steps, "no claude-code-action step")
        for step in claude_steps:
            self.assertIn("steps.gate.outputs.enabled == 'true'", step)


if __name__ == "__main__":
    unittest.main()
