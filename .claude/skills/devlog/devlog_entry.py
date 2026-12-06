"""Draft the skeleton of a devlog entry from pluggable sources.

Template method: `draft_entry` fixes the entry's shape (title, hook, the sections in
SECTIONS, owner markers); each source fills one section with citations. Adding a source
(showcase captures, event-log stories) means adding a class with `section` and
`gather(since)`, not changing the skeleton. The agent running /devlog then regroups the
citations by theme and writes the prose; the owner adds voice and verdicts.

Usage:
    python3 .claude/skills/devlog/devlog_entry.py --since YYYY-MM-DD --title "..."
"""

import argparse
import json
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from datetime import date
from typing import Protocol

REPO = "Ludus-Montis/abhelm"

SECTIONS = ("What changed", "Decisions", "Showcase", "What we learned", "Next")


@dataclass(frozen=True)
class Citation:
    text: str
    link: str

    def markdown(self) -> str:
        return f"- [{self.text}]({self.link})"


class Source(Protocol):
    section: str

    def gather(self, since: date) -> list[Citation]: ...


def search_merged_pulls(since: date) -> str:
    query = f"repo:{REPO} is:pr is:merged merged:>={since.isoformat()}"
    command = [
        "gh",
        "api",
        "-X",
        "GET",
        "search/issues",
        "-f",
        f"q={query}",
        "-f",
        "per_page=100",
    ]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout


class MergedPullsSource:
    section = "What changed"

    def __init__(self, search: Callable[[date], str] = search_merged_pulls):
        self.search = search

    def gather(self, since: date) -> list[Citation]:
        items = sorted(
            json.loads(self.search(since))["items"], key=lambda item: item["number"]
        )
        return [
            Citation(f"#{item['number']} {item['title']}", item["html_url"])
            for item in items
        ]


def decision_paths_added_since(since: date) -> str:
    command = [
        "git",
        "log",
        f"--since={since.isoformat()}",
        "--diff-filter=A",
        "--name-only",
        "--format=",
        "--",
        "docs/decisions/",
    ]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout


class DecisionsSource:
    section = "Decisions"

    def __init__(self, added_paths: Callable[[date], str] = decision_paths_added_since):
        self.added_paths = added_paths

    def gather(self, since: date) -> list[Citation]:
        lines = self.added_paths(since).splitlines()
        paths = sorted(
            {
                line
                for line in lines
                if line.endswith(".md") and not line.endswith(("INDEX.md", "README.md"))
            }
        )
        return [
            Citation(
                path.rsplit("/", 1)[-1].removesuffix(".md"),
                f"https://github.com/{REPO}/blob/main/{path}",
            )
            for path in paths
        ]


def draft_entry(title: str, since: date, sources: list[Source]) -> str:
    citations: dict[str, list[Citation]] = {heading: [] for heading in SECTIONS}
    for source in sources:
        citations[source.section].extend(source.gather(since))
    lines = [
        f"# {title}",
        "",
        "<!-- hook: two lines on why this fortnight matters to the game -->",
        "",
        f"_Since {since.isoformat()}._",
        "",
    ]
    for heading in SECTIONS:
        cited = [citation.markdown() for citation in citations[heading]]
        lines += [f"## {heading}", ""]
        lines += cited or ["<!-- nothing gathered; write it or drop the section -->"]
        lines += ["", "<!-- owner: voice, opinions and verdicts go here -->", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Draft a devlog entry skeleton.")
    parser.add_argument("--since", required=True, type=date.fromisoformat)
    parser.add_argument("--title", required=True)
    args = parser.parse_args(argv)
    sys.stdout.write(
        draft_entry(args.title, args.since, [MergedPullsSource(), DecisionsSource()])
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
