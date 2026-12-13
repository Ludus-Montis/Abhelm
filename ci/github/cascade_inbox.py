"""Closes a finished cascade's inbox PR (spec 0410 step 3, Decision 0410-2).
Run by .github/workflows/cascade-inbox.yml when a `cascade` record is edited or closed.

The coordinator subscribes to one never-merged inbox PR per cascade (the record's
`**Wake:**`). An agent may not close a PR, so when the record's `**State:**` is `done` GitHub
closes the PR and deletes its branch, and the owner has nothing to tear down. It only touches a
PR from a `chore/cascade-inbox-` branch, and it is idempotent."""

import json
import os
import re
import sys

CASCADE = "cascade"
INBOX_BRANCH = "chore/cascade-inbox-"
STATE = re.compile(r"\*\*State:\*\*\s*(\w+)")
WAKE = re.compile(r"\*\*Wake:\*\*\s+\S*/pull/(\d+)\b")


def close_inbox(client, number):
    """Close the inbox PR of record `number` if the cascade is done."""
    record = client.issue(number)
    if CASCADE not in record["labels"]:
        return
    state, wake = STATE.search(record["body"]), WAKE.search(record["body"])
    if not state or state.group(1) != "done" or not wake:
        return
    pr = int(wake.group(1))
    branch = client.pull_request_head(pr)
    if not branch.startswith(INBOX_BRANCH):
        return
    client.close_pull_request(pr)
    client.delete_branch(branch)


def main():
    from github_client import GitHubClient

    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
        event = json.load(handle)
    client = GitHubClient(os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_TOKEN"])
    close_inbox(client, event["issue"]["number"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
