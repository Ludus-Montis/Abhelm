"""A PR's filing: the labels and milestone it carries (Decision 0071-1).

A PR inherits the type, area, horizon and priority labels and the milestone of the issues it
closes. A type label otherwise comes from its Conventional Commit title, and its area labels
from the paths it changes. Run by `.github/workflows/pr-filing.yml`: it adds what is missing,
never removes a label or moves a milestone someone set, and fails while a PR can't be filed
(no type, or closing issues in two milestones). Stdlib only, like the rest of `ci/github/`.

    python3 ci/github/pr_filing.py    # with GITHUB_EVENT_PATH, GITHUB_REPOSITORY, GITHUB_TOKEN
"""

import json
import os
import sys
import urllib.error
from dataclasses import dataclass, field

TYPE_LABELS = ("bug", "enhancement", "design", "implementation", "chore")
INHERITED_PREFIXES = ("area:", "horizon:", "priority:")

# The Conventional Commit type, as the type label it names.
TYPE_FROM_COMMIT = {
    "feat": "enhancement",
    "fix": "bug",
    "docs": "design",
    "chore": "chore",
    "ci": "chore",
    "build": "chore",
    "test": "chore",
    "refactor": "chore",
    "perf": "chore",
    "style": "chore",
    "revert": "chore",
}

# A changed path's area: the first prefix it starts with. A path matching none is infra,
# except a Markdown file at the root, which is docs.
AREA_FROM_PATH = (
    ("crates/abhelm-sim/", "area:sim"),
    ("crates/abhelm-perception/", "area:perception"),
    ("crates/abhelm-api/", "area:api"),
    ("frontends/", "area:frontend"),
    ("content/", "area:content"),
    ("scenarios/", "area:content"),
    ("docs/", "area:docs"),
    ("specs/", "area:docs"),
    ("devlog/", "area:docs"),
)


@dataclass
class Filing:
    """The labels and milestone a PR should carry, and why it can't, if it can't."""

    labels: list
    milestone: int | None
    problems: list = field(default_factory=list)


def commit_type(title):
    """The type of a Conventional Commit title (`type(scope)!: summary`), or None."""
    prefix, colon, _ = title.partition(":")
    if not colon:
        return None
    return prefix.split("(", 1)[0].rstrip("!").strip()


def areas(paths):
    found = set()
    for path in paths:
        area = next((label for prefix, label in AREA_FROM_PATH if path.startswith(prefix)), None)
        if area is None:
            area = "area:docs" if "/" not in path and path.endswith(".md") else "area:infra"
        found.add(area)
    return sorted(found)


def inherited(issues):
    return {
        label
        for issue in issues
        for label in issue["labels"]
        if label in TYPE_LABELS or label.startswith(INHERITED_PREFIXES)
    }


def filing(pr):
    """The filing for a PR: its title, changed files, labels, milestone and closing issues."""
    labels = inherited(pr["closing"]) | set(areas(pr["files"]))
    problems = []
    if not labels & set(TYPE_LABELS):
        from_title = TYPE_FROM_COMMIT.get(commit_type(pr["title"]) or "")
        if from_title:
            labels.add(from_title)
        else:
            problems.append(
                f"no type label: the title `{pr['title']}` has no Conventional Commit type, "
                "and the PR closes no issue with one"
            )
    milestones = {
        issue["milestone"]["number"]: issue["milestone"]["title"] for issue in pr["closing"] if issue.get("milestone")
    }
    milestone = None
    if len(milestones) == 1:
        milestone = next(iter(milestones))
    elif len(milestones) > 1 and not pr.get("milestone"):
        names = ", ".join(sorted(milestones.values()))
        problems.append(
            f"the closing issues are in two or more milestones ({names}): set the PR's "
            "milestone by hand, or split the PR"
        )
    return Filing(sorted(labels), milestone, problems)


def missing_labels(pr, wanted):
    return [label for label in wanted.labels if label not in pr["labels"]]


def needs_milestone(pr, wanted):
    """Only an empty milestone is filled; one someone set stays."""
    return wanted.milestone is not None and not pr.get("milestone")


def apply(reader, writer, repo, number):
    owner, name = repo.split("/")
    pr = reader.pull_request_filing(owner, name, number)
    pr["files"] = [path for path, _ in writer.pull_files(number)]
    wanted = filing(pr)
    problems = list(wanted.problems)
    labels = missing_labels(pr, wanted)
    try:
        if labels:
            writer.add_labels(number, labels)
        if needs_milestone(pr, wanted):
            writer.set_milestone(number, wanted.milestone)
    except urllib.error.HTTPError as error:
        # A fork's or Dependabot's token is read-only: say what the PR still lacks.
        problems.append(
            f"couldn't write the filing ({error.code}); add by hand: labels {labels}, milestone {wanted.milestone}"
        )
    print(f"PR #{number}: labels {wanted.labels}, milestone {wanted.milestone}; added {labels}")
    for problem in problems:
        print(f"::error::{problem}")
    return 1 if problems else 0


def main():
    from github_client import GitHubClient
    from graphql_client import ProjectClient

    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
        number = json.load(handle)["pull_request"]["number"]
    token, repo = os.environ["GITHUB_TOKEN"], os.environ["GITHUB_REPOSITORY"]
    return apply(ProjectClient(token), GitHubClient(repo, token), repo, number)


if __name__ == "__main__":
    sys.exit(main())
