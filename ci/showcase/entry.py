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
  entry.py stills <capture.json> [behaviours.json] - prints "<moment> <screen file>" lines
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


def _behaviour_stills(capture: dict, behaviours: dict) -> dict:
    """Group by key: each inspect screen that shows any behaviour, by inspect moment, with
    its behaviours' names in name order. The key is the screen the checks evaluated on, not
    the percept's subject (the owner, on #324)."""
    grouped = {}
    for name in sorted(behaviours):
        percept = behaviours[name].get("percept")
        if percept is not None and 0 <= percept < (capture.get("inspect_screens") or 0):
            grouped.setdefault(f"inspect{percept:02d}", []).append(name)
    return grouped


def _still_name(moment: str, names: list) -> str:
    """The behaviour's identifier (`0137/likened` is `likened`) when the still shows one,
    else `screenshot<NN>`, its inspect index."""
    if len(names) == 1:
        return names[0].partition("/")[2]
    return "screenshot" + moment.removeprefix("inspect")


def stills(capture: dict, behaviours=None) -> list:
    """Each still's capture moment and the screen file it is cut from, in showing order. A
    clock still whose screen digest equals the one before it is left out (Decision 0275-2);
    an inspect still is named after its one behaviour, or `screenshot<NN>` for several."""
    moments = capture["moments"]
    digests = capture.get("screen_digests")
    clock, before = [], None
    for m in MOMENTS:
        if moments.get(m) is None:
            continue
        digest = digests[moments[m]] if digests else None
        if digest is None or digest != before:
            clock.append((m, screen_file(moments[m])))
        before = digest
    named = _behaviour_stills(capture, behaviours or {})
    return clock + [(_still_name(m, named[m]) if m in named else m, f"{m}.ppm")
                    for m in inspect_moments(capture)]


def captions(capture: dict, behaviours=None) -> dict:
    """Each named still's caption, a list: every behaviour on its screen in name order, each
    with its `shows` sentence and result."""
    behaviours = behaviours or {}
    return {
        _still_name(moment, names): [
            {"caption": behaviours[n].get("shows") or n, "status": behaviours[n]["status"]}
            for n in names]
        for moment, names in sorted(_behaviour_stills(capture, behaviours).items())
    }


def scenario_entry(capture: dict, base_url: str, name_prefix: str, behaviours=None) -> dict:
    """The scenario's entry; `behaviours` (behaviours.py's results) is listed when not empty."""
    entry = {
        "name": capture["scenario"],
        "seed": capture["seed"],
        "clip": f"{base_url}/{name_prefix}.webm",
        "stills": {m: f"{base_url}/{name_prefix}-{m}.webp" for m, _ in stills(capture, behaviours)},
        "captions": captions(capture, behaviours),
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
    elif command == "stills" and len(arguments) in (2, 3):
        with open(arguments[1], encoding="utf-8") as f:
            made = json.load(f)
        results = None
        if len(arguments) == 3:
            with open(arguments[2], encoding="utf-8") as f:
                results = json.load(f)
        for moment, screen in stills(made, results):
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
