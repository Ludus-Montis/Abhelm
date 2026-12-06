"""Tests for sync.py: the fixed labels, a milestone per spec, a sub-issue per step under the
spec's own issue, and closing a step whose heading is gone (spec 0003 step 5)."""

import io
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import labels
import sync
from fake_client import FakeClient

TWELVE_STEPS = "".join(
    f"\n### Step {n}: Step number {n}\n**Needs:** none\n" for n in range(1, 13)
)
SPEC_0003 = f"""---
spec_type: hybrid
issue: 3
status: ready
---

# Spec 0003: Project infrastructure

## Steps
{TWELVE_STEPS}
## Built
<none yet>
"""


def quiet(function, *args):
    with redirect_stdout(io.StringIO()):
        return function(*args)


class SyncTest(unittest.TestCase):
    def setUp(self):
        self._dir = tempfile.TemporaryDirectory()
        self.specs = Path(self._dir.name)
        self.write(SPEC_0003)
        self.client = FakeClient()
        self.client.add_issue("Spec: project infrastructure", number=3)

    def tearDown(self):
        self._dir.cleanup()

    def write(self, text):
        (self.specs / "0003-infrastructure.md").write_text(text, encoding="utf-8")

    def sync(self):
        quiet(sync.apply, self.client, sync.plan(self.specs, "https://github.com/o/r"))

    def step_issues(self):
        return [
            r for r in self.client.records.values() if "github-sync: step" in r["body"]
        ]

    def test_twelve_steps_synced_twice_exist_once_each(self):
        self.sync()
        self.sync()
        steps = self.step_issues()
        self.assertEqual(len(steps), 12)
        self.assertEqual(
            sorted(self.client.sub_issues), sorted((3, r["number"]) for r in steps)
        )
        self.assertEqual(len({r["title"] for r in steps}), 12)

    def test_a_removed_step_heading_closes_its_issue_as_not_planned(self):
        self.sync()
        self.write(SPEC_0003.replace("\n### Step 12: Step number 12\n", "\n"))
        self.sync()
        gone = next(
            r
            for r in self.step_issues()
            if r["title"] == "Spec 0003 step 12: Step number 12"
        )
        self.assertEqual(
            (gone["state"], gone["state_reason"]), ("closed", "not_planned")
        )
        self.assertEqual(
            [r for r in self.step_issues() if r["state"] == "closed"], [gone]
        )
        self.assertEqual(self.client.comments[0][0], gone["number"])

    def test_the_parent_is_the_spec_issue_from_its_front_matter(self):
        self.write(SPEC_0003.replace("issue: 3", "issue: 7"))
        self.client.add_issue("Another", number=7)
        self.sync()
        self.assertEqual({parent for parent, _ in self.client.sub_issues}, {7})

    def test_labels_and_a_milestone_per_spec_are_created_once(self):
        self.sync()
        created_labels, created_milestones = (
            list(self.client.created_labels),
            list(self.client.created_milestones),
        )
        self.sync()
        for name in (
            "needs-triage",
            "question",
            "priority:p0",
            "priority:p3",
            "horizon:h1",
            "raise-when:spec-0003",
        ):
            self.assertIn(name, created_labels)
        self.assertEqual(created_milestones, ["Spec 0003: Project infrastructure"])
        self.assertEqual(len(created_labels), len(set(created_labels)))
        self.assertEqual(self.client.created_labels, created_labels)
        self.assertEqual(self.client.created_milestones, created_milestones)

    def test_step_issues_sit_in_the_milestone_and_link_the_spec(self):
        self.sync()
        first = next(
            r
            for r in self.step_issues()
            if r["title"] == "Spec 0003 step 1: Step number 1"
        )
        self.assertEqual(
            first["milestone"],
            self.client.milestones["Spec 0003: Project infrastructure"],
        )
        self.assertIn(
            "https://github.com/o/r/blob/main/specs/0003-infrastructure.md",
            first["body"],
        )
        self.assertIn(labels.STEP_ISSUE_LABEL, first["labels"])

    def test_the_sync_never_closes_an_issue_it_did_not_make(self):
        self.client.add_issue("Someone's step", body="### Step 99 is mine", number=50)
        self.sync()
        self.assertEqual(self.client.records[50]["state"], "open")


if __name__ == "__main__":
    unittest.main()
