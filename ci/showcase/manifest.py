#!/usr/bin/env python3
"""The showcase's records (spec 0003 step 7b; Decisions 0075-2). Each PR has its own
showcase record, `pr-<N>.json` on the pre-release `showcase-index`, written only by that
PR's runs (one concurrency group a PR), so two PRs never write the same file.
`manifest.json`, which the site reads, is built from every record: every capture, newest
first, each with its PR's number, title, state, link and showcase category (`milestone`,
`areas`, `type`; Decision 0075-2), taken from the PR's event and refreshed on close.

Retention (as in Breach): an open PR keeps its last two captures; once it closes, merged or
not, only its last. A capture of a commit already captured replaces it (its assets keep
their names).

Usage (add and close print the assets to delete, "<release> <name>" a line):
  manifest.py add <record.json> <capture.json> <event.json>
  manifest.py close <record.json> <event.json>
  manifest.py merge <manifest.json> <milestones.json> <record.json>...
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from entry import assets  # noqa: E402

KEPT_OPEN = 2
KEPT_CLOSED = 1
CARRIED = ("title", "state", "url", "closed_at", "milestone", "areas", "type")
AREA = "area:"


def commit_type(title: str):
    """The type of a Conventional Commit title (`type(scope)!: summary`), or None."""
    head, colon, _ = title.partition(":")
    kind = head.split("(", 1)[0].rstrip("!").strip()
    return kind if colon and kind.isalpha() else None


def filing(event: dict) -> dict:
    """The PR's fields a record carries, from its pull_request event."""
    pull = event["pull_request"]
    milestone = pull.get("milestone") or {}
    labels = [label["name"] for label in pull.get("labels") or []]
    return {
        "pr": pull["number"],
        "title": pull["title"],
        "url": pull["html_url"],
        "milestone": milestone.get("title"),
        "areas": sorted(name[len(AREA):] for name in labels if name.startswith(AREA)),
        "type": commit_type(pull["title"]),
    }


def new_record(event: dict) -> dict:
    return {**filing(event), "state": "open", "captures": []}


def _removed(captures: list) -> list:
    return [
        (capture["release"], name)
        for capture in captures
        for made in capture["scenarios"]
        for name in assets(made)
    ]


def _kept(record: dict, keep: int) -> tuple:
    captures = record["captures"]
    cut = max(len(captures) - keep, 0)
    return dict(record, captures=captures[cut:]), _removed(captures[:cut])


def add_capture(record: dict, capture: dict) -> tuple:
    captures = [c for c in record["captures"] if c["commit"] != capture["commit"]]
    return _kept(dict(record, captures=[*captures, capture]), KEPT_OPEN)


def close(record: dict, event: dict) -> tuple:
    pull = event["pull_request"]
    closed = dict(record, **filing(event), state="merged" if pull.get("merged") else "closed",
                  closed_at=pull.get("closed_at"))
    return _kept(closed, KEPT_CLOSED)


def shown_names(capture: dict) -> set:
    """The behaviours (`NNNN/id`) a capture shows: those whose result is `shown`."""
    return {
        name
        for made in capture["scenarios"]
        for name, result in (made.get("behaviours") or {}).items()
        if result.get("status") == "shown"
    }


def _listed(commit: str, shas: list) -> bool:
    return any(commit.startswith(sha) for sha in shas)


def displays(captures: list, milestones: dict) -> dict:
    """Each capture's display, `shown` or `folded`, by commit (Decision 0275-4). A capture is
    shown when it first shows a behaviour, is the latest to show one, or is listed in
    `add`; `remove` folds it regardless. Derived from the date and the commit only, so the
    order the records are read in changes nothing."""
    ordered = sorted(captures, key=lambda c: (c["date"], c["commit"]))
    first, latest = {}, {}
    for capture in ordered:
        for name in shown_names(capture):
            first.setdefault(name, capture["commit"])
            latest[name] = capture["commit"]
    marked = set(first.values()) | set(latest.values())
    add, remove = milestones.get("add", []), milestones.get("remove", [])
    return {
        c["commit"]: "shown"
        if not _listed(c["commit"], remove) and (c["commit"] in marked or _listed(c["commit"], add))
        else "folded"
        for c in ordered
    }


def merge(records: list, milestones=None) -> dict:
    captures = [
        {"pr": record["pr"], **{k: record[k] for k in CARRIED if k in record}, **capture}
        for record in records
        for capture in record["captures"]
    ]
    shown = displays(captures, milestones or {})
    captures = [dict(c, display=shown[c["commit"]]) for c in captures]
    captures.sort(key=lambda c: c["date"], reverse=True)
    return {"version": 1, "captures": captures}


def _read(path: str) -> dict:
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def _record(path: str, event: dict) -> dict:
    if os.path.exists(path):
        return dict(_read(path), **filing(event))
    return new_record(event)


def _write(path: str, data: dict) -> None:
    with open(path, "w", encoding="utf-8") as out:
        json.dump(data, out, indent=1)


def main(arguments: list) -> int:
    command, rest = (arguments[0], arguments[1:]) if arguments else ("", [])
    if command == "add" and len(rest) == 3:
        path, capture_path, event_path = rest
        event = _read(event_path)
        record, removed = add_capture(_record(path, event), _read(capture_path))
    elif command == "close" and len(rest) == 2:
        path, event_path = rest
        event = _read(event_path)
        record, removed = close(_record(path, event), event)
    elif command == "merge" and len(rest) > 2:
        _write(rest[0], merge([_read(p) for p in rest[2:]], _read(rest[1])))
        return 0
    else:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    _write(path, record)
    for release, name in removed:
        print(release, name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
