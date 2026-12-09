# Decision 0137-1: H1 is built as thin vertical slices, starting with "Know your enemy, seen"

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #137
- **Authorised by:** owner (@SSidey), design round on #137; merging this PR authorises it
- **Supersedes:** none

## Decision
H1 "Know your enemy" (`docs/README.md`) is built as a series of thin vertical slices, each
visible in a glyph replay. The first, **"Know your enemy, seen"** (spec 0137), shows a
controlled character with authored knowledge looking at a few authored creatures on a small
map. What each creature is shown as, and which facts about it the character holds, come
from the character's knowledge, not from truth. Inside the slice: a detail map and positions,
sight within a range, seeded knowledge, recognition, percepts in `PerceivedView`, and a glyph
view with one inspect panel. Outside it: learning, forgetting (#139), combat and learning
from it (#140), the journal, senses other than sight (#79), abilities, movement.

## Rationale
The pre-mortem's main regret was building blind: weeks on anatomy, combat, journal and
decay with nothing visible, and the fun of the knowledge gap untested until the end. The
cheapest test of the gap is to see it: a well-known wolf, a giant rat read through what the
character knows of rats, a snake placed only as "a reptile". The owner judged a predicted
glyph view of exactly that ("this does give me an idea of the underlying information"),
and the slice builds the sim behind it.

## Alternatives

| Option | Reason rejected |
|---|---|
| Thin slice plus abilities | Abilities need an action model, which is #140's subject |
| Identity only (tiers and glyphs) | Proves no-leak, but shows little of the gap |
| All of H1 in one spec | Nothing visible until late: the regret the pre-mortem named |

## Consequences
- Each later H1 slice gets its own design round and spec: forgetting (#139), learning
  through combat (#140), senses (#79), knowledge packs as backgrounds (#142).
- The slice's showcase needs spec 0003 step 7 (glyph capture); spec 0004 step 11 is not
  needed by it.
