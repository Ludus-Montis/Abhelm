"""Tests for mutants_report.py: the sticky `<!-- mutants -->` comment that lists missed
mutants by file and line, and the label gate on the PR job (spec 0003 step 13)."""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mutants_report

REPO = "Ludus-Montis/abhelm"
SHA = "0123abcd"
WORKFLOW = Path(__file__).resolve().parents[2] / ".github" / "workflows" / "mutants.yml"


def mutant(file, line, function, replacement, summary, name=None):
    """One entry of cargo-mutants' `mutants.out/outcomes.json` (as 27.1 writes it)."""
    name = name or f"replace {function} -> u32 with {replacement}"
    return {
        "scenario": {
            "Mutant": {
                "name": f"{file}:{line}:5: {name}",
                "package": "abhelm-sim",
                "file": file,
                "function": {"function_name": function, "return_type": "-> u32"},
                "span": {
                    "start": {"line": line, "column": 5},
                    "end": {"line": line, "column": 9},
                },
                "replacement": replacement,
                "genre": "FnValue",
            }
        },
        "summary": summary,
    }


def outcomes(*entries):
    return {"outcomes": [{"scenario": "Baseline", "summary": "Success"}, *entries]}


class MissedMutantsTest(unittest.TestCase):
    def test_lists_a_mutant_whose_result_no_test_asserts(self):
        # Given a function whose result no test asserts, when mutants runs on its PR,
        # then the comment lists the surviving mutant.
        report = outcomes(
            mutant("crates/abhelm-sim/src/lib.rs", 12, "decay", "0", "MissedMutant"),
            mutant("crates/abhelm-sim/src/lib.rs", 20, "heal", "1", "CaughtMutant"),
        )
        body = mutants_report.comment_body(report, REPO, SHA)
        self.assertTrue(body.startswith(mutants_report.MARKER))
        self.assertIn("crates/abhelm-sim/src/lib.rs", body)
        self.assertIn(f"https://github.com/{REPO}/blob/{SHA}/crates/abhelm-sim/src/lib.rs#L12", body)
        self.assertIn("replace decay -> u32 with 0", body)
        self.assertNotIn("heal", body)
        self.assertIn("without asserting on its result", body)
        self.assertIn("advisory", body)

    def test_uses_cargo_mutants_own_wording_for_an_operator(self):
        report = outcomes(mutant("a.rs", 2, "decay", "%", "MissedMutant", name="replace / with % in decay"))
        body = mutants_report.comment_body(report, REPO, SHA)
        self.assertIn("`replace / with % in decay`", body)
        self.assertNotIn("a.rs:2:5:", body)

    def test_groups_by_file_and_orders_by_line(self):
        report = outcomes(
            mutant("crates/b.rs", 9, "late", "0", "MissedMutant"),
            mutant("crates/a.rs", 30, "second", "0", "MissedMutant"),
            mutant("crates/a.rs", 4, "first", "0", "MissedMutant"),
        )
        body = mutants_report.comment_body(report, REPO, SHA)
        order = [body.index(word) for word in ("crates/a.rs", "first", "second", "crates/b.rs")]
        self.assertEqual(order, sorted(order))

    def test_says_so_when_none_is_missed(self):
        report = outcomes(mutant("crates/a.rs", 4, "first", "0", "CaughtMutant"))
        body = mutants_report.comment_body(report, REPO, SHA)
        self.assertTrue(body.startswith(mutants_report.MARKER))
        self.assertIn("No missed mutants", body)

    def test_reads_the_outcomes_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "outcomes.json"
            path.write_text(json.dumps(outcomes(mutant("a.rs", 1, "f", "0", "MissedMutant"))))
            self.assertEqual(len(mutants_report.missed_mutants(mutants_report.load(path))), 1)

    def test_a_missing_outcomes_file_means_nothing_was_mutated(self):
        # --in-diff with no change in the examined crates writes no outcomes.
        report = mutants_report.load(Path("/nonexistent/outcomes.json"))
        self.assertIn("No missed mutants", mutants_report.comment_body(report, REPO, SHA))


def job_block(text, job):
    """The lines of one job in a workflow file (two-space indented under `jobs:`)."""
    match = re.search(rf"^  {job}:\n((?:    .*\n|\n)*)", text, re.MULTILINE)
    if match is None:
        raise AssertionError(f"no job {job!r} in {WORKFLOW.name}")
    return match.group(1)


class LabelGateTest(unittest.TestCase):
    def test_the_pr_job_runs_only_with_the_mutants_label(self):
        # Given the label is absent, then the PR job doesn't run.
        block = job_block(WORKFLOW.read_text(), "pr")
        # A one-line `if:`, or a folded one (`if: >-` and its indented lines).
        condition = re.search(r"^    if: (.*\n(?:      .*\n)*)", block, re.MULTILINE)
        self.assertIsNotNone(condition, "the pr job has no job-level if")
        self.assertIn("contains(github.event.pull_request.labels.*.name, 'mutants')", condition.group(1))

    def test_the_pr_job_never_fails_the_pr(self):
        block = job_block(WORKFLOW.read_text(), "pr")
        self.assertRegex(block, r"(?m)^    continue-on-error: true$")


if __name__ == "__main__":
    unittest.main()
