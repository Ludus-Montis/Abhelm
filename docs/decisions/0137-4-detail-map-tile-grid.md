# Decision 0137-4: A detail map is a tile grid behind a space module; sight is a range

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #137
- **Authorised by:** owner (@SSidey), design round on #137; merging this PR authorises it
- **Supersedes:** none

## Decision
1. **Space.** A detail map is a rectangle of tiles with integer coordinates, one ground
   kind per tile (from content), and a tile size that is a `Length` (1 m to start). An
   entity's truth position is a tile. All of it sits behind one `space` module of
   `abhelm-sim`, the only code that knows positions are tiles. Other sim code asks it for
   positions, distances (as `Length`) and what is within a range. It keeps an occupancy
   index from tile to entities, so a range query visits only the tiles in range.
2. **Sight (first cut of #79).** The controlled character perceives every tile, and every
   entity on a tile, within its sight range (a `Length`). Nothing blocks sight yet. Of what
   it perceives, it gets only the traits and body parts whose content lists `sight` among
   the senses that reveal them, plus size. Properties no sense reveals ("carries
   sickness") are never sensed. They reach a percept only as facts the character holds.

## Rationale
The owner named "space model chosen hastily" as a regret, so the grid is the smallest
model the glyph replay can draw, kept behind one module so that continuous space or level
of detail (#18) changes one place. A tile size in metres keeps ranges as lengths
(Decision 0009-2), ready for "a lunge moves 2 tiles". Sight in range is the smallest sense
rule that still makes position belief. The owner wants full line of sight, and every
sense shown in the render, in a later session (#79).

## Alternatives

| Option | Reason rejected |
|---|---|
| Continuous positions in metres | Spatial queries and a snapping rule now, for a slice where nothing moves |
| A graph of places, no coordinates | The glyph replay can't draw a map from it |
| Sight with line of sight | A line-of-sight algorithm and partial-view rules in the first slice; its own session |
| Everything on the map perceived | Hides that position is belief, and must be undone |

## Consequences
- Answers `docs/design/01`'s open question "Grid tiles or freeform positions?" for now:
  tiles, behind a module that can change.
- Perception runs when an advance returns, not every tick. Its work is bounded by the
  tiles in sight range.
- The player can still navigate by their own memory of what the view showed. That is
  #139's question.
