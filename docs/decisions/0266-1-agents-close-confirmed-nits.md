# Decision 0266-1: Agents close owner-confirmed nit follow-ups; the owner closes every other issue

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #266
- **Authorised by:** owner (@SSidey), design round on #266
- **Supersedes:** Decision 0002-4

## Decision
Ideas, bugs, open questions and 'remind me when…' items are GitHub issues from day one.
Questions carry the `question` label and a **Raise when** line. Only the owner closes an issue
directly, with one exception: an agent may close a **nit follow-up issue** the owner has
confirmed in a `/triage` session, as `not planned`.

- **Which issues:** only those the merge-time job filed for a nit. The issue is open, authored
  by `github-actions[bot]`, has a `nit` follow-up marker, carries `tech-debt` added by
  `github-actions[bot]`, has no milestone, and carries no labels outside `tech-debt`,
  `needs-triage`, `area:*`, `horizon:*`, `priority:*` and `raise-when:*`. Doubts, questions,
  bugs, design and step issues stay owner-only.
- **How:** only through `ci/followups/close_nits.py`, which checks each issue against the
  rule above, refuses any that fail it, and closes the rest with a comment. The hook keeps
  blocking every direct `state=closed`.
- **Confirmation:** the owner picks the nits to close in the triage session's
  `AskUserQuestion`. The script requires that session's link and writes
  `Owner confirmed in /triage: <link>` in each closing comment.

## Rationale
Closing junk nits by hand cost the owner 19 closes on 2026-12-10. A single reviewed, tested
close path keeps the risk we would regret (an agent closing a real issue) narrow: authorship
by the merge-time job's bot is checked, not assumed from a marker anyone could write. The
session link makes every close auditable.

## Alternatives

| Option | Reason rejected |
|---|---|
| The hook fetches the issue and lets a verified nit's `state=closed` through | Puts a network call and a special case in the hook, and every close form must be parsed |
| The owner adds a label; a workflow closes | About as many clicks as closing by hand |
| The owner reacts on, or lists in one comment, each nit; the script verifies it | Proven by GitHub, but a per-issue click or a new ritual; the session link is enough for nits |
| Don't build it: the owner bulk-closes in the GitHub UI | Leaves the owner a manual step after every triage with nits |

## Consequences
Spec 0266 builds the script and updates `CLAUDE.md`, `docs/process/workflow.md`
("Human-only"), the triage skill and the hook's refusal message. The script cannot prove the
owner said yes; the closing comment's session link is the audit trail. Everything else of
Decision 0002-4 stands.
