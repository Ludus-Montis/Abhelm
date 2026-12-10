"""Review findings on a merged PR (spec 0057 step 1, Decision 0057-2).

`parse_findings(pr_body, comments, threads)` is pure: text in, a sorted list of `Finding`
records out, with no I/O. It reads four sources:

- each `### Step review (round <n>)` table: one finding per row, id `S<n>.<#>`, a nit for
  Severity `must` or `nit` and a doubt for `doubt`;
- the `<!-- claude-review -->` comment's `### Findings` bullets: `C<n>`, nits ("None." is
  no finding);
- the JSON `doubts` between the `<!-- rubric-judge -->` markers of the PR body: `D<n>`,
  read from the first fenced block when prose follows it; an empty block or one that
  starts `N/A` holds no doubts;
- the review threads passed in (`id`, `isResolved`, `body`, `url`): each unresolved one is a
  nit, known by its URL rather than an id.

A row or block it can't read becomes one `Finding` with `unreadable` set, carrying the raw
text, so nothing is dropped silently. The result does not depend on the order of
`comments` or `threads`.
"""

import json
import re
from dataclasses import dataclass

NIT = "nit"
DOUBT = "doubt"

STEP_REVIEW = "step-review"
CLAUDE_REVIEW = "claude-review"
RUBRIC_JUDGE = "rubric-judge"
THREAD = "thread"
SOURCE_ORDER = (STEP_REVIEW, CLAUDE_REVIEW, RUBRIC_JUDGE, THREAD)

CLAUDE_REVIEW_MARKER = "<!-- claude-review -->"
RUBRIC_JUDGE_BLOCK = re.compile(r"<!-- rubric-judge -->(.*?)<!-- /rubric-judge -->", re.DOTALL)
STEP_REVIEW_HEADING = re.compile(r"^#{2,4}\s*Step review \(round (\d+)\)", re.MULTILINE | re.IGNORECASE)
FINDINGS_HEADING = re.compile(r"^#{2,4}\s*Findings\s*$", re.MULTILINE | re.IGNORECASE)
JSON_FENCE = re.compile(r"^```(?:json)?[ \t]*\n(.*?)\n?```", re.DOTALL | re.MULTILINE)
ANY_HEADING = re.compile(r"^#{1,6}\s", re.MULTILINE)
UNESCAPED_PIPE = re.compile(r"(?<!\\)\|")

# The step-reviewer's Severity (Decision 0057-2) and the type it gives.
SEVERITY_TYPES = {"must": NIT, "nit": NIT, "doubt": DOUBT}
# Step-review columns the parser needs; the last column is "Suggested fix" or, as on PR #56,
# the implementing session's "Response".
REQUIRED_COLUMNS = ("#", "severity", "where", "finding")
FIX_COLUMN = "suggested fix"
RESPONSE_COLUMN = "response"


@dataclass(frozen=True)
class Finding:
    """One item a review raised on a PR: a nit or a doubt (glossary: Review finding)."""

    source: str
    finding_id: str | None
    type: str
    text: str
    link: str = ""
    raw: str = ""
    where: str = ""
    fix: str = ""
    response: str = ""
    unreadable: bool = False


def unreadable(source, raw, link="", finding_id=None):
    """A finding the parser couldn't read: an open nit quoting its raw text (Decision 0057-2)."""
    return Finding(source, finding_id, NIT, "Could not be read.", link, raw, unreadable=True)


def table_cells(line):
    """The cells of one Markdown table row; `\\|` stays inside its cell."""
    inner = line.strip()
    inner = inner[1:] if inner.startswith("|") else inner
    inner = inner[:-1] if inner.endswith("|") and not inner.endswith("\\|") else inner
    return [cell.strip().replace("\\|", "|") for cell in UNESCAPED_PIPE.split(inner)]


def table_after(text):
    """The `|` lines of the first table in `text`, stopping at the first line after it."""
    rows = []
    for line in text.splitlines():
        if line.strip().startswith("|"):
            rows.append(line.strip())
        elif rows:
            break
    return rows


def step_review_findings(body, link):
    headings = list(STEP_REVIEW_HEADING.finditer(body))
    for k, heading in enumerate(headings):
        round_ = int(heading.group(1))
        end = headings[k + 1].start() if k + 1 < len(headings) else len(body)
        section = body[heading.end() : end]
        following = ANY_HEADING.search(section)  # a table under a later heading is not this one's
        rows = table_after(section[: following.start()] if following else section)
        if not rows:
            continue
        header = [cell.lower() for cell in table_cells(rows[0])]
        if not all(column in header for column in REQUIRED_COLUMNS) or not (
            FIX_COLUMN in header or RESPONSE_COLUMN in header
        ):
            yield unreadable(STEP_REVIEW, "\n".join(rows), link)
            continue
        for row in rows[1:]:
            cells = table_cells(row)
            if all(set(cell) <= set("-: ") for cell in cells):
                continue  # the separator row
            yield step_review_row(round_, header, cells, row, link)


def step_review_row(round_, header, cells, row, link):
    number = cells[0].strip("* ") if cells else ""
    finding_id = f"S{round_}.{number}" if number.isdigit() else None
    if len(cells) != len(header):
        return unreadable(STEP_REVIEW, row, link, finding_id)
    by_column = dict(zip(header, cells, strict=True))
    finding_type = SEVERITY_TYPES.get(by_column["severity"].strip("*` ").lower())
    if finding_id is None or finding_type is None:
        return unreadable(STEP_REVIEW, row, link, finding_id)
    return Finding(
        STEP_REVIEW,
        finding_id,
        finding_type,
        by_column["finding"],
        link,
        row,
        where=by_column["where"],
        fix=by_column.get(FIX_COLUMN, ""),
        response=by_column.get(RESPONSE_COLUMN, ""),
    )


def is_none(text):
    return text.strip().strip("*_ ").rstrip(".").lower() == "none"


def claude_review_findings(body, link):
    if CLAUDE_REVIEW_MARKER not in body:
        return
    heading = FINDINGS_HEADING.search(body)
    if heading is None:
        yield unreadable(CLAUDE_REVIEW, body, link)
        return
    bullets, stray = [], []
    for line in body[heading.end() :].splitlines():
        stripped = line.strip()
        if stripped.startswith("#") or stripped.lower().startswith("verdict"):
            break
        if stripped.startswith(("- ", "* ")):
            bullets.append(stripped[2:].strip())
        elif stripped and bullets and line[:1].isspace():
            bullets[-1] += " " + stripped  # a wrapped bullet
        elif stripped:
            stray.append(line)
    bullets = [bullet for bullet in bullets if not is_none(bullet)]
    for n, bullet in enumerate(bullets, start=1):
        yield Finding(CLAUDE_REVIEW, f"C{n}", NIT, bullet, link, f"- {bullet}")
    for line in stray:
        if not is_none(line):
            yield unreadable(CLAUDE_REVIEW, line, link)


def holds_no_doubts(raw):
    """A rubric-judge block that is empty, an empty fence, or `N/A: <why no judge ran>`."""
    return not raw.strip("`\n ") or raw.strip("`*_ ").lower().startswith("n/a")


def rubric_judge_findings(pr_body):
    for block in RUBRIC_JUDGE_BLOCK.finditer(pr_body or ""):
        raw = block.group(1).strip()
        if holds_no_doubts(raw):
            continue
        fenced = JSON_FENCE.search(raw)
        try:
            verdict = json.loads(fenced.group(1) if fenced else raw)
        except json.JSONDecodeError:
            yield unreadable(RUBRIC_JUDGE, raw)
            continue
        doubts = verdict.get("doubts", []) if isinstance(verdict, dict) else None
        if not isinstance(doubts, list) or not all(isinstance(doubt, str) for doubt in doubts):
            yield unreadable(RUBRIC_JUDGE, raw)
            continue
        for n, doubt in enumerate(doubts, start=1):
            yield Finding(RUBRIC_JUDGE, f"D{n}", DOUBT, doubt, raw=doubt)


def thread_findings(threads):
    for thread in threads:
        if thread.get("isResolved") is True:
            continue
        body = thread.get("body") or ""
        yield Finding(THREAD, None, NIT, body, thread.get("url") or "", body)


def order(finding):
    """Sort key: by source, then by the numbers in the id, then by content."""
    numbers = tuple(int(part) for part in re.findall(r"\d+", finding.finding_id or ""))
    return (SOURCE_ORDER.index(finding.source), numbers, finding.link, finding.raw, finding.text)


def parse_findings(pr_body, comments, threads):
    """Every review finding on a PR, sorted so input order doesn't matter."""
    found = list(rubric_judge_findings(pr_body))
    for comment in comments:
        body = comment.get("body") or ""
        link = comment.get("html_url") or ""
        found += step_review_findings(body, link)
        found += claude_review_findings(body, link)
    found += thread_findings(threads)
    return sorted(found, key=order)
