#!/usr/bin/env python3
"""Whether a PR changes the game (spec 0003 step 7b): its diff touches what a capture plays
(`crates/`, `frontends/`, `content/`, `scenarios/`, `Cargo.toml`, `Cargo.lock`), `.md` files
excepted. Docs, specs, CI, `xtask/` and workflows alone don't. Decided by the files changed,
never by the commit type.

Usage: is_game_change.py <base-ref>  - prints `game=true|false`, and appends it to
$GITHUB_OUTPUT when set.
"""
import os
import subprocess
import sys

FOLDERS = ("crates/", "frontends/", "content/", "scenarios/")
FILES = ("Cargo.toml", "Cargo.lock")


def is_game_change(paths: list) -> bool:
    return any(
        not path.endswith(".md") and (path.startswith(FOLDERS) or path in FILES)
        for path in paths
    )


def changed(base: str) -> list:
    """The paths changed since <base>'s merge base with HEAD."""
    out = subprocess.run(["git", "diff", "--name-only", f"{base}...HEAD"],
                         check=True, capture_output=True, text=True).stdout
    return [line for line in out.splitlines() if line]


def main(arguments: list) -> int:
    if len(arguments) != 1:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    line = f"game={'true' if is_game_change(changed(arguments[0])) else 'false'}"
    print(line)
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
            out.write(line + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
