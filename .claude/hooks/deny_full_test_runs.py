#!/usr/bin/env python3
"""PreToolUse hook on Bash: block local runs of a whole test suite, which is CI's job.

CLAUDE.md: CI is the test runner. A session runs only the test it is writing, red then
green. So a `cargo test` / `cargo t` / `cargo nextest run` is allowed only with a filter
(a test-name argument, `--test <file>`, or nextest's `-E <expr>`), and `cargo llvm-cov`
(the coverage run) is never run locally. Exit 2 blocks the call and shows stderr to
Claude; exit 0 allows it.

Known limit: a wrapper script or alias that runs cargo is not seen. The settings deny
rules and CI are the other layers.
"""

import json
import re
import shlex
import sys

GUIDE = (
    "The full suite and coverage run in CI, not in a session (CLAUDE.md). Run the one test\n"
    "you are writing instead, e.g.\n"
    "  cargo test -p abhelm-sim <test_name>\n"
    "  cargo nextest run -p abhelm-sim -E 'test(<test_name>)'"
)

SEPARATORS = re.compile(r"&&|\|\||[;|&\n()`]|\$\(")
# Redirections (2>&1, >file, 2>> log, <in) are not arguments; drop them before splitting.
REDIRECT = re.compile(r"\d*>&\d*-?|\d*>>?\s*[^\s;&|]+|<\s*[^\s;&|]+")
# Flags of cargo test / nextest run that take a value (so the value is not a filter).
VALUE_FLAGS = {
    "-p", "--package", "--exclude", "--features", "-F", "--target", "--profile", "-j",
    "--jobs", "--manifest-path", "--color", "--message-format", "--target-dir", "--config",
    "-Z", "--bin", "--example", "--bench", "--test-threads", "--partition", "--cargo-profile",
}
FILTER_FLAGS = {"--test", "-E", "--filter-expr"}


def words_of(segment):
    try:
        return shlex.split(segment)
    except ValueError:
        return segment.split()


def blocked(words):
    """True when these words are a cargo test run without a filter."""
    while words and re.match(r"^\w+=", words[0]):
        words = words[1:]
    if len(words) < 2 or not words[0].endswith("cargo"):
        return False
    rest = words[1:]
    while rest and rest[0].startswith("+"):  # toolchain, e.g. cargo +nightly
        rest = rest[1:]
    if not rest:
        return False
    if rest[0] == "llvm-cov":
        return not any(a in ("--version", "-V", "--help", "-h") for a in rest[1:])
    if rest[0] in ("test", "t"):
        args = rest[1:]
    elif rest[0] == "nextest" and len(rest) > 1 and rest[1] == "run":
        args = rest[2:]
    else:
        return False
    i = 0
    while i < len(args):
        arg = args[i]
        if arg == "--":
            # Words after -- go to the test binary; a bare word there is a filter too.
            return not any(not a.startswith("-") for a in args[i + 1 :])
        if arg in FILTER_FLAGS or arg.split("=")[0] in FILTER_FLAGS:
            return False
        if arg in VALUE_FLAGS:
            i += 2
            continue
        if not arg.startswith("-"):
            return False
        i += 1
    return True


def main() -> int:
    try:
        event = json.load(sys.stdin)
        command = event["tool_input"]["command"]
    except (ValueError, KeyError, TypeError) as exc:
        print(f"deny_full_test_runs: could not read the event ({exc!r})", file=sys.stderr)
        return 2
    for segment in SEPARATORS.split(REDIRECT.sub(" ", command)):
        if blocked(words_of(segment)):
            print(GUIDE, file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
