# Decision 0078-3: A body plan is a starting graph; forms are derived, not stored

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #78
- **Authorised by:** owner (@SSidey), design round on #78
- **Supersedes:** none

## Decision
This Decision fixes the shape of bodies in content. The anatomy slice builds it, and its
open questions are in #81.
1. A creature entry names one **body plan** by reference: a graph of parts (head,
   forequarters, hindquarters, four legs, tail). This is Abbrew's `creature_form`.
2. At spawn the body plan is **copied** into the creature. From then on the creature owns
   its body. Mutation may add parts (wings) or remove them (two legs), and nothing points
   back at the plan.
3. A trait may be applied to the **whole creature or to named parts**: `canine` to all of a
   wolf, `thick_fur` to the whole or to the hide only, `draconic` to its remaining two legs.
   Applied to parts, a trait reaches the parts present when it is applied. Wings grown later
   are not canine unless something gives them a trait.
4. **Forms are derived classifications.** "Quadruped", "canine" and "winged" are computed
   from a creature's current body and traits in truth. On the belief side they are
   recognised through anatomy knowledge (`docs/design/02`, "Anatomy is layered"). They are
   never stored on a creature and never authored as its identity.

## Rationale
Owner's example: a wolf that loses two legs and grows non-canine wings is no longer a
quadruped and may now fall under other categories. A stored form would be wrong after any
mutation. A derived form is one rule over every body, and what the player calls it is
earned knowledge (Pillar 1). Copying at spawn keeps body plans pure reuse, with no
inheritance at runtime (Decision 0078-1).

## Alternatives

| Option | Reason rejected |
|---|---|
| Creature entries inherit and modify a template body (doc 05 as first written) | Inheritance (Decision 0078-1); an inherited form lies after mutation |
| A stored form tag on each creature | Goes stale on mutation; truth would hold a label, not a body |
| A separate body plan per variant | Repetition; part-scoped traits express the variant |

## Consequences
- Bodies are not in content until the anatomy slice. #81 holds the open questions: how a
  part-scoped trait becomes part properties, how parts are selected, how classifications
  are defined, and what happens on loss and regrowth.
- `docs/design/05`'s "creature definitions inherit from a template" is replaced.
