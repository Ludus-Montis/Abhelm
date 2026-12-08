"""The security advisory issue body for the daily advisory check (.github/workflows/security.yml).

Reads the JSON lines `cargo deny --format json check advisories` writes and, when an
advisory affects a locked crate, writes the body of the one open `security` issue. Prints
nothing when there is none, and exits 2 when cargo-deny did not finish, so a failed check is
never read as a clean one. Stdlib only, like `ci/github/`.

    python3 ci/security/advisory_report.py <deny-output> <run-url> > body.md
"""

import json
import sys
from dataclasses import dataclass
from pathlib import Path

MARKER = "<!-- security-advisories -->"


@dataclass(frozen=True)
class Finding:
    """One RustSec advisory against one locked crate version."""

    advisory_id: str
    title: str
    crate: str
    solution: str


def entries(output):
    """cargo-deny's JSON objects; other lines (progress, warnings) are skipped."""
    for line in output.splitlines():
        try:
            entry = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(entry, dict):
            yield entry


def completed(output):
    """Whether cargo-deny finished the check: it ends with a summary line."""
    return any(entry.get("type") == "summary" for entry in entries(output))


def findings(output):
    """The advisories in cargo-deny's JSON lines, ordered by id. Other lines are skipped."""
    found = set()
    for entry in entries(output):
        fields = entry.get("fields")
        advisory = (fields or {}).get("advisory")
        if entry.get("type") != "diagnostic" or not advisory:
            continue
        crates = [
            f"{graph['Krate']['name']} {graph['Krate']['version']}"
            for graph in fields.get("graphs", [])
            if "Krate" in graph
        ] or [advisory.get("package", "?")]
        solution = next(
            (note.removeprefix("Solution: ") for note in fields.get("notes", []) if note.startswith("Solution: ")),
            "",
        )
        for crate in crates:
            found.add(Finding(advisory["id"], advisory.get("title", ""), crate, solution))
    return sorted(found, key=lambda f: (f.advisory_id, f.crate))


def cell(text):
    """Text safe inside one Markdown table cell."""
    return text.replace("|", "\\|").replace("\n", " ")


def issue_body(found, run_url):
    lines = [
        MARKER,
        "The daily advisory check found RustSec advisories against crates in `Cargo.lock`.",
        "Every PR fails `deny` until they are fixed.",
        "",
        "| Advisory | Crate | Title | Fix |",
        "|---|---|---|---|",
    ]
    for finding in found:
        link = f"[{finding.advisory_id}](https://rustsec.org/advisories/{finding.advisory_id})"
        lines.append(
            f"| {link} | `{finding.crate}` | {cell(finding.title)} | {cell(finding.solution) or 'none published'} |"
        )
    lines += [
        "",
        f"Found by {run_url}. The check edits this issue while the advisories stand and "
        "closes it once `main` is clear.",
    ]
    return "\n".join(lines) + "\n"


def main(argv):
    output_path, run_url = argv[1], argv[2]
    output = Path(output_path).read_text()
    if not completed(output):
        sys.stderr.write("cargo-deny did not finish the advisory check:\n" + output)
        return 2
    found = findings(output)
    if found:
        sys.stdout.write(issue_body(found, run_url))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
