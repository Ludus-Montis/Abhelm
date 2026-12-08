"""The deterministic half of the Claude review in CI (spec 0003 step 10, Decision 0002-16).

Claude only writes its review to a file; this turns it into GitHub writes the workflow
makes, so the record is always one sticky comment and exactly one verdict label:

- `gate`: whether a Claude secret is set. Without one, a notice and `enabled=false`: the
  job passes and the review is skipped.
- `comment <review file>`: prints the sticky comment body (MARKER first) and writes the
  verdict label and the label to remove to $GITHUB_OUTPUT. The review's last
  `Verdict: approve|changes` line decides; a review without one fails the step.
"""

import os
import re
import sys
from pathlib import Path

MARKER = "<!-- claude-review -->"
VERDICT_LABELS = {"approve": "ai-review:approve", "changes": "ai-review:changes"}
VERDICT_LINE = re.compile(r"^\s*\**Verdict:?\**:?\s*\**(approve|changes)\**\s*$", re.IGNORECASE | re.MULTILINE)
# GitHub's comment limit is 65536 characters; keep a margin.
COMMENT_LIMIT = 60_000
CUT_NOTE = "\n\n_(Review cut to fit one comment.)_\n\n"
SECRETS = ("CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_API_KEY")


def verdict_labels(review):
    """(label to add, label to remove) for a review's last verdict line."""
    verdicts = VERDICT_LINE.findall(review)
    if not verdicts:
        raise ValueError("the review has no 'Verdict: approve' or 'Verdict: changes' line")
    verdict = verdicts[-1].lower()
    (other,) = (label for key, label in VERDICT_LABELS.items() if key != verdict)
    return VERDICT_LABELS[verdict], other


def comment_body(review, label):
    """MARKER, then the review; an overlong review is cut, keeping its verdict line."""
    body = f"{MARKER}\n{review.rstrip()}"
    if len(body) <= COMMENT_LIMIT:
        return body
    verdict = f"Verdict: {label.split(':', 1)[1]}"
    keep = COMMENT_LIMIT - len(CUT_NOTE) - len(verdict) - 1  # print adds a newline
    return body[:keep] + CUT_NOTE + verdict


def write_outputs(env, **values):
    path = env.get("GITHUB_OUTPUT")
    if path:
        with open(path, "a") as output:
            output.writelines(f"{name}={value}\n" for name, value in values.items())


def gate(env):
    enabled = any(env.get(name) for name in SECRETS)
    if not enabled:
        print(
            "::notice title=Claude review skipped::No CLAUDE_CODE_OAUTH_TOKEN or "
            "ANTHROPIC_API_KEY secret is set (owner set-up, issue #7)."
        )
    write_outputs(env, enabled=str(enabled).lower())
    return 0


def comment(review_file, env):
    try:
        review = Path(review_file).read_text()
        label, other = verdict_labels(review)
    except (OSError, ValueError) as error:
        print(f"::error title=Claude review::{error}")
        return 1
    print(comment_body(review, label))
    write_outputs(env, label=label, other_label=other)
    return 0


def main(argv, env=None):
    env = os.environ if env is None else env
    if argv[:1] == ["gate"]:
        return gate(env)
    if argv[:1] == ["comment"] and len(argv) == 2:
        return comment(argv[1], env)
    print("usage: claude_review.py gate | comment <review file>", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
