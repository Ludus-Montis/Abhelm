"""Which review findings are still open at merge (spec 0057 step 2, Decision 0057-2).

`open_findings(found, comments)` is pure: the findings `parse_findings` gave, and the PR's
comments, in; the open findings out, sorted. It folds every reply to a finding id in time
order, and the latest reply decides:

- a reply is a row of a `### Replies` table (`| Id | Response |`), timed by its comment's
  `created_at`, or a step-review row's own `Response` cell (as on PR #56), timed by that
  comment's `updated_at`;
- a Response starting `Fixed in`, `Kept` or `Recorded in` closes the finding; one starting
  `Later`, or no reply at all, leaves it open;
- a step-review row whose suggested fix is "None needed" starts closed (it counts as
  `Kept`), and a later reply can still reopen it;
- a Response starting with none of those words, or a reply to an id no review has, is an
  unreadable finding quoting the reply row; a later readable reply still settles the id;
- threads and unreadable findings are always open.

The result does not depend on the order of `comments`: ties in time fall back to the
comment's link, then the row's place in its table.
"""

import re
from dataclasses import dataclass

import findings

REPLY = "reply"
REPLIES_HEADING = re.compile(r"^#{2,4}\s*Replies\s*$", re.MULTILINE | re.IGNORECASE)
ANY_HEADING = re.compile(r"^#{1,6}\s", re.MULTILINE)

CLOSED = "closed"
OPEN = "open"
UNREADABLE = "unreadable"
# The first words of a Response and the state they leave the finding in (Decision 0057-2).
RESPONSE_STATES = (("fixed in", CLOSED), ("kept", CLOSED), ("recorded in", CLOSED), ("later", OPEN))


@dataclass(frozen=True)
class Reply:
    """One response to one finding id, from a reply table row or a `Response` cell."""

    finding_id: str
    response: str
    at: str
    link: str
    position: int
    raw: str

    def key(self):
        return (self.at, self.link, self.position, self.raw)


def response_state(response):
    """The state a Response leaves its finding in, or UNREADABLE."""
    text = response.strip().strip("*_` ").lower()
    for words, state in RESPONSE_STATES:
        rest = text[len(words) :]
        if text.startswith(words) and not rest[:1].isalnum():
            return state
    return UNREADABLE


def is_none_needed(fix):
    return fix.strip().strip("*_ ").lower().startswith("none needed")


def reply_rows(comment):
    """The reply-table rows in one comment: Reply records, and unreadable findings for rows
    or tables it can't read."""
    body = comment.get("body") or ""
    link = comment.get("html_url") or ""
    at = comment.get("created_at") or ""
    for heading in REPLIES_HEADING.finditer(body):
        rest = body[heading.end() :]
        following = ANY_HEADING.search(rest)
        rows = findings.table_after(rest[: following.start()] if following else rest)
        if not rows:
            continue
        header = [cell.lower() for cell in findings.table_cells(rows[0])]
        if header != ["id", "response"]:
            yield findings.unreadable(REPLY, "\n".join(rows), link)
            continue
        for position, row in enumerate(rows[1:]):
            cells = findings.table_cells(row)
            if all(set(cell) <= set("-: ") for cell in cells):
                continue  # the separator row
            finding_id = cells[0].strip("`* ") if cells else ""
            if len(cells) != 2 or not finding_id:
                yield findings.unreadable(REPLY, row, link)
                continue
            yield Reply(finding_id, cells[1], at, link, position, row)


def response_cells(found, comments):
    """Each step-review row's own `Response` cell, as a reply timed by its comment's edit."""
    updated = {c.get("html_url") or "": c.get("updated_at") or c.get("created_at") or "" for c in comments}
    for position, finding in enumerate(found):
        if finding.response and finding.finding_id and not finding.unreadable:
            at = updated.get(finding.link, "")
            yield Reply(finding.finding_id, finding.response, at, finding.link, position, finding.raw)


def settle(finding, replies):
    """The finding after its replies are folded in time order, or None once it is closed."""
    state = CLOSED if is_none_needed(finding.fix) else OPEN
    latest = None
    for reply in sorted(replies, key=Reply.key):
        state, latest = response_state(reply.response), reply
    if state == CLOSED:
        return None
    if state == UNREADABLE:
        return findings.unreadable(finding.source, latest.raw, latest.link, finding.finding_id)
    return finding


def order(finding):
    """Sort key: the parser's order, with unreadable replies to unknown ids last."""
    if finding.source == REPLY:
        return (len(findings.SOURCE_ORDER), (), finding.link, finding.raw, finding.text)
    return findings.order(finding)


def open_findings(found, comments):
    """The findings still open once every reply is folded in, sorted."""
    replies, result = [], []
    for comment in comments:
        for row in reply_rows(comment):
            (replies if isinstance(row, Reply) else result).append(row)
    replies += response_cells(found, comments)

    known = {f.finding_id for f in found if f.finding_id}
    by_id = {}
    for reply in replies:
        if reply.finding_id in known:
            by_id.setdefault(reply.finding_id, []).append(reply)
        else:
            result.append(findings.unreadable(REPLY, reply.raw, reply.link, reply.finding_id))

    for finding in found:
        if finding.unreadable or finding.finding_id is None:
            result.append(finding)  # threads and unreadable findings stay open
            continue
        settled = settle(finding, by_id.get(finding.finding_id, []))
        if settled is not None:
            result.append(settled)
    return sorted(result, key=order)
