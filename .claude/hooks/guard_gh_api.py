#!/usr/bin/env python3
"""PreToolUse hook on Bash: keep agents' `gh api` writes inside what the workflow allows.

Abhelm's cloud sessions reach GitHub through `gh api` (REST), so writes can't simply be denied
as Breach does. Instead every `gh api` call's method and endpoint are worked out the way gh
does (the last -X/--method, otherwise POST when a field flag is given, otherwise GET), and a
write is blocked when it is one of the owner's actions (docs/process/workflow.md, "Human-only"):

- merging a PR, or turning on auto-merge
- closing an issue (a PR closes it with `Closes #N` when the owner merges)
- repository settings, rulesets, branch protection, secrets, Pages, hooks, collaborators
- creating, editing or deleting repository labels or milestones (github-sync does that)
- dispatching a workflow that is not on ALLOWED_DISPATCH
- editing git refs through the API (push with git instead)
- any DELETE, except removing a label from an issue or PR (`issues/N/labels/<name>`)

Reads (GET) are always allowed. It reads every command in the line: after ; & | ( and
newlines, past VAR=value prefixes, inside $(...), backticks, `sh -c '...'` and eval. It fails
closed: a `gh api` it can't parse is blocked, and so is a line naming gh and api more often
than it found gh api calls in command position (a wrapper, a variable, or text that only
mentions it). Exit 2 blocks the call and shows stderr to Claude; exit 0 allows it.

Known limit: an alias, function or script that runs gh is not seen. The token's own
permissions and the ruleset on main are the other layers.
"""

import json
import os
import re
import shlex
import sys

ALLOWED_DISPATCH = set()  # workflow file names agents may start, e.g. {"bench.yml"}

GUIDE = (
    "This GitHub write is the owner's to make (docs/process/workflow.md, 'Human-only').\n"
    "Agents may open and edit PRs, open issues, comment, and add existing labels to an issue.\n"
    "If the workflow needs this action, stop and ask the owner."
)

DENIED = [
    (re.compile(r"/pulls/\d+/merge$"), "merging a PR"),
    (re.compile(r"/auto_merge$|/ccr/auto_merge"), "auto-merge"),
    (re.compile(r"^/?repos/[^/]+/[^/]+$"), "repository settings"),
    (re.compile(r"/(rulesets|branches/[^ ]+/protection|secrets|variables|pages|hooks|"
                r"collaborators|keys|environments|actions/permissions)(/|$)"), "repository settings"),
    (re.compile(r"^/?repos/[^/]+/[^/]+/(labels|milestones)(/|$)"), "repository labels or milestones"),
    (re.compile(r"/git/refs(/|$)"), "git refs (push with git)"),
]
DISPATCH = re.compile(r"/actions/workflows/([^/]+)/dispatches$")
RERUN = re.compile(r"/actions/runs/\d+/(rerun|rerun-failed-jobs|cancel)$")
ISSUE = re.compile(r"/(issues|pulls)/\d+$")
UNLABEL = re.compile(r"/issues/\d+/labels/[^/]+$")

MENTION = re.compile(r"\bgh(?:\.exe)?\s+api\b")
SHELLS = {"sh", "bash", "zsh", "dash"}
SHORT_BOOL = set("i")
SHORT_VALUE = {"X": "method", "f": "field", "F": "field", "H": None, "p": None, "q": None, "t": None}
LONG_BOOL = {"--include", "--paginate", "--slurp", "--silent", "--verbose"}
LONG_VALUE = {
    "--method": "method",
    "--field": "field",
    "--raw-field": "field",
    "--input": "input",
    "--header": None,
    "--preview": None,
    "--jq": None,
    "--template": None,
    "--cache": None,
    "--hostname": None,
}
OPERATOR = re.compile(r"^[;&|()\n]+$")


class Unparseable(Exception):
    pass


def tokens(text):
    lex = shlex.shlex(text.replace("`", "\n"), posix=True, punctuation_chars=";&|()\n")
    lex.whitespace = " \t\r"
    lex.whitespace_split = True
    return list(lex)


def simple_commands(text):
    """Yield each simple command's words, recursing into sh -c and eval."""
    current = []
    for tok in tokens(text) + [";"]:
        if OPERATOR.match(tok):
            if current:
                yield from expand(current)
            current = []
        else:
            current.append(tok)


def expand(words):
    i = 0
    while i < len(words) and (re.match(r"^\w+=", words[i]) or words[i] == "$"):
        i += 1
    words = words[i:]
    if not words:
        return
    cmd = name(words[0])
    if cmd in SHELLS and "-c" in words[1:]:
        at = words.index("-c", 1)
        if at + 1 < len(words):
            yield from simple_commands(words[at + 1])
        return
    if cmd == "eval":
        yield from simple_commands(" ".join(words[1:]))
        return
    yield words


def name(word):
    base = os.path.basename(word.replace("\\", "/")).lower()
    return base[:-4] if base.endswith(".exe") else base


def parse_call(args):
    """(method, endpoint, fields, has_input) for the words after `api`."""
    method, endpoint, fields, has_input = None, None, [], False
    i = 0
    while i < len(args):
        tok = args[i]
        kind, value = None, None
        if tok.startswith("--") and tok != "--":
            flag, eq, value = tok.partition("=")
            if flag in LONG_VALUE:
                if not eq:
                    i += 1
                    if i >= len(args):
                        raise Unparseable(f"{flag} has no value")
                    value = args[i]
                kind = LONG_VALUE[flag]
            elif flag not in LONG_BOOL:
                raise Unparseable(f"unknown flag {flag}")
        elif tok.startswith("-") and len(tok) > 1:
            chars = tok[1:]
            for j, c in enumerate(chars):
                if c in SHORT_BOOL:
                    continue
                if c not in SHORT_VALUE:
                    raise Unparseable(f"unknown flag -{c}")
                rest = chars[j + 1 :]
                if rest:
                    value = rest[1:] if rest.startswith("=") else rest
                else:
                    i += 1
                    if i >= len(args):
                        raise Unparseable(f"-{c} has no value")
                    value = args[i]
                kind = SHORT_VALUE[c]
                break
        elif endpoint is None:
            endpoint = tok
        if kind == "method":
            method = value.upper()
        elif kind == "field":
            fields.append(value)
        elif kind == "input":
            has_input = True
        i += 1
    if endpoint is None:
        raise Unparseable("no endpoint")
    if method is None:
        method = "POST" if (fields or has_input) else "GET"
    return method, endpoint.split("?")[0].rstrip("/"), fields, has_input


def verdict(method, endpoint, fields, has_input):
    """None when allowed, otherwise the reason it is blocked."""
    if method == "GET":
        return None
    if method == "DELETE":
        return None if UNLABEL.search(endpoint) else "DELETE"
    for pattern, reason in DENIED:
        if pattern.search(endpoint):
            return reason
    dispatch = DISPATCH.search(endpoint)
    if dispatch and dispatch.group(1) not in ALLOWED_DISPATCH:
        return f"dispatching {dispatch.group(1)}"
    if RERUN.search(endpoint):
        return None
    if ISSUE.search(endpoint):
        if any(re.match(r"^state=closed$", f.strip(), re.I) for f in fields):
            return "closing an issue or PR"
        if has_input:
            return "an --input body on an issue or PR (can't check it for state=closed)"
    return None


def gh_api_calls(text):
    return [
        parse_call(words[2:])
        for words in simple_commands(text)
        if name(words[0]) == "gh" and len(words) > 1 and words[1] == "api"
    ]


def mentions(text):
    count = len(MENTION.findall(text))
    if count == 0 and re.search(r"\bgh\b", text) and re.search(r"\bapi\b", text):
        count = 1
    return count


def main() -> int:
    try:
        event = json.load(sys.stdin)
        command = event["tool_input"]["command"]
    except (ValueError, KeyError, TypeError) as exc:
        print(f"guard_gh_api: could not read the event ({exc!r})", file=sys.stderr)
        return 2

    try:
        calls = gh_api_calls(command)
    except (ValueError, Unparseable) as exc:
        if mentions(command):
            print(f"guard_gh_api: could not parse a gh api command ({exc}).\n{GUIDE}", file=sys.stderr)
            return 2
        return 0

    if len(calls) < mentions(command):
        print(
            "guard_gh_api: this line names gh api where the hook can't follow it (a wrapper, a\n"
            "variable, or text that only mentions it). Run gh api on its own, or search with the\n"
            "Grep tool.",
            file=sys.stderr,
        )
        return 2

    blocked = [r for r in (verdict(*call) for call in calls) if r]
    if blocked:
        print(f"Blocked gh api: {', '.join(blocked)}.\n{GUIDE}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
