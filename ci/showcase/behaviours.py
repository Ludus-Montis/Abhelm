#!/usr/bin/env python3
"""Behaviours a spec declares and a capture checks (spec 0275 step 2, Decision 0275-1).

A spec's fenced `json behaviours` block lists behaviours, each with an `id` and a `check`:
at `moment`, select the records `in` a recorded collection of `views.json` whose fields
match `where`, and pass when one of them matches `expect` as a subset (objects by subset,
lists and scalars by equality). A scenario's `shows` lists `NNNN/id` names. A result is
`shown`, `not_shown`, or `unknown` (with a reason) for a spec or id that isn't found, a
block that isn't valid JSON, a duplicate id, or a capture with no `views.json`: checks are
advisory (Decision 0275-1), so the capture carries on. Checks read the
recorded perceived view only, and the results don't depend on the order of entries.

Usage:
  behaviours.py check <scenario.json> <views.json> <specs-dir> - prints the results as JSON
"""

import glob
import json
import os
import re
import sys

SHOWN, NOT_SHOWN, UNKNOWN = "shown", "not_shown", "unknown"
BLOCK = re.compile(r"^```json behaviours\n(.*?)^```", re.DOTALL | re.MULTILINE)


def matches(record, expect) -> bool:
    """`expect` is a subset of `record`: objects by subset, lists and scalars by equality."""
    if isinstance(expect, dict):
        return isinstance(record, dict) and all(
            key in record and matches(record[key], want) for key, want in expect.items()
        )
    return record == expect


def spec_block(path: str) -> list:
    """The behaviours a spec file declares; none if it has no block. Raises ValueError for
    a block that isn't a JSON list of objects."""
    with open(path, encoding="utf-8") as f:
        found = BLOCK.search(f.read())
    if not found:
        return []
    block = json.loads(found.group(1))
    if not isinstance(block, list) or not all(isinstance(b, dict) and "id" in b for b in block):
        raise ValueError("not a list of behaviours with ids")
    return block


def load_specs(specs_dir: str) -> dict:
    """Each spec's behaviours, by its number; a spec whose block is malformed maps to the
    reason, a string."""
    specs = {}
    for path in sorted(glob.glob(os.path.join(specs_dir, "[0-9]*-*.md"))):
        number = os.path.basename(path).split("-", 1)[0]
        try:
            specs[number] = spec_block(path)
        except ValueError as error:  # json.JSONDecodeError is one
            specs[number] = f"the `json behaviours` block of spec {number} is not valid JSON: {error}"
    return specs


def run_check(check: dict, views: dict) -> tuple:
    """The status, and the index of the first percept of the last moment the check selected
    and found (the one whose inspect screen shows the behaviour), else None."""
    view = views.get(check["moment"]) or {}
    select = check["select"]
    records = view.get(select["in"], [])
    for index, record in enumerate(records):
        if matches(record, select.get("where", {})) and matches(record, check["expect"]):
            on_inspect = check["moment"] == "last" and select["in"] == "percepts"
            return SHOWN, index if on_inspect else None
    return NOT_SHOWN, None


def check_scenario(shows: list, views, specs: dict) -> dict:
    """The result of each name in `shows`, keyed and ordered by name. `views` is the
    recorded view, or a string saying why there is none."""
    results = {}
    for name in sorted(set(shows)):
        number, _, identifier = name.partition("/")
        entries = specs.get(number, [])
        found = [b for b in entries if isinstance(entries, list) and b["id"] == identifier]
        if isinstance(entries, str):
            results[name] = {"status": UNKNOWN, "reason": entries}
        elif isinstance(views, str):
            results[name] = {"status": UNKNOWN, "reason": views}
        elif not found:
            reason = f"no behaviour {identifier!r} in spec {number}"
            results[name] = {"status": UNKNOWN, "reason": reason}
        elif len(found) > 1:
            results[name] = {"status": UNKNOWN, "reason": f"duplicate id {identifier!r} in spec {number}"}
        else:
            status, percept = run_check(found[0]["check"], views)
            results[name] = {"status": status, "shows": found[0].get("shows", "")}
            if percept is not None:
                results[name]["percept"] = percept
    return results


def main(arguments: list) -> int:
    if len(arguments) != 4 or arguments[0] != "check":
        print(__doc__.strip(), file=sys.stderr)
        return 2
    with open(arguments[1], encoding="utf-8") as f:
        shows = json.load(f).get("shows", [])
    views = {}
    if shows:
        try:
            with open(arguments[2], encoding="utf-8") as f:
                views = json.load(f)
        except (OSError, ValueError) as error:
            views = f"no usable views.json ({arguments[2]}): {error}"
    print(json.dumps(check_scenario(shows, views, load_specs(arguments[3])), indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
