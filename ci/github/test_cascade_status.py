"""Tests for cascade_status.py: a cascade record's Project Status follows its State line
(issue #125)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cascade_status
from test_project_status import PROJECT, FakeProjectClient


def record(state):
    return f"**State:** {state}\n**Mode:** spec 0057\n**Ready:** none\n"


class RuleTest(unittest.TestCase):
    def test_running_is_in_progress(self):
        self.assertEqual(cascade_status.status_for(record("running")), "In progress")

    def test_paused_and_blocked_are_next(self):
        self.assertEqual(cascade_status.status_for(record("paused")), "Next")
        self.assertEqual(
            cascade_status.status_for(record("blocked on owner merges (stopped)")), "Next"
        )

    def test_done_is_done(self):
        self.assertEqual(cascade_status.status_for(record("done")), "Done")

    def test_no_state_line_sets_nothing(self):
        self.assertIsNone(cascade_status.status_for("A record still being written."))
        self.assertIsNone(cascade_status.status_for(record("thinking")))


class GateTest(unittest.TestCase):
    def test_an_issue_without_the_cascade_label_does_nothing(self):
        ready, message = cascade_status.gate(["chore"], "123", True)
        self.assertFalse(ready)
        self.assertIn("cascade", message)

    def test_a_cascade_record_acts(self):
        self.assertTrue(cascade_status.gate(["cascade"], "123", True)[0])

    def test_no_app_no_failure(self):
        ready, message = cascade_status.gate(["cascade"], "", True)
        self.assertFalse(ready)
        self.assertIn("App", message)


class ApplyTest(unittest.TestCase):
    def test_the_record_gets_the_state_s_status(self):
        writer = FakeProjectClient(items={"I115": "i115"})
        cascade_status.apply(writer, "I115", record("running"), "Ludus-Montis", 3)
        self.assertEqual(writer.calls[-1], ("set_status", "i115", "o2"))

    def test_a_record_not_yet_in_the_project_is_added(self):
        writer = FakeProjectClient()
        cascade_status.apply(writer, "I115", record("paused"), "Ludus-Montis", 3)
        self.assertEqual(
            writer.calls[-2:], [("add_item", "I115"), ("set_status", "item-I115", "o1")]
        )

    def test_an_unknown_state_writes_nothing(self):
        writer = FakeProjectClient()
        cascade_status.apply(writer, "I115", "no state yet", "Ludus-Montis", 3)
        self.assertEqual(writer.calls, [])

    def test_an_unknown_status_option_fails_clearly(self):
        writer = FakeProjectClient(project=dict(PROJECT, options={"Done": "o4"}))
        with self.assertRaisesRegex(SystemExit, "`In progress` .it has: Done."):
            cascade_status.apply(writer, "I115", record("running"), "Ludus-Montis", 3)


if __name__ == "__main__":
    unittest.main()
