"""The merge-time job (spec 0057 step 5, Decisions 0057-1 and 0057-2): when a PR merges, each
review finding still open becomes a follow-up issue.

It reads the PR (its body and issue comments by REST, its closing issues and review threads by
GraphQL) and the follow-up markers already filed on issues labelled `tech-debt` or `doubt`, runs
the functional core (`findings.parse_findings`, `replies.open_findings`,
`plan.plan_follow_ups`), then creates each planned issue, makes it a sub-issue of the triggering
issue, and writes one line per created issue to the job summary. A rerun files nothing twice.
Run by `.github/workflows/review-followups.yml`; stdlib only, like `ci/github/`.

    python3 ci/followups/run.py                  # with GITHUB_EVENT_PATH, GITHUB_REPOSITORY, GITHUB_TOKEN
    python3 ci/followups/run.py --dry-run --pr 61   # print the plan, write nothing
"""

import argparse
import json
import os
import sys
from pathlib import Path

import findings
import plan
import replies

sys.path.insert(1, str(Path(__file__).resolve().parents[1] / "github"))


def existing_markers(writer):
    """The text of every follow-up marker on an issue labelled with a follow-up type label."""
    markers = set()
    for label in sorted(set(plan.TYPE_LABELS.values())):
        for record in writer.issues_labelled(label):
            markers.update(plan.MARKER.findall(record.get("body") or ""))
    return markers


def read(reader, writer, repo, number):
    """The PR as `plan` reads it, its open findings, and the replies that tie."""
    owner, name = repo.split("/")
    pr = writer.pull_request(number)
    review = reader.pull_request_review(owner, name, number)
    pr["closing"] = review["closing"]
    comments = writer.issue_comments(number)
    found = findings.parse_findings(pr["body"], comments, review["threads"])
    return pr, replies.open_findings(found, comments), replies.reply_ties(found, comments)


def describe(issue):
    under = f"under #{issue.parent}" if issue.parent else "with no parent"
    return f"{issue.title} [{', '.join(issue.labels)}] {under}, milestone {issue.milestone}"


def apply(reader, writer, repo, number, dry_run=False, summary=None):
    """File the follow-up issues of merged PR `number`; with `dry_run`, only print them."""
    pr, still_open, ties = read(reader, writer, repo, number)
    planned = plan.plan_follow_ups(pr, still_open, existing_markers(writer))
    for tie in ties:
        others = "; ".join(reply.response for reply in tie.others)
        print(f"tie on {tie.finding_id}: accepted {tie.accepted.response!r} over {others!r}")
    print(f"PR #{number}: {len(still_open)} open findings, {len(planned)} follow-up issues to create")
    for issue in planned:
        if dry_run:
            print(f"would create: {describe(issue)} ({issue.marker})")
            continue
        created = writer.create_issue(issue.title, issue.body, list(issue.labels), issue.milestone)
        if issue.parent is not None:
            writer.add_sub_issue(issue.parent, created)
        line = f"- #{created} {describe(issue)}"
        print(line)
        if summary is not None:
            summary.write(line + "\n")
    return 0


def arguments(argv):
    """(dry_run, pr) from the command line; pr is None when it comes from the event."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dry-run", action="store_true", help="print the plan, write nothing")
    parser.add_argument("--pr", type=int, help="the PR number (default: the workflow event's)")
    parsed = parser.parse_args(argv)
    return parsed.dry_run, parsed.pr


def main(argv):
    from github_client import GitHubClient
    from graphql_client import ProjectClient

    dry_run, number = arguments(argv)
    if number is None:
        with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
            number = json.load(handle)["pull_request"]["number"]
    token = os.environ.get("GITHUB_TOKEN")
    if not token:
        raise SystemExit("GITHUB_TOKEN is required, even for --dry-run: the job reads the PR from GitHub.")
    repo = os.environ.get("GITHUB_REPOSITORY", "Ludus-Montis/Abhelm")
    reader, writer = ProjectClient(token), GitHubClient(repo, token)
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if dry_run or not path:
        return apply(reader, writer, repo, number, dry_run=dry_run)
    with open(path, "a", encoding="utf-8") as summary:
        summary.write(f"### Review follow-ups for #{number}\n\n")
        return apply(reader, writer, repo, number, summary=summary)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
