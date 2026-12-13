"""Reports a step PR's merge on its cascade record (spec 0410 step 2, Decision 0410-1).
Run by .github/workflows/cascade-report.yml when a PR is closed.

A merge is a fact GitHub already has, so no session has to remember to report it. For each
step issue the PR closes (`Closes #N`; a step issue carries a sync marker), and each open
issue labelled `cascade` that the step issue blocks, it comments `Step <id>: merged — <PR>`
or `Step <id>: closed unmerged — <PR>`. It is idempotent: a comment already there is not
posted again. `ready_for_review` posts nothing (step 3 adds the inbox comment)."""

import json
import os
import re
import sys

CASCADE = "cascade"
CLOSES = re.compile(r"\b(?:close[sd]?|fix(?:es|ed)?|resolve[sd]?)\s+#(\d+)", re.IGNORECASE)
STEP_MARKER = re.compile(r"<!-- github-sync: step (\S+) -->")


def closed_issues(body):
    """Issue numbers a PR body closes, in order, once each."""
    seen = []
    for number in CLOSES.findall(body or ""):
        if int(number) not in seen:
            seen.append(int(number))
    return seen


def report(client, number, action, merged):
    """Comment the PR's outcome on each cascade record its step issues block."""
    if action != "closed":
        return
    pr = client.pull_request(number)
    outcome = "merged" if merged else "closed unmerged"
    for issue_number in closed_issues(pr["body"]):
        marker = STEP_MARKER.search(client.issue(issue_number)["body"])
        if not marker:
            continue
        line = f"Step {marker.group(1).split('-', 1)[-1]}: {outcome} — {pr['html_url']}"
        for blocked in client.issues_blocking(issue_number):
            if blocked["state"] != "open" or CASCADE not in blocked["labels"]:
                continue
            if any(c["body"] == line for c in client.issue_comments(blocked["number"])):
                continue
            client.comment(blocked["number"], line)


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
