# Decision 0222-1: A bare `Fixed` reply closes a review finding

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #222
- **Authorised by:** owner (@SSidey)
- **Supersedes:** Decision 0057-2

## Decision
This restates Decision 0057-2 with one change: a bare `Fixed` closes a finding. It
settles the questions Decision 0057-1 left for the spec that builds the merge-time job. A follow-up issue is filed for each finding that is **open** when its PR merges.

- **What counts:** findings from all three sources, of any severity.
  - Each row of each step-reviewer table (`### Step review (round <n>)`).
  - Each bullet under the Claude review's `### Findings` (the `<!-- claude-review -->`
    sticky comment), except "None.".
  - Each review thread that is unresolved at merge (GraphQL `isResolved`).
  - Each entry of the rubric-judge's `doubts` array, between the `<!-- rubric-judge -->`
    markers in the PR body.
- **Type:** the reviewer's own label decides it.
  - The step-reviewer's Severity becomes `must`, `nit` or `doubt`. A `must` or `nit` row
    is a nit, and a `doubt` row is a doubt.
  - A Claude review finding and a review thread are always nits.
  - A rubric-judge `doubts` entry is always a doubt.
- **Finding ids:** each finding has an id that comes from where it sits, so the reviewers'
  output needs no new id column:
  - `S<round>.<n>` for row `#` = n of the step review in round `<round>`;
  - `C<n>` for the n-th Claude review bullet;
  - `D<n>` for the n-th rubric-judge doubt.
  - A review thread is known by its thread, so it needs no id.
- **The reply table records resolution.** The implementing session answers findings in a
  PR comment headed `### Replies`, with a table `| Id | Response |`. A Response starts
  with one of these:
  - `Fixed in <sha>`, or a bare `Fixed` (`Fixed: <what>`): closed. The sha is better
    when there is one, but a reply that says the finding was fixed closes it either way.
  - `Kept: <reason>`: closed. This is a decision, not debt. It covers "kept as the spec
    says".
  - `Recorded in <spec step or Decision>`: closed. It is for a doubt that was answered by
    writing it down where later work will read it.
  - `Later: <reason>`: open.
  - A `Response` column written into a step-review table itself (as on PR #56) counts
    as a reply to that row, with the same words.
  - A finding with no reply is open. A step-reviewer row whose suggested fix is "None
    needed" counts as `Kept`. The latest reply to an id wins.
- **Labels:** each follow-up issue gets its type label (`tech-debt` or `doubt`) and
  `needs-triage`, so `/triage` gives it a Priority or closes it.
- **Nothing is dropped silently.** A finding row or reply the parser can't read is filed
  as an open nit that quotes the raw text and says it couldn't be read.

## Rationale
Decision 0057-2 named its regret as an issue flood. In practice, sessions sometimes write
`Fixed:` with no sha (PR #247's S2.1), and the merge-time job filed each one as a
"could not be read" nit. The reply already says the finding was fixed, so filing it only
gave triage a row to close by hand. The other reasons of Decision 0057-2 stand: only open
findings are filed, ids come from position, and the reviewer labels doubts.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep `Fixed in <sha>` strict | Each bare `Fixed` becomes a junk follow-up issue the owner closes by hand |
| Accept any free-form reply (`No change.`, `Done`) | Loses the four fixed words that let the parser tell closed from open |
| Require the sha, and have the step-reviewer flag its absence | More review rounds for a fact the commit history already holds |

## Consequences
- `ci/followups/replies.py` treats a Response starting `Fixed` as closing. A word that
  only starts with the letters (`Fixedness`) is still unreadable.
- `/implement-step` keeps `Fixed in <sha>` as the preferred form and notes that a bare
  `Fixed` also closes.
- Everything else of Decision 0057-2 is unchanged, including its consequences for the
  step-reviewer and the reply table.
