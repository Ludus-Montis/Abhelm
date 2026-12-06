"""The idempotent GitHub reconciler (spec 0003 step 5, Decision 0002-7), ported from Breach.

Desired state comes from `specs/NNNN-*.md` and labels.FIXED: every fixed label; per spec a
`raise-when:spec-NNNN` label, a milestone `Spec NNNN: <title>` and a sub-issue per
`### Step <id>` heading under the spec's own issue (its front matter's `issue:`, else the
number in its file name). A run creates only what is missing, so a second run changes
nothing. It never renames or deletes; it closes only its own step issues, as not planned,
when their heading is gone. It knows them by the marker line `<!-- github-sync: step
NNNN-<id> -->` in their body.

Usage (the github-sync workflow): GITHUB_TOKEN=... GITHUB_REPOSITORY=owner/repo python3 ci/github/sync.py
"""

import os
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

import labels

ROOT = Path(__file__).resolve().parents[2]
SPEC_FILE = re.compile(r"^(\d+)-.*\.md$")
SPEC_HEADING = re.compile(r"^# Spec \d+:\s*(.+?)\s*$", re.MULTILINE)
SPEC_ISSUE = re.compile(
    r"\A---\n.*?^issue:\s*(\d+)\s*$.*?^---$", re.MULTILINE | re.DOTALL
)
STEP_HEADING = re.compile(r"^### Step (\w+)(?::\s*(.*?))?\s*$", re.MULTILINE)
MARKER = re.compile(r"<!-- github-sync: (step \d+-\w+) -->")


@dataclass
class StepIssue:
    marker: str
    title: str
    body: str


@dataclass
class SpecSteps:
    number: str
    path: str
    parent: int
    milestone: str
    steps: list


@dataclass
class Plan:
    labels: list = field(default_factory=list)
    milestones: list = field(default_factory=list)
    specs: list = field(default_factory=list)


def plan_spec(number, path, text, repo_url):
    issue = SPEC_ISSUE.search(text)
    heading = SPEC_HEADING.search(text)
    milestone = f"Spec {number}: {heading.group(1) if heading else 'untitled'}"
    link = f"[`{path}`]({repo_url}/blob/main/{path})"
    steps, seen = [], set()
    for step, title in STEP_HEADING.findall(text):
        if step in seen:
            continue
        seen.add(step)
        marker = f"step {number}-{step}"
        line = f"### Step {step}: {title}" if title else f"### Step {step}"
        steps.append(
            StepIssue(
                marker,
                f"Spec {number} step {step}: {title}"
                if title
                else f"Spec {number} step {step}",
                f"`{line}` in {link}. The spec is the source.\n\n<!-- github-sync: {marker} -->\n",
            )
        )
    parent = int(issue.group(1)) if issue else int(number)
    return SpecSteps(number, path, parent, milestone, steps)


def plan(specs_dir=ROOT / "specs", repo_url=""):
    result = Plan(labels=list(labels.FIXED))
    for path in sorted(Path(specs_dir).glob("*.md")):
        match = SPEC_FILE.match(path.name)
        if not match:
            continue
        spec = plan_spec(
            match.group(1),
            f"specs/{path.name}",
            path.read_text(encoding="utf-8"),
            repo_url,
        )
        result.labels.append(
            (
                labels.raise_when_spec_label(spec.number),
                labels.RAISE_WHEN_COLOR,
                f"Raise when spec {spec.number} is reached",
            )
        )
        result.milestones.append(spec.milestone)
        result.specs.append(spec)
    return result


def own_step_issues(client):
    """Each sync marker to its issue: the lowest-numbered one carrying it, the first made."""
    own = {}
    for record in client.list_issue_records():
        match = MARKER.search(record["body"] or "")
        if match and (
            match.group(1) not in own
            or record["number"] < own[match.group(1)]["number"]
        ):
            own[match.group(1)] = record
    return own


def apply(client, wanted):
    have_labels = set(client.list_labels())
    for name, color, description in wanted.labels:
        if name not in have_labels:
            client.create_label(name, color, description)
            have_labels.add(name)
            print(f"label {name}")
    milestones = client.list_milestones()
    for title in wanted.milestones:
        if title not in milestones:
            milestones[title] = client.create_milestone(title)
            print(f"milestone {title}")
    own = own_step_issues(client)
    print(f"read {len(own)} step issues")
    for spec in wanted.specs:
        for step in spec.steps:
            if step.marker in own:
                continue
            number = client.create_issue(
                step.title,
                step.body,
                [labels.STEP_ISSUE_LABEL],
                milestones[spec.milestone],
            )
            client.add_sub_issue(spec.parent, number)
            print(f"issue #{number} {step.title} under #{spec.parent}")
    planned = {step.marker: spec for spec in wanted.specs for step in spec.steps}
    by_number = {spec.number: spec for spec in wanted.specs}
    for marker, record in own.items():
        if marker in planned or record["state"] != "open":
            continue
        spec = by_number.get(marker[len("step ") :].split("-", 1)[0])
        now = (
            ", ".join(s.marker.rsplit("-", 1)[1] for s in spec.steps)
            if spec
            else "none (the spec is gone)"
        )
        client.comment(
            record["number"],
            f"Its `### Step` heading is gone from the spec; the spec's steps are now: {now}.",
        )
        client.close_issue(record["number"], "not_planned")
        print(f"closed #{record['number']} ({marker} is gone)")


def main():
    from github_client import GitHubClient

    repo = os.environ["GITHUB_REPOSITORY"]
    server = os.environ.get("GITHUB_SERVER_URL", "https://github.com")
    apply(
        GitHubClient(repo, os.environ["GITHUB_TOKEN"]),
        plan(repo_url=f"{server}/{repo}"),
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
