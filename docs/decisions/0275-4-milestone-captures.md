# Decision 0275-4: Milestone captures show by default; the rest fold away

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #277
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A capture is a **milestone capture** when a declared behaviour is shown in it for the
   first time (its check passes, in no earlier capture).
2. For each behaviour, its latest showing capture is also shown. When A first shows a
   behaviour and B shows it again, A and B are shown; when C then shows it, A and C are
   shown and B folds.
3. The owner can mark or unmark a capture by hand in `ci/showcase/milestones.json`,
   seeded with the captures that predate checks: `5eeaf9b` (the first capture),
   `f910973` (the extra views), `d3cf8f0` (the surroundings in the view panel) and
   `21e4676` (the inspect screens). A slice review may propose entries.
4. Every other capture folds into an expandable history on the Showcase tab. Folded
   captures keep their assets.
5. The Showcase tab shows each capture's named stills (clock and inspect) with their
   captions and behaviour results, as the PR comment does (#271).

## Rationale
Most interim captures show nothing new once later work lands. The first showing of a
behaviour is when it was added, and the latest is how it looks now; both are what a visitor
wants.

## Alternatives

| Option | Reason rejected |
|---|---|
| Owner list only | Nothing automatic |
| A PR label | History in labels, not the repo |
| Milestones in full, the rest as clips only | The owner wants named stills everywhere |

## Consequences
- `ci/showcase/manifest.py` computes milestones and latest-shown from every record.
- `tools/site/showcase_tab.py` renders the stills, captions and results, and the fold.
