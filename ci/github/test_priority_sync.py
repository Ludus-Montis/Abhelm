"""Tests for priority_sync.py: labels and spec lines follow the Project's Priority, and the
data-only check (spec 0003 step 11, Decision 0002-20)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import priority_sync

SPEC = """# Spec 0003: Project infrastructure

## Steps
### Step 5: GitHub sync and Project status
**Needs:** none
**Priority:** P1
**Commit type:** chore

### Step 11: Priority sync
**Needs:** step 5
**Priority:** P2
**Commit type:** chore
"""


def step_item(number, marker, priority, labels=()):
    return {
        "number": number,
        "body": f"Spec text.\n\n<!-- github-sync: step {marker} -->\n",
        "labels": list(labels),
        "priority": priority,
    }


class FakeLabelClient:
    """Stands in for github_client.GitHubClient's label writes."""

    def __init__(self, items):
        self.labels = {item["number"]: list(item["labels"]) for item in items}

    def add_labels(self, number, names):
        self.labels[number].extend(names)

    def remove_label(self, number, name):
        self.labels[number].remove(name)


class PrioritySyncTest(unittest.TestCase):
    def test_step_set_to_p1_on_project_gets_label_and_spec_line(self):
        items = [
            step_item(21, "0003-11", "P1", labels=["implementation", "priority:p2"])
        ]
        client = FakeLabelClient(items)

        priority_sync.apply_labels(client, items)
        text = priority_sync.rewrite_spec(
            SPEC, priority_sync.step_priorities(items)["0003"]
        )

        self.assertEqual(client.labels[21], ["implementation", "priority:p1"])
        step_11 = text.split("### Step 11")[1]
        self.assertIn("**Priority:** P1", step_11)
        self.assertIn("**Priority:** P1", text.split("### Step 11")[0])

    def test_second_run_changes_nothing(self):
        items = [step_item(21, "0003-11", "P1", labels=["priority:p1"])]
        client = FakeLabelClient(items)

        priority_sync.apply_labels(client, items)
        text = priority_sync.rewrite_spec(SPEC, {"11": "P2"})

        self.assertEqual(client.labels[21], ["priority:p1"])
        self.assertEqual(text, SPEC)

    def test_unset_priority_leaves_labels_alone(self):
        items = [step_item(21, "0003-11", None, labels=["priority:p3"])]
        client = FakeLabelClient(items)

        priority_sync.apply_labels(client, items)

        self.assertEqual(client.labels[21], ["priority:p3"])

    def test_only_priority_lines_passes_a_priority_change(self):
        files = [
            (
                "specs/0003-infrastructure.md",
                "@@ -9,3 +9,3 @@\n **Needs:** step 5\n-**Priority:** P2\n+**Priority:** P1\n",
            )
        ]

        self.assertEqual(priority_sync.not_priority_lines(files), [])

    def test_sync_pr_touching_anything_but_priority_lines_fails(self):
        files = [
            (
                "specs/0003-infrastructure.md",
                "@@ -9,3 +9,3 @@\n-**Needs:** step 5\n+**Needs:** none\n",
            ),
            ("README.md", "@@ -1 +1 @@\n-a\n+b\n"),
        ]

        problems = priority_sync.not_priority_lines(files)

        self.assertEqual(len(problems), 3)


if __name__ == "__main__":
    unittest.main()
