# Slice review: spec 0275, showcase behaviours, seen

- **Date:** 2026-12-11
- **Reviewed with:** the owner, after cascade #293 built steps 1–10 (last PR #340)
- **Capture:** PR #321, commit `12bbff2`, scenario `know-your-enemy-seen` (stills `first`,
  `recognised`, `likened`, `categorised`; tick 1000). It predates step 10 and no later PR
  has a capture comment.
- **Against:** spec 0275's behaviours and steps, Decisions 0275-1 to 0275-5, and the
  capture's belief-and-truth table

## What reads well
- **`seen-not-known`:** the giant rat's `furred` is green, "visible", beside confirmed and
  heard traits that are not. The truth table marks it `(seen)`.
- **`category-evidence`:** the snake reads "A reptile the size of a human", `scaled` is
  green and its parts are `?`. The truth table gives `giant_snake` against the believed
  `reptile`.
- **Truth beside belief:** the table shows the rat believed `rat` and truly `giant_rat`,
  and the wolf believed and true `grey_wolf`.
- **`?` narrowed:** it appears only where nothing is perceived.

## What doesn't
1. **No capture shows step 10 working**
   ([#358](https://github.com/Ludus-Montis/abhelm/issues/358)). #321's comment lists three
   behaviours. #340 changed only CI and site code, so it has no capture comment, and step
   10's done-when is unchecked.
2. **`screenshot<NN>` names say nothing.** A still showing several behaviours is named by
   its inspect index. Not kept as an issue: it is the owner's step 10 naming, and the
   Decision 0275-2 amendment is already raised as #345.
3. **The truth table has no glyph column**
   ([#359](https://github.com/Ludus-Montis/abhelm/issues/359)). Rows are keyed `(15, 1)`,
   `(18, 3)`, `(16, 5)`; the map shows `w`, `r`, `R`.
4. **Nothing changes over the clip.** Accepted by Decision 0275-2; #351 covers it.

Already filed, not new: #333 (heard looks like confirmed), #334 (comment reports every
declared behaviour; step 10 largely fixes it), #335 (the `differs` line).

**What the walk needed:** a capture made after step 10, and a view of the Showcase tab.

## What the owner decided
- Keep findings 1 and 3 as issues. Finding 2 stays with #345, and finding 4 with #351.

## Proposed milestone captures
None: the first capture after step 10 should be proposed once #358 is answered.

## Triage (same session)
#358 build-free (h1, infra, P1: closes by evidence from the next capture); #359 build (h1, infra, P2; needs a spec step).
