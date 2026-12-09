"""Tests that the review conventions written into the agent prompt and the skill stay
readable by the merge-time job (spec 0057 step 3, Decision 0057-2). The fenced examples in
`.claude/agents/step-reviewer.md` and `.claude/skills/implement-step/SKILL.md` are the
fixtures: an edit that breaks their shape fails here."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import findings
import replies
from findings import DOUBT, NIT

ROOT = Path(__file__).resolve().parents[2]
STEP_REVIEWER = ROOT / ".claude" / "agents" / "step-reviewer.md"
IMPLEMENT_STEP = ROOT / ".claude" / "skills" / "implement-step" / "SKILL.md"
FENCE = re.compile(r"^```markdown\n(.*?)^```$", re.MULTILINE | re.DOTALL)

# What the skill's example says, in the sentence after it: S1.4 (`Later:`) stays open, and
# every other finding of the reviewer example is closed.
EXAMPLE_OPEN = ["S1.4"]


def example(path, heading):
    """The one ```markdown fence in `path` that holds `heading`."""
    blocks = [block for block in FENCE.findall(path.read_text()) if heading in block]
    if len(blocks) != 1:
        raise AssertionError(f"expected one example with {heading!r} in {path.name}, found {len(blocks)}")
    return blocks[0]


def comment(body, n, created_at):
    return {
        "body": body,
        "html_url": f"https://github.com/o/r/pull/1#issuecomment-{n}",
        "created_at": created_at,
        "updated_at": created_at,
    }


def review_comment():
    return comment(example(STEP_REVIEWER, "### Step review (round 1)"), 1, "2026-01-01T00:00:00Z")


def replies_comment():
    return comment(example(IMPLEMENT_STEP, "### Replies"), 2, "2026-01-01T01:00:00Z")


class StepReviewerExampleTest(unittest.TestCase):
    def test_reviewer_example_yields_each_type_and_nothing_unreadable(self):
        found = findings.parse_findings("", [review_comment()], [])
        self.assertEqual([f for f in found if f.unreadable], [])
        self.assertEqual({f.type for f in found}, {NIT, DOUBT})
        severities = {f.raw.split("|")[2].strip() for f in found}
        self.assertEqual(severities, {"must", "nit", "doubt"})


class RepliesExampleTest(unittest.TestCase):
    def test_replies_example_closes_and_opens_what_it_says(self):
        comments = [review_comment(), replies_comment()]
        found = findings.parse_findings("", comments, [])
        still_open = replies.open_findings(found, comments)
        self.assertEqual([f for f in still_open if f.unreadable], [])
        self.assertEqual([f.finding_id for f in still_open], EXAMPLE_OPEN)

    def test_replies_example_uses_each_response(self):
        body = example(IMPLEMENT_STEP, "### Replies")
        for words in ("Fixed in", "Kept:", "Recorded in", "Later:"):
            self.assertIn(f"| {words}", body)


if __name__ == "__main__":
    unittest.main()
