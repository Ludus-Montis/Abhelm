#!/usr/bin/env python3
"""The playtest record (spec 0003 step 12): the agent playtester's recorded command scripts
(`playtests/<name>.json`, a scenario each) replayed through the showcase capture
(`capture.sh`, the same pipeline with a different scenario source), each with its playtest
report (`playtests/<name>.md`: what it learned, where it got stuck).

`playtests.json`, on the pre-release `playtests`, holds the last replay of every recorded
script; each run replays them all and replaces it whole, so the assets of the record before
are let go unless the new one names them.

Usage:
  playtest_record.py record <capture.json> <playtests-dir>   - prints the playtest record
  playtest_record.py removed <old.json> <new.json>           - prints the asset names to delete
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from entry import assets  # noqa: E402


def _report(folder: str, name: str):
    path = os.path.join(folder, f"{name}.md")
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8") as f:
        return f.read()


def record(capture: dict, folder: str) -> dict:
    """The playtest record: the capture's run, and each replay with its report."""
    return {
        "version": 1,
        **{k: capture[k] for k in ("commit", "date", "release", "run")},
        "playtests": [dict(made, report=_report(folder, made["name"]))
                      for made in capture["scenarios"]],
    }


def removed(old: dict, new: dict) -> list:
    kept = {name for made in new.get("playtests", []) for name in assets(made)}
    return [name for made in old.get("playtests", []) for name in assets(made)
            if name not in kept]


def _read(path: str) -> dict:
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def main(arguments: list) -> int:
    command, rest = (arguments[0], arguments[1:]) if arguments else ("", [])
    if command == "record" and len(rest) == 2:
        print(json.dumps(record(_read(rest[0]), rest[1]), indent=1))
    elif command == "removed" and len(rest) == 2:
        old = _read(rest[0]) if os.path.isfile(rest[0]) else {}
        for name in removed(old, _read(rest[1])):
            print(name)
    else:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
