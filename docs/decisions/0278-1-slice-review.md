# Decision 0278-1: A finished slice is reviewed with the owner, then its findings are triaged

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #278
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** none

## Decision
1. Once a spec's steps are built, the owner starts a **slice review** (`/review-slice #spec`).
   It walks the slice's showcase capture against the spec's target and Given/When/Then,
   the Decisions it cites, its declared behaviours (Decision 0275-1) and the truth beside
   them (Decision 0275-3). It says what reads well and what doesn't: behaviour,
   legibility, and gaps between what was intended and what is shown.
2. Its record is a committed doc, `docs/reviews/NNNN-slug.md` (NNNN = the spec), in a
   `docs:` PR. Each finding links to its issue.
3. Every finding the owner keeps becomes an issue (`/capture`), and the review ends by
   triaging those issues in the same session, with the owner (`/triage`'s steps 3 to 5).
   Nothing a review raises is left in `needs-triage`.
4. A review judges the slice, not only its capture. Where the capture can't show
   something the spec intended, that is itself a finding.

## Rationale
Spec 0137 finished with a capture that showed less than the slice does: nothing moved, the
trust marks didn't read, and what the character saw but didn't know was only visible by
reading content files beside the stills. The owner's two regrets for this round were
reviewing the capture instead of the slice, and a review that only makes issues. The
truth beside belief answers the first, and same-session triage answers the second.

## Alternatives

| Option | Reason rejected |
|---|---|
| A comment on the slice's playtest issue | The playtest issue opens only when the milestone closes (0137's has open issues), and a comment is hard to find later |
| A comment on the slice's last PR | Buried in a merged PR |
| Triage in a later session | Findings sit unrouted; the owner asked for triage as soon as the review is complete |

## Consequences
- `docs/process/workflow.md` gains the review stage, between the build and the next
  design round, and a session type.
- `.claude/skills/review-slice/` holds the steps. Until the truth sidecar exists (spec
  0275), the review builds its truth table from content and the scenario by hand.
- The first review is spec 0137's (`docs/reviews/0137-know-your-enemy-seen.md`), made in
  this round.
