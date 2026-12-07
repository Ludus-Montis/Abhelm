"""Tests for pr_filing.py: the labels and milestone a PR carries (Decision 0071-1)."""

import io
import sys
import unittest
import urllib.error
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pr_filing


def issue(number, labels=(), milestone=None):
    return {"number": number, "labels": list(labels), "milestone": milestone}


def pr(title, files=(), labels=(), milestone=None, closing=()):
    return {
        "title": title,
        "files": list(files),
        "labels": list(labels),
        "milestone": milestone,
        "closing": list(closing),
    }


STEP = issue(
    40,
    ["implementation", "area:sim", "horizon:h1", "priority:p0", "needs-triage", "cascade"],
    {"number": 2, "title": "Spec 0004: Core tech"},
)


class FilingTest(unittest.TestCase):
    def test_a_step_pr_inherits_its_issues_labels_and_milestone(self):
        # Given a PR that closes a step issue in a spec milestone
        filing = pr_filing.filing(
            pr("feat(sim): add the scheduler", ["crates/abhelm-sim/src/scheduler.rs"], closing=[STEP])
        )
        # Then it carries the issue's type, area, horizon and priority, and its milestone
        self.assertEqual(filing.labels, ["area:sim", "horizon:h1", "implementation", "priority:p0"])
        self.assertEqual(filing.milestone, 2)
        self.assertEqual(filing.problems, [])

    def test_workflow_labels_are_not_inherited(self):
        filing = pr_filing.filing(pr("feat(sim): x", ["crates/abhelm-sim/a.rs"], closing=[STEP]))
        self.assertNotIn("needs-triage", filing.labels)
        self.assertNotIn("cascade", filing.labels)

    def test_a_pr_with_no_issue_takes_its_type_from_the_title_and_area_from_its_paths(self):
        # Given a fix PR that closes nothing and changes xtask and a process doc
        filing = pr_filing.filing(
            pr("fix(xtask): exempt Dependabot", ["xtask/src/pr_lint.rs", "docs/process/quality-gates.md"])
        )
        # Then it is a bug, in the infra and docs areas, with no milestone
        self.assertEqual(filing.labels, ["area:docs", "area:infra", "bug"])
        self.assertIsNone(filing.milestone)
        self.assertEqual(filing.problems, [])

    def test_each_commit_type_names_one_type_label(self):
        cases = {
            "feat: a": "enhancement",
            "fix(x): a": "bug",
            "docs: a": "design",
            "chore(deps): a": "chore",
            "ci: a": "chore",
            "refactor!: a": "chore",
        }
        for title, label in cases.items():
            with self.subTest(title=title):
                self.assertIn(label, pr_filing.filing(pr(title, ["README.md"])).labels)

    def test_an_issues_type_wins_over_the_titles(self):
        # Given a feat PR closing a bug issue
        bug = issue(9, ["bug", "area:api"])
        filing = pr_filing.filing(pr("feat(api): x", ["crates/abhelm-api/a.rs"], closing=[bug]))
        # Then it carries only the issue's type
        self.assertIn("bug", filing.labels)
        self.assertNotIn("enhancement", filing.labels)

    def test_each_path_names_its_area(self):
        cases = {
            "crates/abhelm-sim/src/a.rs": "area:sim",
            "crates/abhelm-perception/src/a.rs": "area:perception",
            "crates/abhelm-api/src/a.rs": "area:api",
            "frontends/abhelm-glyph/src/a.rs": "area:frontend",
            "content/traits/a.json": "area:content",
            "scenarios/a.json": "area:content",
            "docs/design/a.md": "area:docs",
            "specs/0004-core-tech.md": "area:docs",
            "devlog/a.md": "area:docs",
            ".github/workflows/ci.yml": "area:infra",
            "ci/github/sync.py": "area:infra",
            "xtask/src/main.rs": "area:infra",
            ".claude/skills/cascade/SKILL.md": "area:infra",
            "Cargo.lock": "area:infra",
        }
        for path, area in cases.items():
            with self.subTest(path=path):
                self.assertEqual(pr_filing.areas([path]), [area])

    def test_a_pr_already_filed_needs_nothing_more(self):
        # Given a PR that already carries everything
        done = pr(
            "feat(sim): x",
            ["crates/abhelm-sim/a.rs"],
            labels=["area:sim", "horizon:h1", "implementation", "priority:p0", "ai-review:approve"],
            milestone={"number": 2, "title": "Spec 0004: Core tech"},
            closing=[STEP],
        )
        filing = pr_filing.filing(done)
        # Then there is nothing to add, and it keeps its other labels
        self.assertEqual(pr_filing.missing_labels(done, filing), [])
        self.assertFalse(pr_filing.needs_milestone(done, filing))

    def test_closing_issues_in_two_milestones_is_a_problem(self):
        # Given a PR that closes issues from two specs
        other = issue(50, ["implementation", "area:sim"], {"number": 1, "title": "Spec 0003"})
        filing = pr_filing.filing(pr("feat(sim): x", ["crates/abhelm-sim/a.rs"], closing=[STEP, other]))
        # Then no milestone is chosen, and the check says why
        self.assertIsNone(filing.milestone)
        self.assertEqual(len(filing.problems), 1)
        self.assertIn("two or more milestones", filing.problems[0])

    def test_a_milestone_set_by_hand_is_kept(self):
        # Given a PR the owner put in a milestone, closing an issue in another
        mine = pr(
            "feat(sim): x",
            ["crates/abhelm-sim/a.rs"],
            milestone={"number": 1, "title": "Spec 0003"},
            closing=[STEP],
        )
        # Then the check doesn't move it
        self.assertFalse(pr_filing.needs_milestone(mine, pr_filing.filing(mine)))

    def test_a_title_with_no_known_type_is_a_problem(self):
        filing = pr_filing.filing(pr("Update stuff", ["README.md"]))
        self.assertEqual(len(filing.problems), 1)
        self.assertIn("type label", filing.problems[0])

    def test_a_pr_touching_only_root_docs_still_gets_an_area(self):
        self.assertEqual(pr_filing.areas(["README.md"]), ["area:docs"])


class Reader:
    def __init__(self, pr):
        self.pr = pr

    def pull_request_filing(self, owner, repo, number):
        return {key: value for key, value in self.pr.items() if key != "files"}


class Writer:
    def __init__(self, files, read_only=False):
        self.files, self.read_only = files, read_only
        self.labels, self.milestone = [], None

    def pull_files(self, number):
        return [(path, None) for path in self.files]

    def add_labels(self, number, names):
        if self.read_only:
            raise urllib.error.HTTPError("url", 403, "Forbidden", None, None)
        self.labels.extend(names)

    def set_milestone(self, number, milestone):
        self.milestone = milestone


def run(reader, writer):
    with redirect_stdout(io.StringIO()) as out:
        code = pr_filing.apply(reader, writer, "o/r", 7)
    return code, out.getvalue()


class ApplyTest(unittest.TestCase):
    def test_adds_the_missing_labels_and_the_milestone(self):
        # Given a step PR with nothing filed
        step_pr = pr("feat(sim): x", closing=[STEP])
        writer = Writer(["crates/abhelm-sim/a.rs"])
        # When the check runs
        code, _ = run(Reader(step_pr), writer)
        # Then it adds them and passes
        self.assertEqual(code, 0)
        self.assertEqual(writer.labels, ["area:sim", "horizon:h1", "implementation", "priority:p0"])
        self.assertEqual(writer.milestone, 2)

    def test_a_read_only_token_fails_with_what_to_add(self):
        # Given a PR whose token can't write (a fork or Dependabot) and isn't filed
        code, out = run(Reader(pr("fix: x")), Writer(["xtask/a.rs"], read_only=True))
        # Then the check fails and names what to add
        self.assertEqual(code, 1)
        self.assertIn("couldn't write the filing (403)", out)
        self.assertIn("'bug'", out)

    def test_a_filed_pr_writes_nothing_even_read_only(self):
        # Given Dependabot's PR, labelled by its own config
        filed = pr("chore(deps): bump x", labels=["area:infra", "chore"])
        writer = Writer(["Cargo.lock"], read_only=True)
        # Then nothing is written and the check passes
        self.assertEqual(run(Reader(filed), writer)[0], 0)

    def test_a_problem_fails_the_check(self):
        code, out = run(Reader(pr("Update stuff")), Writer(["README.md"]))
        self.assertEqual(code, 1)
        self.assertIn("::error::no type label", out)


if __name__ == "__main__":
    unittest.main()
