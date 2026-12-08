"""The sticky PR comment for mutation testing (spec 0003 step 13, Decision 0009-4).

Reads cargo-mutants' `mutants.out/outcomes.json` and writes the body of the one
`<!-- mutants -->` comment: the missed mutants, by file and line, each linked to its line.
Advisory: it never fails a PR. Stdlib only, like `ci/github/`.

    python3 ci/mutants/mutants_report.py <outcomes.json> <owner/repo> <sha> > body.md
"""

import json
import sys
from itertools import groupby
from pathlib import Path

MARKER = "<!-- mutants -->"
MISSED = "MissedMutant"

EXPLAINER = (
    "A missed mutant is a change to the code that no test noticed: a test runs that code "
    "without asserting on its result. Assert on it, or say in the PR why it needn't be. "
    "This check is advisory and never fails the PR (Decision 0009-4)."
)


def load(path):
    """The parsed outcomes file; none (no change in the examined crates) is no outcomes."""
    try:
        return json.loads(Path(path).read_text())
    except FileNotFoundError:
        return {"outcomes": []}


def missed_mutants(report):
    """The missed mutants, as dicts of cargo-mutants' `Mutant`, ordered by file and line."""
    found = [
        entry["scenario"]["Mutant"]
        for entry in report.get("outcomes", [])
        if entry.get("summary") == MISSED and isinstance(entry.get("scenario"), dict)
    ]
    return sorted(found, key=lambda m: (m["file"], line_of(m)))


def line_of(mutant):
    return mutant["span"]["start"]["line"]


def describe(mutant):
    """cargo-mutants' own wording (`replace / with % in decay`), without its location."""
    if "name" in mutant:
        return mutant["name"].split(": ", 1)[-1]
    function = mutant.get("function") or {}
    name = function.get("function_name", "?")
    return_type = function.get("return_type", "")
    signature = f"{name} {return_type}".strip()
    return f"replace {signature} with {mutant['replacement']}"


def comment_body(report, repo, sha):
    missed = missed_mutants(report)
    lines = [MARKER, "## Mutation testing", ""]
    if not missed:
        lines += ["No missed mutants in the changed code.", "", EXPLAINER]
        return "\n".join(lines) + "\n"
    lines += [f"{len(missed)} missed mutant(s) in the changed code.", "", EXPLAINER, ""]
    for file, group in groupby(missed, key=lambda m: m["file"]):
        lines.append(f"### `{file}`")
        for mutant in group:
            line = line_of(mutant)
            url = f"https://github.com/{repo}/blob/{sha}/{file}#L{line}"
            lines.append(f"- [line {line}]({url}): `{describe(mutant)}`")
        lines.append("")
    return "\n".join(lines)


def main(argv):
    if len(argv) != 4:
        sys.exit(__doc__)
    _, outcomes_path, repo, sha = argv
    sys.stdout.write(comment_body(load(outcomes_path), repo, sha))


if __name__ == "__main__":
    main(sys.argv)
