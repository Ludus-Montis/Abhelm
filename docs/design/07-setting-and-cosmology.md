# 07 — Setting & Cosmology

**Status:** Open (long horizon). Architectural choices are leaning.

## Your position
- The common end is gritty, effectively low fantasy. Magic is present but hard to
  master.
- The overarching range covers dark fantasy and high fantasy, with high technology
  and biomancy cutting in to "dispel the darkness", following humanity's exodus from
  Terra. That's not the initial focus.
- Cross-planetary, planar and temporal jumps, the last aided by the simulation.
- From the notes: magic sources interact and impede each other (chaos vs order;
  arcane vs nature vs divine), plus a "stability" stat for equipped magic items.

## Critique
The range is large. It's fine as a north star, but **H1–H3 should live in a single
gritty low/dark-fantasy region and world.** The cosmology then becomes the
long-term deific arc, not a parallel content burden.

## Why the range fits the core idea
The knowledge layer makes cross-setting contact *very* strong. A low-fantasy
character perceives technology through the concepts they have: "a humming metal
box", "a wand that throws lightning", "a corpse that walks without rot" (biomancy).
Clarke's law, literally rendered in the UI (see `01`). Technology becomes the
ultimate unknown object.

That makes the deific arc thematically coherent: **the climb to godhood is a climb
up the ladder of comprehension.** Understanding the world's deeper rules (true
magic, ancient technology, the nature of planes and time) is what unlocks power,
including the ability to cross realms and eras.

## Architectural implications (cheap now, expensive later)
- **Multiple realms.** Treat a world as one instance of a `Realm` (planet, plane or
  era) from the start, even if there's only ever one realm for years.
- **Content packs per setting.** Materials, body plans, cultures and items are data,
  grouped by setting.
- **Determinism and an event log** (see `03`, `08`). These are useful regardless, and
  they keep time travel possible.

## Time-travel models (decide much later)
| Model | How | Cost |
|---|---|---|
| Fixed history | The past is read-only, or changes are absorbed | Cheap, low agency |
| Branching timelines | Restore a snapshot at time T, re-sim; player changes cause divergence | Snapshots plus re-sim; each branch is a save |
| Simulated future | Fork and sim ahead for future travel and foresight | Compute; LOD helps |

The sim LOD catch-up (see `06`) makes exact replay hard. Branching from snapshots
avoids needing exact replay.

## Open questions (for you, no rush)
- Is the low-fantasy world *downstream* of the Terra exodus, such as a lost colony
  where "magic" might be misunderstood biomancy or technology? Or are they
  independent realms?
- What are the "Haelian" ruins from the notes? Are they a precursor culture?
- Magic: how is it learned (through the knowledge model, surely), what are its
  sources, and what does "hard to master" mean mechanically?
- What is godhood, mechanically: rule-changing powers, worshippers, domains?
