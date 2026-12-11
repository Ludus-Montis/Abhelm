# Decision 0342-1: The sim's space is headed for 3D; the view is a 2D projection of belief

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342; merging this PR authorises it
- **Supersedes:** none

## Decision
1. The direction for the sim's space is **3D**: height and verticality are part of truth.
   The H1 look stays **2D, top-down**: a view is a projection of what the character
   believes, and a 2D projection is fine for now.
2. This is a direction, not a build. Moving `TilePosition` and the space module to 3D is
   #213's own round.
3. Until then, **anything new in `abhelm-api` must not assume 2D**. A distance or an
   uncertainty is a `Length`, not a count of tiles or an `(x, y)` pair. The spread on a
   percept (Decision 0342-3) is the first case.
   The tile grid's own types are the exception: `TilePosition` and the step `Direction`
   (Decision 0341-2) are places and moves on the grid, and gain height with it in #213.

## Rationale
The owner wants a 3D sim and is content with a 2D look. Saying so now stops the view work in
spec 0342 from setting 2D harder than `TilePosition` already has (#213 lists where it has
leaked).

## Alternatives
| Option | Reason rejected |
|---|---|
| Add height in spec 0342 | Grows a presentation slice into a space-model change |
| Record it only as a leaning on #213 | New API fields would keep assuming 2D in the meantime |

## Consequences
- #213 narrows to *how* the space goes 3D, not *whether*.
- Spec 0342's new fields are `Length`s and 0–1 values, with no new `(x, y)` types.
