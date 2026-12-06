"""Priority sync (spec 0003 step 11, Decision 0002-20): the owner's Project is the source of
truth for Priority, and this echoes it.

An idempotent reconciler. `apply` reads each issue's Priority from the Project and makes its
`priority:pN` label match (adding the right one, removing any other); then rewrites the
`**Priority:**` line of each step whose issue carries a sync marker (`<!-- github-sync: step
NNNN-<id> -->`, sync.py) in its spec. An issue with no Priority set, or not on the Project,
is left alone. The workflow turns any spec change into a data-only PR, and `check` lets it
merge only if every changed line is a Priority line in `specs/` (Decision 0002-20).

Usage (the priority-sync workflow):
  python3 ci/github/priority_sync.py gate          # the App is set up?
  python3 ci/github/priority_sync.py apply         # labels, then spec lines in the checkout
  python3 ci/github/priority_sync.py check <pr>    # exit 1 unless only Priority lines changed
"""

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PRIORITY_LABEL = re.compile(r"^priority:p[0-3]$")
PRIORITY_VALUE = re.compile(r"^P[0-3]$", re.IGNORECASE)
PRIORITY_LINE = re.compile(r"^\*\*Priority:\*\* P[0-3]\s*$")
STEP_HEADING = re.compile(r"^### Step (\w+)\b")
SPEC_STEP_MARKER = re.compile(r"<!-- github-sync: step (\d+)-(\w+) -->")
SPEC_FILE = re.compile(r"^specs/(\d+)-[^/]*\.md$")


def _priority(item):
    """The item's Priority as `P0`–`P3`, or None when unset or not a P-option."""
    value = item.get("priority") or ""
    if value and not PRIORITY_VALUE.match(value):
        print(
            f"::notice::#{item['number']}: Priority `{value}` isn't P0–P3; left alone."
        )
    return value.upper() if PRIORITY_VALUE.match(value) else None


def apply_labels(client, items):
    """Each issue's `priority:pN` labels to exactly the one its Project Priority names."""
    for item in items:
        priority = _priority(item)
        if priority is None:
            continue
        wanted = f"priority:{priority.lower()}"
        for name in item["labels"]:
            if PRIORITY_LABEL.match(name) and name != wanted:
                client.remove_label(item["number"], name)
                print(f"#{item['number']}: -{name}")
        if wanted not in item["labels"]:
            client.add_labels(item["number"], [wanted])
            print(f"#{item['number']}: +{wanted}")


def step_priorities(items):
    """Spec number to {step id: Priority}, from the step issues' sync markers."""
    specs = {}
    for item in items:
        priority = _priority(item)
        marker = SPEC_STEP_MARKER.search(item.get("body") or "")
        if priority and marker:
            specs.setdefault(marker.group(1), {})[marker.group(2)] = priority
    return specs


def rewrite_spec(text, priorities):
    """The spec with each listed step's first `**Priority:**` line set; nothing else moves."""
    lines, step, done = text.split("\n"), None, set()
    for index, line in enumerate(lines):
        heading = STEP_HEADING.match(line)
        if heading:
            step = heading.group(1)
        elif line.startswith("#"):
            step = None
        elif step in priorities and step not in done and PRIORITY_LINE.match(line):
            lines[index] = f"**Priority:** {priorities[step]}"
            done.add(step)
    return "\n".join(lines)


def rewrite_specs(specs_dir, specs):
    for path in sorted(Path(specs_dir).glob("*.md")):
        match = SPEC_FILE.match(f"specs/{path.name}")
        if not match or match.group(1) not in specs:
            continue
        text = path.read_text(encoding="utf-8")
        new = rewrite_spec(text, specs[match.group(1)])
        if new != text:
            path.write_text(new, encoding="utf-8")
            print(f"rewrote Priority lines in specs/{path.name}")


def not_priority_lines(files):
    """Each change in (filename, patch) pairs that isn't a spec Priority line: the PR's
    data-only check. Empty means the PR may merge itself."""
    problems = []
    for name, patch in files:
        if not SPEC_FILE.match(name):
            problems.append(f"{name}: outside specs/")
            continue
        if patch is None:
            problems.append(f"{name}: no textual diff")
            continue
        for line in patch.split("\n"):
            if line[:1] in ("+", "-") and not PRIORITY_LINE.match(line[1:]):
                problems.append(f"{name}: {line}")
    return problems


def main(mode, *args):
    if mode == "gate":
        ready = bool(os.environ.get("PROJECT_APP_ID")) and (
            os.environ.get("HAS_APP_KEY") == "true"
        )
        message = (
            "Reading Priority from the Project."
            if ready
            else "The Project's GitHub App isn't set up (PROJECT_APP_ID, PROJECT_APP_PRIVATE_KEY); skipping."
        )
        print(message if ready else f"::notice::{message}")
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"ready={'true' if ready else 'false'}\n")
        return 0
    from github_client import GitHubClient

    repo = os.environ["GITHUB_REPOSITORY"]
    rest = GitHubClient(repo, os.environ["GITHUB_TOKEN"])
    if mode == "check":
        problems = not_priority_lines(rest.pull_files(int(args[0])))
        for problem in problems:
            print(f"::error::Not a Priority line: {problem}")
        print("Only Priority lines changed." if not problems else "Not data-only.")
        return 1 if problems else 0
    from graphql_client import ProjectClient

    items = ProjectClient(os.environ["PROJECT_TOKEN"]).priorities(
        os.environ["PROJECT_OWNER"], int(os.environ["PROJECT_NUMBER"]), repo
    )
    print(f"read {len(items)} issues on the Project")
    apply_labels(rest, items)
    rewrite_specs(ROOT / "specs", step_priorities(items))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
