# 02 — Knowledge & Learning

**Status:** Leaning. This is the core system and the main subject of H1.

## Your position
- Skills, abilities and proficiencies emerge from behaviour, not from a points tree.
- One holistic system, with "inspiration" producing discoveries that feel natural or
  experimental.
- Encourage self-exploration over looking up the optimal meta: carrot, not stick.
- The "don't know → get to know" loop: find a person or resource, then pay their
  price (materials, a task, an obligation, a royalty).
- Intelligence affects retention; cartography and notes make knowledge more
  permanent.
- Keyword dialogue builds into knowledge.

## Proposal: one learning model with two kinds of knowledge

| | Declarative (facts) | Procedural (proficiency) |
|---|---|---|
| Examples | "Wolves fear fire", "this ridge leads to town", "the sword pattern" | Swordplay, smithing technique, skinning, swimming |
| Gained by | Observation, conversation, reading, teaching, experiment | Practice, teaching, (some) study |
| Can be written down | **Yes**: journals, maps, books | No, only *notes about* it |
| Decay | Forgetting curve; reinforced by recall and re-reading | Slower, with a floor near your peak ("never fully forget how to ride a bike") |
| Tradeable | Yes: sell maps, books, information | Only by teaching |

The floor on procedural decay addresses the main complaint about skill rust in
Cataclysm: DDA. Lapsed skill comes back quickly; it never resets.

### Facts have subjects and depth
Facts attach to subjects (a creature kind, a place, a pattern, a topic) at
increasing depth. For a creature, for example:

`recognise → habits → anatomy → weaknesses → lore`

Depth drives the identification tiers and inspect panels in `01`.

### Each fact records
Strength, source (seen / told / read / inferred), when it was last reinforced, and
whether it is recorded somewhere. Recording a fact makes the *journal* hold it. The
character can re-read to restore it.

## Acquisition channels
1. **Observation:** seeing, fighting, butchering or dissecting (ties into hunting),
   watching someone work.
2. **Practice:** doing the thing.
3. **Study:** books, scrolls, your own journal.
4. **Teaching:** NPCs with knowledge and a price.
5. **Conversation:** keyword topics (see below).
6. **Experiment and inspiration:** combining known facts and trying things. A
   failure still teaches you something.

## Anti-grind
Learning gain is a function of **novelty** (new context, new target), **challenge**
(difficulty relative to current skill), and **outcome** (success, or instructive
failure), with diminishing returns on repeating the same thing in the same context.
Jump-spamming teaches nothing after the first few jumps.

## Meta-resistance: seeded truths
To make discovery self-driven and stop a wiki from solving it: **keep the core
physics constant, but seed some truths per world.** Examples include herb and
reagent effects, some creature weaknesses, regional customs, and the meaning of
ancient glyphs. Noita and some alchemy games do this. The community can share
*methods* ("try boiling unknown bark"), not answers. This may be the single
strongest lever for "carrot, not stick".

## Discoverability without hand-holding
- **Open questions.** When the character holds partial prerequisites, the journal
  records a hunch: "This bark smells like the poultice the healer used. I wonder…"
  These are leads, not quest markers.
- **The referral chain.** NPCs hold beliefs about *who knows what*. Asking a villager
  something they don't know yields "ask the elder". The elder may say "the archive in
  Xyz". This emerges from the shared belief model; it isn't scripted.
- **Inspect "?" slots.** These show that more is knowable without saying what.

## Teaching and prices
Teachers have knowledge, a disposition, and price types:
- materials or coin
- a task ("clear the warren")
- an obligation ("teach this to someone else", "never teach it to the Ost clans")
- a royalty (a share of sales of what you make with their teaching)

The sim tracks obligations, and breaking them affects reputation. This makes
knowledge a social economy, not just a stat.

## Dialogue as knowledge
Morrowind-style keyword topics, where **topics are the character's known facts.**
You can only ask about what you know of. Answers add facts, which can be wrong,
partial or contradictory. Dialogue becomes the main way of moving knowledge around.

## Journals
- Writing needs literacy, materials and in-game time. That makes it a real decision,
  not free.
- Recommended: auto-entries (the character records what they learn) plus free-text
  player annotations.
- Journals are items. They can be lost, stolen, burned, soaked, copied, sold, or
  found on your previous character's corpse (see `06`).

## Explicit abilities
The notes mention explicit learnable skills, such as a rechargeable bar that
produces ammunition. These are procedural knowledge unlocked through tomes,
teachers, inspiration or faction paths, then improved by use, all within the same
model.

## Open questions
- Are facts discrete (a list of known statements) or continuous (a strength per
  subject and depth)? Leaning: discrete facts, with strength.
- How visible are numbers? Is proficiency shown as numbers, descriptors ("novice",
  "journeyman"), or not at all?
- How does intelligence enter: retention rate, learning speed, inspiration chance?
- Can the player write *false* notes? (Free text naturally allows it.)
