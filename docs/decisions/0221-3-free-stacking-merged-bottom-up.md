# Decision 0221-3: Free stacking, updated by merge and merged bottom-up

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #221
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
A step is ready when each of its Needs is merged or has an open PR, at any depth. Its
base is the branch of its one unmerged need. With more than one unmerged need, it waits.
Stacked branches are never rebased or force-pushed. A branch is updated only by merging
its base into it. A coordinator run that finds a stacked PR conflicting, after its base
merged or changed, starts one restack session for the whole stack, which merges each base
up from the bottom. Stacked step sessions unsubscribe once green, as every step session
does. The owner merges a stack from the bottom up. With `delete_branch_on_merge` on,
GitHub retargets the next PR to `main`, so its `Closes #N` fires.

## Rationale
Stacking lets a spec's chain of steps be built while the owner is away. The cost seen in
#211 → #212 → #216 → #218 came from rebasing, which rewrote every branch above and woke
each session. A merge doesn't change the history of the branches above. Issues #153, #176
and #177 stayed open because PRs were merged into stack branches, not `main`. Merging
bottom-up avoids that.

## Alternatives

| Option | Reason rejected |
|---|---|
| No stacking | The cascade stalls on every merge |
| Stack at most one deep | Chains are the useful case for a spec's sequential steps |
| A restacking CLI (git-spice or similar) | Rebases, so it rewrites and wakes every PR above; another tool to install |

## Consequences
Merge commits appear on stacked branches; squash-merging to `main` hides them. The
"stacking allowed on one unmerged need" standing rule becomes the default and needs no
owner rule. Merging a stacked PR into its base, rather than waiting for the retarget,
leaves its issue open.
