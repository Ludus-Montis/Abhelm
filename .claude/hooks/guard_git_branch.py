#!/usr/bin/env python3
"""PreToolUse hook on Bash: no commits or pushes to main, and only Conventional Branches pushed.

CLAUDE.md: every change goes on a branch and through a PR that the owner merges. This hook
blocks, in any command of the line:
- `git commit` while the checked-out branch is `main`
- `git push` naming `main` as a destination (`main`, `HEAD:main`, `x:refs/heads/main`)
- `git push` while on `main` with no refspec
- `git push` of the current branch when its name is not a Conventional Branch
  (feature/, fix/, bugfix/, hotfix/, release/ or chore/, then lowercase kebab-case)
Exit 2 blocks the call and shows stderr to Claude; exit 0 allows it.

Known limit: aliases and scripts that run git are not seen; the ruleset on main is the
other layer.
"""

import json
import re
import shlex
import subprocess
import sys

BRANCH = re.compile(r"^(feature|fix|bugfix|hotfix|release|chore)/[a-z0-9]+(-[a-z0-9]+)*$")
SEPARATORS = re.compile(r"&&|\|\||[;|&\n()`]|\$\(")
# Redirections (2>&1, >file, 2>> log, <in) are not arguments; drop them before splitting.
REDIRECT = re.compile(r"\d*>&\d*-?|\d*>>?\s*[^\s;&|]+|<\s*[^\s;&|]+")
GUIDE = (
    "Every change goes on a Conventional Branch and through a PR the owner merges (CLAUDE.md).\n"
    "Create one from main: git checkout -b <feature|fix|chore>/<kebab-case-description>"
)


def current_branch(cwd=None):
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--abbrev-ref", "HEAD"], capture_output=True, text=True,
            check=False, cwd=cwd,
        )
        return out.stdout.strip() or None
    except OSError:
        return None


def git_args(words):
    """The words after `git` (skipping -C <dir> and -c k=v), or None if not a git command."""
    while words and re.match(r"^\w+=", words[0]):
        words = words[1:]
    if not words or not words[0].endswith("git"):
        return None, None
    args, cwd, i = words[1:], None, 0
    while i < len(args) and args[i].startswith("-"):
        if args[i] in ("-C", "-c"):
            if args[i] == "-C" and i + 1 < len(args):
                cwd = args[i + 1]
            i += 2
        else:
            i += 1
    return args[i:], cwd


def problem(words, branch_of=current_branch):
    args, cwd = git_args(words)
    if not args:
        return None
    sub, rest = args[0], args[1:]
    if sub == "commit":
        return "committing on main" if branch_of(cwd) == "main" else None
    if sub != "push":
        return None
    positional = [a for a in rest if not a.startswith("-")]
    refspecs = positional[1:]
    for spec in refspecs:
        dest = spec.split(":")[-1].lstrip("+")
        if dest in ("main", "refs/heads/main"):
            return "pushing to main"
    branch = branch_of(cwd)
    if not refspecs:
        if branch == "main":
            return "pushing main"
        if branch and branch != "HEAD" and not BRANCH.match(branch):
            return f"pushing '{branch}', which is not a Conventional Branch"
    for spec in refspecs:
        dest = spec.split(":")[-1].lstrip("+").removeprefix("refs/heads/")
        if dest == "HEAD":
            dest = branch or "HEAD"
        if dest == "main":
            return "pushing main"
        if not BRANCH.match(dest):
            return f"pushing to '{dest}', which is not a Conventional Branch"
    return None


def main() -> int:
    try:
        event = json.load(sys.stdin)
        command = event["tool_input"]["command"]
    except (ValueError, KeyError, TypeError) as exc:
        print(f"guard_git_branch: could not read the event ({exc!r})", file=sys.stderr)
        return 2
    for segment in SEPARATORS.split(REDIRECT.sub(" ", command)):
        try:
            words = shlex.split(segment)
        except ValueError:
            words = segment.split()
        reason = problem(words)
        if reason:
            print(f"Blocked: {reason}.\n{GUIDE}", file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
