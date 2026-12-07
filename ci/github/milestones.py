"""A spec milestone's state and its playtest issue (Decision 0076-1).

A spec's milestone (`Spec NNNN: <title>`, made by sync.py) closes when its last issue
closes, and reopens when an issue in it reopens or joins it. When it closes, and its spec ends
in a showcase scenario, one playtest issue opens (docs/process/workflow.md, Reflection). Any
other milestone, a release's say, is left alone. An idempotent reconciler, like sync.py.
Stdlib only.

    python3 ci/github/milestones.py   # with GITHUB_EVENT_PATH, GITHUB_EVENT_NAME,
                                      # GITHUB_REPOSITORY, GITHUB_TOKEN
"""

import json
import os
import re
import sys
from pathlib import Path

SPEC_MILESTONE = re.compile(r"^Spec (\d{4}): ")
SCENARIO_PATH = re.compile(r"`(scenarios/[^`]+\.json)`")
PLAYTEST_LABEL = "playtest"
PROMPTS = (
    "What did you expect to happen, and what happened instead?",
    "Where did you not understand what your character knew, or why?",
    "What felt slow, unclear or wrong?",
    "What would you want to try next?",
)


def spec_of(title):
    """The spec number a milestone belongs to, or None if it isn't a spec's."""
    match = SPEC_MILESTONE.match(title)
    return match.group(1) if match else None


def wanted_state(milestone):
    """Closed once it holds issues and none is open; open while one is. None: not a spec's."""
    if spec_of(milestone["title"]) is None:
        return None
    if milestone["open_issues"] == 0 and milestone["closed_issues"] > 0:
        return "closed"
    if milestone["open_issues"] > 0:
        return "open"
    return milestone["state"]


def playtest_marker(spec):
    return f"<!-- playtest: spec {spec} -->"


def showcase_scenario(spec_text):
    """The lines under `**Showcase scenario:**`, up to the next blank line before prose."""
    lines = spec_text.splitlines()
    try:
        start = next(i for i, line in enumerate(lines) if line.strip() == "**Showcase scenario:**")
    except StopIteration:
        return []
    block = []
    for line in lines[start + 1 :]:
        if not line.strip():
            if block:
                break
            continue
        if line.startswith(("Done when", "### ", "## ")):
            break
        block.append(line)
    return block


def playtest_issue(spec, spec_text):
    """(title, body) of the spec's playtest issue, or None when it has no showcase scenario."""
    scenario = showcase_scenario(spec_text)
    if not scenario:
        return None
    heading = next(
        (line[2:].strip() for line in spec_text.splitlines() if line.startswith("# ")),
        f"Spec {spec}",
    )
    runs = sorted(set(SCENARIO_PATH.findall(spec_text))) or ["scenarios/<the showcase>.json"]
    lines = [
        playtest_marker(spec),
        f"{heading} is done: every step issue in its milestone is closed. Play its slice.",
        "",
        "**Showcase scenario:**",
        *scenario,
        "",
        "**Run it:**",
        "```bash",
        *(f"cargo run -p abhelm-headless -- {path}" for path in runs),
        "```",
        "",
        f"**Notes:** answer below, or in `docs/playtests/` (`{spec}-<date>.md`); they feed the next design round.",
        *(f"- {prompt}" for prompt in PROMPTS),
    ]
    return f"Playtest: {heading}", "\n".join(lines) + "\n"


def reconcile(client, specs_dir, numbers, reopen):
    """Make each named milestone's state and playtest issue match. `reopen` is off when the
    owner closed the milestone: closing one early is their call."""
    issues = None
    for number in numbers:
        milestone = client.get_milestone(number)
        spec, wanted = spec_of(milestone["title"]), wanted_state(milestone)
        if wanted is None:
            continue
        if wanted != milestone["state"] and (wanted == "closed" or reopen):
            client.set_milestone_state(number, wanted)
            milestone["state"] = wanted
            print(f"Milestone {milestone['title']}: {wanted}")
        if milestone["state"] != "closed":
            continue
        spec_file = next(Path(specs_dir).glob(f"{spec}-*.md"), None)
        playtest = playtest_issue(spec, spec_file.read_text()) if spec_file else None
        if playtest is None:
            continue
        if issues is None:
            issues = client.list_issue_records()
        if any(playtest_marker(spec) in issue["body"] for issue in issues):
            continue
        created = client.create_issue(playtest[0], playtest[1], [PLAYTEST_LABEL], None)
        issues.append({"number": created, "body": playtest[1]})
        print(f"Opened playtest issue #{created} for spec {spec}")


def main():
    from github_client import GitHubClient

    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
        event = json.load(handle)
    client = GitHubClient(os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_TOKEN"])
    name = os.environ["GITHUB_EVENT_NAME"]
    if name == "milestone":
        numbers, reopen = [event["milestone"]["number"]], False
    elif name == "issues":
        found = event.get("milestone") or event["issue"].get("milestone")
        numbers, reopen = ([found["number"]] if found else []), True
    else:
        numbers = [m["number"] for m in client.list_spec_milestones()]
        reopen = False
    reconcile(client, "specs", numbers, reopen)
    return 0


if __name__ == "__main__":
    sys.exit(main())
