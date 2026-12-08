"""The follow-up issues a merged PR's open findings call for (spec 0057 step 4, Decision 0057-1).

`plan_follow_ups(pr, found, existing_markers)` is pure: the PR, its open findings (from
`replies.open_findings`) and the follow-up markers already on GitHub in; the issues still to
create out, sorted by marker. Writing them is left to the merge-time job, as `ci/github/sync.py`
plans before it applies.

- `pr` is a dict as `ci/github/pr_filing.py` reads one: `number`, `html_url` and `closing`,
  the issues it closes in `Closes #N` order, each with `number` and `milestone`
  (`{"number": …}` or None). The first is the triggering issue.
- Each follow-up issue carries the follow-up marker `<!-- review-followup: pr <P> <nit|doubt>
  <item> -->`; `existing_markers` holds the text inside such lines (`pr 61 nit S1.1`). The item
  is the finding id, a thread's id (its URL fragment), or, for an unreadable finding, its id
  or source plus a digest of its raw text, so a rerun gives the same marker. Findings that
  would share a marker get `-2`, `-3`, … in sorted order, so none is dropped and a rerun
  still gives each the same marker.
"""

import hashlib
import re
from dataclasses import dataclass

import findings
import replies

MARKER_LINE = "<!-- review-followup: {} -->"
MARKER = re.compile(r"<!-- review-followup: (.+?) -->")
NEEDS_TRIAGE = "needs-triage"
TYPE_LABELS = {findings.NIT: "tech-debt", findings.DOUBT: "doubt"}
TITLE_PREFIXES = {findings.NIT: "Nit: ", findings.DOUBT: "Doubt: "}
TITLE_LIMIT = 80
SENTENCE_END = re.compile(r"(?<=[.!?])\s")
SOURCE_NAMES = {
    findings.STEP_REVIEW: "step review",
    findings.CLAUDE_REVIEW: "Claude review",
    findings.RUBRIC_JUDGE: "rubric-judge doubts in the PR body",
    findings.THREAD: "review thread",
}


@dataclass(frozen=True)
class FollowUpIssue:
    """One issue to create for one open finding (glossary: Follow-up issue)."""

    marker: str
    title: str
    body: str
    labels: tuple[str, ...]
    parent: int | None
    milestone: int | None


def triggering_issue(pr):
    """The issue the PR closes first, or None (Decision 0057-1)."""
    closing = pr.get("closing") or []
    return closing[0] if closing else None


def item(finding):
    """What the marker names: the finding id, a thread's id, or a stable unreadable key."""
    if finding.unreadable:
        digest = hashlib.sha256(f"{finding.source}\n{finding.link}\n{finding.raw}".encode()).hexdigest()[:10]
        return f"{finding.finding_id or finding.source}-{digest}"
    if finding.finding_id:
        return finding.finding_id
    return finding.link.rsplit("#", 1)[-1] if "#" in finding.link else finding.link


def follow_up_marker(pr, finding):
    return f"pr {pr['number']} {finding.type} {item(finding)}"


def first_sentence(text):
    flat = " ".join(text.split())
    return SENTENCE_END.split(flat, maxsplit=1)[0]


def title(pr, finding):
    prefix = TITLE_PREFIXES[finding.type]
    sentence = (
        f"A review finding on PR #{pr['number']} could not be read"
        if finding.unreadable
        else first_sentence(finding.text)
    )
    room = TITLE_LIMIT - len(prefix)
    if len(sentence) > room:
        sentence = sentence[: room - 1].rstrip() + "…"
    return prefix + sentence


def fenced(text):
    """`text` in a code fence longer than any backtick run inside it."""
    longest = max((len(run) for run in re.findall(r"`+", text)), default=0)
    fence = "`" * max(3, longest + 1)
    return f"{fence}\n{text}\n{fence}"


def body(pr, finding, marker):
    trigger = triggering_issue(pr)
    others = [f"#{issue['number']}" for issue in (pr.get("closing") or [])[1:]]
    kind = "nit" if finding.type == findings.NIT else "doubt"
    lines = [
        f"A {kind} left open when PR #{pr['number']} merged (review follow-up, Decision 0057-1).",
        "",
        f"- **PR:** #{pr['number']} ({pr['html_url']})",
        f"- **Triggering issue:** #{trigger['number']}" if trigger else "- **Triggering issue:** none",
    ]
    if others:
        lines.append(f"- **Also closes:** {', '.join(others)}")
    source = SOURCE_NAMES.get(finding.source, finding.source)
    lines.append(f"- **Source:** {source}, {finding.link or pr['html_url']}")
    if finding.finding_id:
        lines.append(f"- **Finding:** {finding.finding_id}")
    if finding.where:
        lines.append(f"- **Where:** {finding.where}")
    if finding.fix:
        lines.append(f"- **Suggested fix:** {finding.fix}")
    lines.append("")
    if finding.unreadable:
        lines += [
            "This review finding could not be read, so it is filed as a nit. Its raw text:",
            "",
            fenced(finding.raw),
        ]
    else:
        lines += [f"> {line}" if line else ">" for line in finding.text.splitlines()]
    lines += ["", MARKER_LINE.format(marker), ""]
    return "\n".join(lines)


def plan_follow_ups(pr, found, existing_markers):
    """The follow-up issues still to create for a PR's open findings, sorted by marker."""
    trigger = triggering_issue(pr)
    parent = trigger["number"] if trigger else None
    milestone = (trigger.get("milestone") or {}).get("number") if trigger else None
    planned, seen = {}, {}
    for finding in sorted(found, key=replies.order):  # the same plan whatever the input order
        base = follow_up_marker(pr, finding)
        seen[base] = seen.get(base, 0) + 1
        marker = base if seen[base] == 1 else f"{base}-{seen[base]}"  # never drop a finding
        if marker in existing_markers:
            continue
        planned[marker] = FollowUpIssue(
            marker,
            title(pr, finding),
            body(pr, finding, marker),
            (TYPE_LABELS[finding.type], NEEDS_TRIAGE),
            parent,
            milestone,
        )
    return [planned[marker] for marker in sorted(planned)]
