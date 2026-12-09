#!/usr/bin/env python3
"""One scenario's part of a showcase capture (spec 0003 step 7b), from the `capture.json`
that `abhelm-glyph capture` writes (step 7a): its asset names, the screens its stills are
cut from, and its entry in the PR's record.

A still is cut at its capture moment's screen. A moment with no screen (`key` without a
command) has no still.

Usage:
  entry.py prefix <pr|label> <sha> <scenario>      - prints pr<N>-<sha7>-<scenario>, or
                                                     <label>-<sha7>-<scenario> (playtest)
  entry.py stills <capture.json>                   - prints "<moment> <screen>" lines
  entry.py entry <capture.json> <base-url> <prefix> - prints the entry
"""
import json
import sys

MOMENTS = ("first", "key", "midpoint", "last")


def prefix(source, sha: str, scenario: str) -> str:
    """A PR's number names a showcase capture (`pr<N>`); a label such as `playtest` names a
    capture made from another scenario source (step 12)."""
    label = f"pr{source}" if str(source).isdigit() else source
    return f"{label}-{sha[:7]}-{scenario}"


def stills(capture: dict) -> list:
    moments = capture["moments"]
    return [(m, moments[m]) for m in MOMENTS if moments.get(m) is not None]


def scenario_entry(capture: dict, base_url: str, name_prefix: str) -> dict:
    return {
        "name": capture["scenario"],
        "seed": capture["seed"],
        "clip": f"{base_url}/{name_prefix}.webm",
        "stills": {m: f"{base_url}/{name_prefix}-{m}.webp" for m, _ in stills(capture)},
        "moments": capture["moments"],
        "last_tick": capture["last_tick"],
        "screens": capture["screens"],
        "last_screen": capture["last_screen"],
    }


def assets(made: dict) -> list:
    """The release assets a scenario's entry names: its clip, then its stills."""
    urls = [made["clip"], *(made["stills"][m] for m in MOMENTS if m in made["stills"])]
    return [url.rsplit("/", 1)[1] for url in urls]


def main(arguments: list) -> int:
    command = arguments[0] if arguments else ""
    if command == "prefix" and len(arguments) == 4:
        print(prefix(arguments[1], arguments[2], arguments[3]))
    elif command == "stills" and len(arguments) == 2:
        with open(arguments[1], encoding="utf-8") as f:
            for moment, screen in stills(json.load(f)):
                print(moment, screen)
    elif command == "entry" and len(arguments) == 4:
        with open(arguments[1], encoding="utf-8") as f:
            print(json.dumps(scenario_entry(json.load(f), arguments[2], arguments[3]), indent=1))
    else:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
