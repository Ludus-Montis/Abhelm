# 06 — World, Quests & Persistence

**Status:** Principles decided; mechanics leaning.

## Your position
- **Hybrid world:** settings that work at planetary scale with smaller detail maps.
  Some areas are fleshed out, some aren't at all.
- **No required NPCs.** If a quest-giver dies, there are contingencies, or the player
  gets creative: speak to their spirit, resurrect them, find their writings, track
  down the killer. Required NPCs are a lazy workaround.
- **Death:** the world keeps running. A new character starts from a scenario. Some
  scenarios are time-limited, others aren't. You might find your old body. A fresh
  world is a separate save.
- From the notes: you can become a bandit and set up a base. Factions. Hunting
  rights and poaching. Paths worn by travel that upgrade to roads.

## World structure
- **Overworld:** a planet-scale grid of coarse cells (biome, elevation, culture,
  history, faction control).
- **Detail maps:** local maps for a cell.
  - *Authored* regions are placed as fixed points.
  - *Unauthored* cells are **generated on demand** from the cell's properties and a
    seed, then **persisted** once visited (store the seed plus a diff of changes).
- Authored content can be a whole region or a single "set piece" dropped into a
  generated area.

## Simulation level of detail
| Tier | Where | Fidelity |
|---|---|---|
| Active | Around the player | Full tick sim |
| Nearby | Adjacent areas | Coarser cadence, simplified agents |
| Distant | The rest of the realm | Abstract: settlements and factions as aggregates, daily cadence |
| Dormant | Never visited | Not simulated; "catch-up" resolution when entered |

Catch-up must be *plausible*, not exact. Note that this complicates perfect
determinism for time travel (see `07`).

## Quests as world-state goals
A quest is **not a script tied to actors**. It is:
- an **objective** expressed as a world condition: "the heirloom is returned", "the
  killer is brought to justice", "the ward is restored"
- **leads:** knowledge entries pointing at carriers of the information needed (see
  `02`).

**Design rule: critical knowledge has two or more independent carriers.** These can
be people, documents, places, artifacts or spirits. If one carrier dies or burns,
the others remain. General-purpose systems (spirit-speaking, resurrection, tracking,
records, interrogation) provide the creative contingencies for free.

Writing a quest then means **authoring a goal and seeding carriers**, not branching
dialogue trees. Radiant quests are generated from **NPC needs**: hunger becomes a
hunting request, a threat becomes a bounty, a lost item becomes a search.

## Ownership, law and factions
Hunting rights, poaching, property and base-building all rest on an **ownership**
model (who claims what) and a **law and reputation** model (who cares, and what they
do about it). Being a bandit is the same set of systems seen from the other side.

## Death and succession
- The world continues. The previous character becomes part of history: their body
  stays where it fell, with their gear and **their journal**, and possibly rises as
  undead.
- **Starting scenarios** are defined with world-state preconditions ("Militia recruit
  at Fort Ardal" requires the fort to stand). Time-limited availability then emerges
  rather than being hard-coded.
- A fresh world is a new world save. A save is the world plus its characters.

## Emergent world features
- **Worn paths:** per-tile traffic counters, with thresholds that create a trail, a
  path, and then (with a settlement's investment) a road. Cheap to build, and very
  good for making the world feel lived in.
- **History:** a world event log (see `08`) produces legends and lore that NPCs can
  *know* and books can *contain*, feeding the knowledge system.

## Open questions
- Is the overworld also hand-authored at planet scale, or generated with authored
  overrides?
- How large are detail maps, and are they seamless or separate screens?
- How much do saves weigh? Diff-based persistence keeps them small.
- Can the player play as an existing NPC in the world when starting a new character?
