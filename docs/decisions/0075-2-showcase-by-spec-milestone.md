# Decision 0075-2: Showcases are grouped by spec milestone and filtered by area and type

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #75
- **Authorised by:** owner (@SSidey), design round on #75; merging this PR authorises it
- **Supersedes:** none

## Decision
On the site's Showcase tab (spec 0003 step 8), each PR's captures appear under its
**milestone**: the spec or slice it builds (Decision 0071-1), e.g. "Spec 0137: Know your
enemy, seen". The tab can be filtered by the PR's `area:*` labels and its type (from the
Conventional Commit title: `feat`, `fix`, …) and by state. A PR with no milestone appears
under "Unfiled". The capture records the milestone, areas and type in the PR's manifest
record, and refreshes them when the PR closes.

## Rationale
The owner wants each PR shown under its category. A milestone already names the spec or
slice each PR belongs to, so a slice's showcases read as one story, in step order, which
is what a slice's playtest reviews (Decision 0076-1). Area labels are better as filters:
most game PRs carry `area:sim`, so grouping by area would put nearly everything in one
group.

## Alternatives

| Option | Reason rejected |
|---|---|
| Group by `area:*` label | Too coarse: most game PRs land in one group |
| A category field in each scenario | Groups by what is shown, not by the PR; a new scenario-format field |

## Consequences
- Spec 0003 step 7's manifest record gains `milestone`, `areas` and `type`, and step 8
  groups and filters by them.
- A milestone renamed later shows under its new name after the next capture or close.
