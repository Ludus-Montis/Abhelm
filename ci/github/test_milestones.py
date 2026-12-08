"""Tests for milestones.py: a spec milestone's state and its playtest issue (Decision 0076-1)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import milestones

SPEC_WITH_SHOWCASE = """---
spec_type: code
issue: 4
status: ready
---

# Spec 0004: Core tech

### Step 11: Showcase: two wolves on one clock
**Needs:** steps 6, 7, 9
**Touches:** `scenarios/core-tech-two-wolves.json`, `content/creatures/`
**Priority:** P1

**Showcase scenario:**
- `grey_wolf` and `fiendish_wolf` load from content.
- The controlled character waits 6 s.

Done when: `tests/core_tech_showcase.rs` goes red to green.
"""

SPEC_WITHOUT = """# Spec 0003: Project infrastructure

### Step 1: Workspace skeleton
**Touches:** `Cargo.toml`
"""


def milestone(number, title, state="open", open_issues=0, closed_issues=0):
    return {
        "number": number,
        "title": title,
        "state": state,
        "open_issues": open_issues,
        "closed_issues": closed_issues,
    }


class SpecOfTest(unittest.TestCase):
    def test_a_spec_milestone_names_its_spec(self):
        self.assertEqual(milestones.spec_of("Spec 0004: Core tech"), "0004")

    def test_any_other_milestone_is_not_a_specs(self):
        self.assertIsNone(milestones.spec_of("v0.1.0"))
        self.assertIsNone(milestones.spec_of("Horizon 1"))


class WantedStateTest(unittest.TestCase):
    def test_closes_when_its_last_issue_closes(self):
        self.assertEqual(milestones.wanted_state(milestone(2, "Spec 0004: x", "open", 0, 11)), "closed")

    def test_stays_open_while_an_issue_is_open(self):
        self.assertEqual(milestones.wanted_state(milestone(2, "Spec 0004: x", "open", 1, 10)), "open")

    def test_reopens_when_an_issue_reopens_or_joins(self):
        self.assertEqual(milestones.wanted_state(milestone(2, "Spec 0004: x", "closed", 1, 10)), "open")

    def test_an_empty_milestone_stays_as_it_is(self):
        # A spec just synced, before its step issues exist, isn't done.
        self.assertEqual(milestones.wanted_state(milestone(2, "Spec 0004: x", "open", 0, 0)), "open")

    def test_a_release_milestone_is_left_alone(self):
        self.assertIsNone(milestones.wanted_state(milestone(9, "v0.1.0", "open", 0, 3)))


class PlaytestTest(unittest.TestCase):
    def test_a_spec_with_a_showcase_scenario_gets_a_playtest_issue(self):
        # Given a spec whose slice ends in a showcase scenario
        title, body = milestones.playtest_issue("0004", SPEC_WITH_SHOWCASE)
        # Then the issue names the spec, carries the scenario and how to run it
        self.assertEqual(title, "Playtest: Spec 0004: Core tech")
        self.assertTrue(body.startswith(milestones.playtest_marker("0004")))
        self.assertIn("The controlled character waits 6 s.", body)
        self.assertIn("cargo run -p abhelm-headless -- scenarios/core-tech-two-wolves.json", body)
        self.assertIn("docs/playtests/", body)
        self.assertNotIn("Done when", body)

    def test_a_spec_without_one_gets_none(self):
        # Infrastructure has nothing to play.
        self.assertIsNone(milestones.playtest_issue("0003", SPEC_WITHOUT))


class FakeClient:
    def __init__(self, records, issues=()):
        self.records = {m["number"]: dict(m) for m in records}
        self.issues = list(issues)
        self.created = []
        self.states = []

    def get_milestone(self, number):
        return dict(self.records[number])

    def list_spec_milestones(self):
        return [dict(m) for m in self.records.values()]

    def set_milestone_state(self, number, state):
        self.records[number]["state"] = state
        self.states.append((number, state))

    def list_issue_records(self):
        return list(self.issues)

    def create_issue(self, title, body, labels, milestone):
        self.created.append((title, labels, milestone))
        self.issues.append({"number": 900, "title": title, "body": body, "state": "open"})
        return 900


def specs(*texts):
    folder = Path(tempfile.mkdtemp())
    for text in texts:
        number = milestones.spec_of(text.split("# ", 1)[1].split("\n", 1)[0])
        (folder / f"{number}-x.md").write_text(text)
    return folder


class ReconcileTest(unittest.TestCase):
    def test_the_last_step_closing_closes_the_milestone_and_opens_the_playtest(self):
        # Given spec 0004's milestone with every issue closed
        client = FakeClient([milestone(2, "Spec 0004: Core tech", "open", 0, 11)])
        # When an issue in it closes
        milestones.reconcile(client, specs(SPEC_WITH_SHOWCASE), [2], reopen=True)
        # Then the milestone closes and one playtest issue opens, labelled playtest
        self.assertEqual(client.states, [(2, "closed")])
        self.assertEqual(client.created, [("Playtest: Spec 0004: Core tech", ["playtest"], None)])

    def test_the_playtest_issue_opens_once(self):
        # Given a closed milestone whose playtest issue exists
        marker = milestones.playtest_marker("0004")
        issue = {"number": 80, "title": "Playtest", "body": marker + "\n", "state": "closed"}
        client = FakeClient([milestone(2, "Spec 0004: Core tech", "closed", 0, 11)], [issue])
        # When it is reconciled again
        milestones.reconcile(client, specs(SPEC_WITH_SHOWCASE), [2], reopen=True)
        # Then nothing is written
        self.assertEqual((client.states, client.created), ([], []))

    def test_a_milestone_the_owner_closed_early_is_not_reopened(self):
        # Given the owner closed a milestone with an issue still open
        client = FakeClient([milestone(2, "Spec 0004: Core tech", "closed", 1, 10)])
        # When the milestone's own close is reconciled (reopen off)
        milestones.reconcile(client, specs(SPEC_WITH_SHOWCASE), [2], reopen=False)
        # Then it stays closed, and its playtest opens
        self.assertEqual(client.states, [])
        self.assertEqual(len(client.created), 1)

    def test_an_issue_reopening_reopens_the_milestone(self):
        client = FakeClient([milestone(1, "Spec 0003: Project infrastructure", "closed", 1, 12)])
        milestones.reconcile(client, specs(SPEC_WITHOUT), [1], reopen=True)
        self.assertEqual(client.states, [(1, "open")])
        self.assertEqual(client.created, [])

    def test_a_spec_file_gone_still_closes_its_milestone(self):
        client = FakeClient([milestone(5, "Spec 0009: Gone", "open", 0, 2)])
        milestones.reconcile(client, specs(), [5], reopen=True)
        self.assertEqual(client.states, [(5, "closed")])
        self.assertEqual(client.created, [])


if __name__ == "__main__":
    unittest.main()
