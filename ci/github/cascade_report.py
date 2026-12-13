"""Reports a step PR's merge on its cascade record (spec 0410 step 2, Decision 0410-1).
Run by .github/workflows/cascade-report.yml when a PR is closed.

A merge is a fact GitHub already has, so no session has to remember to report it. For each
step issue the PR closes (`Closes #N`; a step issue carries a sync marker), and each open
issue labelled `cascade` that the step issue blocks, it comments `Step <id>: merged — <PR>`
or `Step <id>: closed unmerged — <PR>`. When the record's `**Wake:**` is an inbox PR link, it
also comments `Step <id>: ready — <PR>` (on ready_for_review) or the outcome on that inbox PR,
which wakes the coordinator that subscribes to it (Decision 0410-2, spec 0410 step 3). It is
idempotent: a comment already there is not posted again."""

import json
import os
import re
import sys
import urllib.error

CASCADE = "cascade"
CLOSES = re.compile(r"\b(?:close[sd]?|fix(?:es|ed)?|resolve[sd]?)\s+#(\d+)", re.IGNORECASE)
STEP_MARKER = re.compile(r"<!-- github-sync: step (\S+) -->")
WAKE = re.compile(r"\*\*Wake:\*\*\s+\S*/pull/(\d+)\b")


def closed_issues(body):
    """Issue numbers a PR body closes, in order, once each."""
    seen = []
    for number in CLOSES.findall(body or ""):
        if int(number) not in seen:
            seen.append(int(number))
    return seen


def comment_once(client, number, line):
    """Comment `line` on an issue or PR unless it is already there."""
    if not any(c["body"] == line for c in client.issue_comments(number)):
        client.comment(number, line)


def wake_coordinator(client, inbox, line):
    """Comment on the inbox PR. The record comment is the fact and the wake is best effort, so a
    refused comment (HTTP 403) is logged, not raised."""
    try:
        comment_once(client, inbox, line)
    except urllib.error.HTTPError as error:
        if error.code != 403:
            raise
        print(f"inbox PR #{inbox}: comment refused ({error.code}); the coordinator is not woken")


def report(client, number, action, merged):
    """Comment the PR's ready or closed outcome on each cascade record its step issues block
    (closed only) and on that record's inbox PR (ready and closed)."""
    if action not in ("closed", "ready_for_review"):
        return
    pr = client.pull_request(number)
    outcome = "ready" if action == "ready_for_review" else "merged" if merged else "closed unmerged"
    for issue_number in closed_issues(pr["body"]):
        marker = STEP_MARKER.search(client.issue(issue_number)["body"])
        if not marker:
            continue
        line = f"Step {marker.group(1).split('-', 1)[-1]}: {outcome} — {pr['html_url']}"
        for blocked in client.issues_blocking(issue_number):
            if blocked["state"] != "open" or CASCADE not in blocked["labels"]:
                continue
            if action == "closed":
                comment_once(client, blocked["number"], line)
            wake = WAKE.search(blocked["body"])
            if wake:
                wake_coordinator(client, int(wake.group(1)), line)


def main():
    from github_client import GitHubClient

    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
        event = json.load(handle)
    pr = event["pull_request"]
    client = GitHubClient(os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_TOKEN"])
    report(client, pr["number"], event["action"], bool(pr.get("merged")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
