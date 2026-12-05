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

## Working draft: the knowledge model (H1)

> Under discussion. Examples and a mental-stats proposal to react to.

### Subjects, aspects and depth
- **Subjects** sit in a taxonomy: `Beast → Canine → Wolf → Grey wolf`. Knowing a
  parent partly covers unknown children. A new canine is recognisably "canine", and
  canine anatomy partly transfers. This is also what drives the identification
  fallback in `01`.
- **Aspects** depend on the subject type and are defined in data:

| Subject type | Aspects |
|---|---|
| Creature | Recognition, Behaviour, Anatomy, Weaknesses & uses, Lore |
| Place | Appearance, Location, Routes, History |
| Item / craft | Concept, Pattern, Appraisal (plus the separate *procedural* technique) |
| People / culture | Recognition, Customs, Language, History |
| Plant / material | Recognition, Properties, Preparation |

- **Depth** is how far into an aspect you know (roughly 0–4).

### Example: the grey wolf
| Event | Gain | What changes in play |
|---|---|---|
| Glimpsed at a distance | Recognition 1 (via Canine) | "A grey canine beast" with a canine sprite |
| Fought one | Behaviour 1, Anatomy 1 | Its lunge wind-up is readable. Condition shows as "limping" |
| Butchered the carcass | Anatomy 2 | "Its foreleg tendon is cut". Better pelt and meat yield. Aimed strikes at known parts |
| A hunter tells you about them | Behaviour 2 | "They test the weakest first". You can see which wolf leads the pack |
| Read a bestiary | Lore 1, Weaknesses 1 | "Grey wolves of the Uun shun fire". This could be *wrong* (misbelief) |

### Example: the lone tree on the hill
| Event | Gain | What changes in play |
|---|---|---|
| Seen while walking | Appearance 1 | "A lone tree on a hill, to your right" |
| Walked from camp past it | Location 1, Routes (camp ↔ tree) | It appears in Memory. "The tree on the path back to camp" |
| Three weeks pass, not written down | Clarity fades to Hazy | The Memory layer shows it faded, with a positional "?" range. The route is uncertain |
| Noted in your journal while there | Recorded | The journal map keeps it at your cartography accuracy. Re-reading restores clarity |

### Example: the sword
| State | Result |
|---|---|
| Concept 1 (you've seen swords), no Pattern, no technique | A crude sword: wrong balance, poor edge geometry |
| A smith teaches Pattern 2 | Correct geometry. Still soft or brittle until technique grows by practice |
| Appraisal 1 | You can tell a good blade from a bad one when buying |

### Clarity: depth versus how well you remember it
Separate **what you learned** (depth) from **how well you still hold it**
(clarity, 0–1, decaying on a forgetting curve). Fading **erodes the finest detail
first**, which is the "loss of resolution" you described. Effective depth is depth
reduced by the clarity band:

| Clarity band | Shown to the player as | Effect |
|---|---|---|
| Vivid | "I remember vividly…" | Full depth. Resists decay |
| Clear | "I recall clearly…" | Full depth |
| Familiar | "I'm familiar with…" | Depth −1: the finest details are gone |
| Hazy | "I vaguely recall…" | Depth −2. Identity uncertain ("some kind of wolf?") |
| Faint | "It seems familiar" | Recognition only, unreliable |
| Forgotten | (nothing) | Gone, but leaves a trace: relearning is faster |

Faster relearning is the "savings" effect from memory research, and it softens
decay: lost knowledge comes back quicker than it was first learned. Recording
holds clarity in the journal, and reading restores it.

### Mental statistics (proposal)
Built on the Abbrew definitions (Intelligence = Recall, Wits = Awareness, Will =
Resolve, Vis = Foresight), extended for learning.

| Stat | Role in knowledge |
|---|---|
| **Intelligence** | **The depth ceiling**: complex aspects need enough Intelligence to reach deeper levels. **Absorption capacity**: how much new detail you can take in per learning window (below). **Recall**: pulling up Hazy or Faint facts in the moment |
| **Wits** | **Pickup speed**: how fast observation and live information turn into knowledge. **Telegraph reading**: how *early* in a wind-up you read it (see `03`) |
| **Visualisation** | **Vividness**: decay rate of visual and spatial facts (appearance, location, routes, patterns). A strong visualiser has a good mental map. A trait could remove the "mental picture" entirely (aphantasia), forcing reliance on journals. It also feeds magic (picturing concepts, as in Abbrew) |
| **Will** | **Focus**: how long you can study or practise before fatigue. **Mental defence**: resisting manipulation, misinformation, and magic that *corrupts or erases* memories. The offence/defence split of Will could apply here: devoting Will to defence protects your knowledge |

### Absorption capacity and consolidation
You suggested that Intelligence sets how much can be retained in one go, with
overflow losing resolution:
- Each learning window has an **absorption capacity** set by Intelligence. A fight,
  a lesson or a book chapter is a window, refreshed by rest.
- Detail beyond capacity is still learned, but **enters at lower clarity**. You got
  the gist and missed the specifics.
- **Rest consolidates.** Sleeping raises the stability of what was learned that day
  (memory research supports this). Exhaustion and stress therefore hurt learning,
  which ties knowledge into the survival sim.

### Score and Rank (from Abbrew)
Abbrew splits **Score** (aptitude, fixed at creation, which sets rates) from
**Rank** (accumulated investment, uncapped, which drives Tier). That fits "you
become what you do". In Abhelm, Rank could grow *through use*: studying trains
Intelligence's Rank, and being forced to react trains Wits. Aptitude stays innate.
To be decided alongside the wider stat design.

## Open questions
- Are facts discrete (a list of known statements) or continuous (a strength per
  subject and depth)? Leaning: discrete facts, with strength.
- How visible are numbers? Is proficiency shown as numbers, descriptors ("novice",
  "journeyman"), or not at all?
- How does intelligence enter: retention rate, learning speed, inspiration chance?
- Can the player write *false* notes? (Free text naturally allows it.)
