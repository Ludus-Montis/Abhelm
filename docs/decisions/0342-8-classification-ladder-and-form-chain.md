# Decision 0342-8: Classifications form a ladder by their requirements; a percept carries a form chain

- **Status:** accepted
- **Date:** 2026-12-12
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342 (distance limits detail); merging this PR authorises it
- **Supersedes:** none

## Decision
1. **The ladder.** What a thing is shown as climbs: something (`?`) → creature, object or
   plant (`c`, `o`, `p`) → a body form (quadruped, humanoid, aberration: `q`, `h`, `a`) →
   a family or race (beast, human; a construct sits here too) → a kind (wolf). Named
   individuals (Rover) come with tier `Individual`, which is not produced yet (Decision
   0137-2).
2. **The ladder comes from requirements, never parent links.** A classification sits
   lower the more it requires. One classification is below another when its requirements
   include the other's. Otherwise the one with more requirement entries (traits plus part
   kinds) is lower, and ties go by key. Content puts a family below `creature` by including
   `creature`'s requirements. A mutated creature lands where its made-out body puts it
   (Decisions 0078-3, 0137-2).
3. **Broad classifications with positive cues.** Recognition can only match what is made
   out, never an absence:
   - `creature` requires a sign of being animate. In H1 that is the `breathing` trait.
     Motion seen (spec 0341 step 8) and sound (#79) are later cues. A creature perfectly
     still and silent, such as a golem, doesn't read as one.
   - `object` requires `worked` (visibly made by hand: tool marks, carving, joins,
     stitching).
   - `plant` requires `leafed`.
   - A body form requires its silhouette's part kinds (`quadruped`: head, torso, four legs,
     tail).
4. **Common knowledge.** Every mind holds a base set of subjects from content
   (`content/knowledge/common.json`: `creature`, `object`, `plant`, `quadruped`), seeded
   before a scenario's own knowledge. It isn't a case in code: a character's later
   knowledge can add to it like anything else held.
5. **The form chain.** Presentation puts on each percept its **forms**: the identified kind
   if any, then every held classification its made-out elements fit, most specific first by
   the ladder's order. It also puts the percept's **scale class**. An unknown percept has
   an empty chain. A tile carries the same for its perceived ground.
6. **A frontend draws the first form it has art for.** A theme maps form keys to a glyph,
   sprite or model, plus an unknown form per scale class. A new kind with no art draws as
   its category. No frontend decides tiers (Decisions 0342-2, 0342-4).

## Rationale
The owner set the ladder and the cues: whether a thing is a creature rests on signs it is
animate, not on its shape ("at distance a man may look like a statue or a statue a man").
Requirements already exist on classifications (0137-2), so ranking by them gives the
ladder without an authored tree. The form chain lets a frontend point at the art it wants
and fall back up the ladder when it has none, as the owner asked ("it should just point to
wanting a particular glyph, sprite or model").

## Alternatives
| Option | Reason rejected |
|---|---|
| Authored parent links (beast → quadruped → creature) | An authored taxonomy, which 0137-2 and 0078-3 rule out |
| `creature` as a case in code whenever anything is made out | A special case, and identity asserted rather than perceived (the owner's regret) |
| `creature` requires a head | A head doesn't tell a statue from a man |
| One form key per percept | Missing art draws `?` even when the category is known |
| Subject and tier, with fallback in each frontend | Every frontend repeats the tier logic |

## Consequences
- `content/classifications/forms.json` gains `creature`, `object` and `plant`.
  `quadruped` requires its full silhouette, and `reptile` requires `scaled` and `breathing`
  so it sits below `creature` (spec 0342 step 8).
- A classification can require only all of its entries. A family that spans body forms
  (a reptile is a serpent or a quadruped) can't sit below both yet, so a lizard reads `q`
  before `r`. Any-of requirements are #404 (raised with #81).
- Constructs (worked and animate: creature → construct → golem → iron golem), with
  part-scoped `worked` (a flesh golem's stitched parts), are #403.
- The glyph theme's per-tier forms become per-form-key glyphs plus an unknown form per scale
  class (spec 0342 step 5).
