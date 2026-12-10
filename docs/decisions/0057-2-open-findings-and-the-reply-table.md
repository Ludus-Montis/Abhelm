# Decision 0057-2: Which findings are open at merge, recorded by a reply table

> Superseded by Decision 0222-1 on 2026-12-10.

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #57 (and #92)
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
This settles the questions Decision 0057-1 left for the spec that builds the merge-time
job. A follow-up issue is filed for each finding that is **open** when its PR merges.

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
  - `Fixed in <sha>`: closed.
  - `Kept: <reason>`: closed. This is a decision, not debt. It covers "kept as the spec
    says".
  - `Recorded in <spec step or Decision>`: closed. It is for a doubt that was answered by
    writing it down where later work will read it.
  - `Later: <reason>`: open.
  - A `Response` column written into a step-review table itself (as on PR #56) counts
    as a reply to that row, with the same four words.
  - A finding with no reply is open. A step-reviewer row whose suggested fix is "None
    needed" counts as `Kept`. The latest reply to an id wins.
- **Labels:** each follow-up issue gets its type label (`tech-debt` or `doubt`) and
  `needs-triage`, so `/triage` gives it a Priority or closes it.
- **Nothing is dropped silently.** A finding row or reply the parser can't read is filed
  as an open nit that quotes the raw text and says it couldn't be read.

## Rationale
The regret we named is an issue flood: follow-up issues nobody reads. So only open
findings are filed. A finding that was fixed, kept for a reason, or recorded in the spec
is closed in the PR where it was raised. `needs-triage` is the backstop for what does get
filed. The riskiest assumption is that agents keep a stable shape. Taking ids from
position, rather than a new column, lets the parser read the reviews already on merged
PRs, and the reply table formalises what `/implement-step` already does ("post a reply per
finding"). Letting the reviewer label doubts keeps the nit/doubt split of Decision 0057-1
with the agent that has the context.

## Alternatives

| Option | Reason rejected |
|---|---|
| Only step-reviewer `nit` rows count | Claude review findings and human threads would still be lost at merge |
| A checkbox per finding, ticked by editing the comment | Edits to a bot comment are easily lost, and a tick carries no reason |
| Every finding posted as a review thread, resolved by `isResolved` | Makes the agents heavy GitHub writers for little gain; tables already exist |
| "Kept" counts as debt, or only when it cites the spec | Files decisions as debt: the flood |
| Always file doubts, answered or not | Answered doubts already live in the spec or a Decision; filing them again is noise |
| Only rubric-judge entries are doubts | Later-work concerns the step-reviewer raises would be filed as `tech-debt` |
| No `needs-triage` | Follow-up issues would sit without a Priority, which is how debt is forgotten |

## Consequences
- `.claude/agents/step-reviewer.md` gains the `doubt` severity. `/implement-step` step 7
  posts replies as a `### Replies` table using the finding ids. The rubric-judge
  and the Claude review prompt keep their shapes; their ids come from position.
- A reviewer that renumbers or reorders findings between rounds changes their ids. Each
  round is a new table (`S2.1` is not `S1.1`), so a round-2 finding needs its own reply.
- The job, the parser and the labels are built by spec 0057.
