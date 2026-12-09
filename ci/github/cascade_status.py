"""Sets a cascade record's Status in the owner's Project from the record's `**State:**` line
(issue #125). Run by .github/workflows/cascade-status.yml when an issue is opened, edited,
reopened or labelled.

`gate` decides whether to act at all (the issue is a cascade record; the App is set up) and
writes `ready` to $GITHUB_OUTPUT. `apply` reads the record from the event and writes the
Project with the App's token, PROJECT_TOKEN. Closing is left to the Project's built-in
workflows (Done), as for PRs."""

import json
import os
import re
import sys

from project_status import option_for, set_item_status

CASCADE = "cascade"
STATE_LINE = re.compile(r"^\*\*State:\*\*\s*(\S+)", re.MULTILINE)
# The first word of the State line (.claude/skills/cascade/SKILL.md, "The record").
STATUS_BY_STATE = {
    "running": "In progress",
    "paused": "Next",
    "blocked": "Next",
    "done": "Done",
}


def status_for(body):
    """The record's Status from its State line, or None when it has no State the rule knows."""
    match = STATE_LINE.search(body or "")
    if not match:
        return None
    return STATUS_BY_STATE.get(match.group(1).casefold())


def gate(labels, app_id, has_key):
    if CASCADE not in labels:
        return False, f"Not a cascade record (no `{CASCADE}` label); nothing to do."
    if not app_id or not has_key:
        return (
            False,
            "The Project's GitHub App isn't set up (PROJECT_APP_ID, PROJECT_APP_PRIVATE_KEY); skipping.",
        )
    return True, "Setting the cascade record's Status."


def apply(writer, content_id, body, project_owner, project_number):
    status = status_for(body)
    if status is None:
        print("::notice::The record has no State line this rule knows; Status left as is.")
        return
    project = writer.project(project_owner, project_number)
    set_item_status(writer, project, content_id, option_for(project, status))
    print(f"Cascade record: {status}")


def _event():
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as handle:
        return json.load(handle)


def main(mode):
    issue = _event()["issue"]
    if mode == "gate":
        ready, message = gate(
            [label["name"] for label in issue.get("labels", [])],
            os.environ.get("PROJECT_APP_ID", ""),
            os.environ.get("HAS_APP_KEY") == "true",
        )
        print(message if ready else f"::notice::{message}")
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"ready={'true' if ready else 'false'}\n")
        return
    from graphql_client import ProjectClient

    apply(
        ProjectClient(os.environ["PROJECT_TOKEN"]),
        issue["node_id"],
        issue.get("body"),
        os.environ["PROJECT_OWNER"],
        int(os.environ["PROJECT_NUMBER"]),
    )


if __name__ == "__main__":
    main(sys.argv[1])
