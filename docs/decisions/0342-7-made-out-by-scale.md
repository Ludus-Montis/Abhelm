# Decision 0342-7: What is made out is set by scale class against the sense's resolution

- **Status:** accepted
- **Date:** 2026-12-12
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342 (distance limits detail); merging this PR authorises it
- **Supersedes:** none

## Decision
This is the detail rule that Decision 0342-6 left open. It replaces the mock stills'
hand-set bands.

1. **Scale classes are powers of 2.** A person is class 0. A holder's class is derived from
   its size: **round(log2(size ÷ 1.7 m))**, rounding half away from zero. A grey wolf
   (1.1 m) is −1, a rat (0.25 m) −3, a giant snake (1.8 m) 0, and a 1 m tile −1.
2. **Each perceived element has a class:** its holder's class plus the element's
   **scale offset**, authored in content (a trait's or a body plan's `scale`, a whole
   number ≤ 0). An element of a bigger holder is made out further off: a giant rat's fur
   before a rat's.
3. **The silhouette is one element.** A body plan's sight-revealed parts are made out
   together, as the thing's silhouette, at the body plan's offset (0 unless authored). Parts
   don't drop off one by one. Traits (fur, scales, breathing, a ground's foliage) are finer
   and drop off first.
4. **A sense resolves down to a class.** The smallest class made out is the sense's
   **finest class + ⌊(1 − distinctness) × its class span⌋**. An element is made out when
   its class is at least that. For sight in H1 the finest class is −5 and the span 6. At
   distinctness 1 it makes out class −5; near the edge of sight, only class 0 and up.
   Acuity changes the finest class and span, and fog and light change distinctness (#79).
5. **Recognition runs on what is made out.** Decision 0137-2's rule is unchanged, with one
   addition: **naming a kind**, exactly or as a likeness, **needs at least one made-out
   trait**. A silhouette alone only fits classifications (Decision 0342-8). Best overlap
   stays, so a far wolf whose only made-out trait is fur can be taken for a rat until a
   trait that tells them apart is made out. That misreading is intended.
6. **Size is always made out** for anything perceived, and with nothing else made out the
   thing is unknown (`?`).
7. **Inspect and the map read the same made-out set.** A percept's description lists only
   made-out elements, and the form it is drawn in comes from them (Decision 0342-8).
8. **Tiles follow the same rule.** A tile's ground traits are made out by their class. Its
   colour traits (`green` on grass, Decision 0341-4) have offset 0, so a far tile still shows
   its colour, while the finer traits that identify the ground are made out only nearer.

## Rationale
The owner works in powers of 2 for scale: a person 0, a limb −1, a head −2, a hand −3, a
finger −4. Whole classes keep content free of continuous sizes to tune. Deriving the
holder's class from its existing `Length` keeps one size per creature.
The owner rejected parts dropping off one by one ("at range 3 it is just a torso"): at a
distance the silhouette still reads as a quadruped while the traits that tell canine from
rodent are lost. Making the silhouette one element and requiring a trait to name a kind
gives the owner's sequence: something, then a body form, then a kind (perhaps first the
wrong one). A per-element offset over a per-sense resolution is one rule over every thing,
tile and sense, and #79's acuity, fog and light fit it without new cases.

## Alternatives
| Option | Reason rejected |
|---|---|
| Hand-set bands per tier (the mocks' 0.4 / 0.3) | Tuning numbers, not perception. Every new creature needs them (the owner's first regret) |
| A fineness 0–1 per element, made out when distinctness ≥ it | Authored tuning numbers with no physical meaning |
| Angular size alone (scale ÷ distance) | Distinctness plays no part, so fog couldn't reduce detail without a second rule (against 0342-6) |
| Each part made out by its own scale | A far wolf becomes a torso with no legs, which the owner found wrong |
| Smallest class from log2(1 ÷ distinctness) | With distinctness linear in range, classes bunch at the edge of sight. The linear span gives even steps |
| Held kinds compared as they'd look at range | More machinery. The owner chose best overlap, misreadings included |

## Consequences
- Content gains `scale` on traits and body plans. Creatures that breathe gain a
  `breathing` trait, and the grey wolf gains `furred` (spec 0342 step 7).
- With sight 15 m, a grey wolf's silhouette is made out within 12.5 m and its fur and
  breathing (offset −2) within 7.5 m. A rat's silhouette is made out within 7.5 m.
- Sight's finest class and span are H1 constants. Making them per creature and per sense
  is #79's.
- A held kind's description in Inspect still shows only what is made out of the percept,
  not the held kind's full description.
