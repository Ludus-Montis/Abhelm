#!/usr/bin/env python3
"""One scenario's part of a showcase capture (spec 0003 step 7b), from the `capture.json`
that `abhelm-glyph capture` writes (step 7a): its asset names, the screens its stills are
cut from, and its entry in the PR's record.

A still is cut at its capture moment's screen. A moment with no screen (`key` without a
command) has no still. After the clock's screens come the inspect screens (spec 0137 step
11): one per percept, `inspect<NN>.ppm`, each held in the clip for HOLD_FRAMES frames and
each with a still of its own, the capture moment `inspect<NN>`.

Usage:
  entry.py prefix <pr|label> <sha> <scenario>      - prints pr<N>-<sha7>-<scenario>, or
                                                     <label>-<sha7>-<scenario> (playtest)
  entry.py stills <capture.json>                   - prints "<moment> <screen file>" lines
  entry.py frames <capture.json>                   - prints the clip's screen files, in order
  entry.py entry <capture.json> <base-url> <prefix> [behaviours.json]
                                                   - prints the entry, with the behaviours'
                                                     results (behaviours.py check) if given
"""

import json
import sys

MOMENTS = ("first", "key", "midpoint", "last")
HOLD_FRAMES = 90  # an inspect screen's time in the clip: 3 s at capture.sh's 30 a second


def screen_file(index: int) -> str:
    return f"screen{index:08d}.ppm"


def inspect_moments(capture: dict) -> list:
    """Each inspect screen's capture moment, which is also its file's stem, in list order."""
    return [f"inspect{i:02d}" for i in range(capture.get("inspect_screens") or 0)]


def frames(capture: dict) -> list:
    """The clip's screen files: the clock's screens, then each inspect screen held."""
    held = [f"{m}.ppm" for m in inspect_moments(capture) for _ in range(HOLD_FRAMES)]
    return [screen_file(i) for i in range(capture["screens"])] + held


def prefix(source, sha: str, scenario: str) -> str:
    """A PR's number names a showcase capture (`pr<N>`); a label such as `playtest` names a
    capture made from another scenario source (step 12)."""
    label = f"pr{source}" if str(source).isdigit() else source
    return f"{label}-{sha[:7]}-{scenario}"


def stills(capture: dict) -> list:
    """Each still's capture moment and the screen file it is cut from, in showing order."""
    moments = capture["moments"]
    clock = [(m, screen_file(moments[m])) for m in MOMENTS if moments.get(m) is not None]
    return clock + [(m, f"{m}.ppm") for m in inspect_moments(capture)]


def scenario_entry(capture: dict, base_url: str, name_prefix: str, behaviours=None) -> dict:
    """The scenario's entry; `behaviours` (behaviours.py's results) is listed when not empty."""
    entry = {
        "name": capture["scenario"],
        "seed": capture["seed"],
        "clip": f"{base_url}/{name_prefix}.webm",
        "stills": {m: f"{base_url}/{name_prefix}-{m}.webp" for m, _ in stills(capture)},
        "moments": capture["moments"],
        "last_tick": capture["last_tick"],
        "screens": capture["screens"],
        "last_screen": capture["last_screen"],
    }
    if behaviours:
        entry["behaviours"] = behaviours
    return entry


def assets(made: dict) -> list:
    """The release assets a scenario's entry names: its clip, then its stills in order."""
    urls = [made["clip"], *made["stills"].values()]
    return [url.rsplit("/", 1)[1] for url in urls]


def main(arguments: list) -> int:
    command = arguments[0] if arguments else ""
    if command == "prefix" and len(arguments) == 4:
        print(prefix(arguments[1], arguments[2], arguments[3]))
    elif command == "stills" and len(arguments) == 2:
        with open(arguments[1], encoding="utf-8") as f:
            for moment, screen in stills(json.load(f)):
                print(moment, screen)
    elif command == "frames" and len(arguments) == 2:
        with open(arguments[1], encoding="utf-8") as f:
            print("\n".join(frames(json.load(f))))
    elif command == "entry" and len(arguments) in (4, 5):
        with open(arguments[1], encoding="utf-8") as f:
            made = json.load(f)
        results = None
        if len(arguments) == 5:
            with open(arguments[4], encoding="utf-8") as f:
                results = json.load(f)
        print(json.dumps(scenario_entry(made, arguments[2], arguments[3], results), indent=1))
    else:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
