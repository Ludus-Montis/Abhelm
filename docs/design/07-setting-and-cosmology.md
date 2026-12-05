# 07 — Setting & Cosmology

**Status:** Starting world decided: **Erden** (for H2–H3). The long-horizon
cosmology is still open.

## Your position
- The common end is gritty, effectively low fantasy. Magic is present but hard to
  master.
- The overarching range covers dark fantasy, high fantasy, and high technology and
  biomancy.
- Cross-planetary, planar and temporal jumps, the last aided by the simulation.
- Original peoples (such as the Haelians of Erden) instead of elves and dwarves.
- From the notes: magic sources interact and impede each other (chaos vs order;
  arcane vs nature vs divine), plus a "stability" stat for equipped magic items.

## Lore as given (summary)

> Captured from conversation. Treat it as a first draft of canon; the wording is
> a summary, not final text.

### The Exodus line
- **Terra:** A *digitised rapture*, orchestrated by an AI, took much of humanity.
  Survivors wary of the AI grew **biological ships** and fled the planet to found
  colonies.
- **Fleshwork:** The fleeing humans modified themselves with a **new organ**
  (running from near the brain to the lungs) that excretes microscopic **nanos**.
  These form a **network** and connect to flesh constructs, including the ships.
- **Secundus Prime:** The second ship's first colony. It's metal-poor, so fleshwork
  continued, producing **offshoot human races** for specific roles (tunnelling,
  agriculture, …).
- **Aether:** Terra and Secundus Prime have weak aether density, so little magic.
  The colonists found they could drive the nanos to produce effects (vibrating them
  for heat, moving objects), and through this **cultivated the aether**.
- **The moon failsafe:** Failsafes left in Secundus Prime's moon by long-dead
  inhabitants activated to **quell magic use**, to prevent the resurgence of an
  ancient threat.
- **Secundus Minor / Varidis:** The colonists moved on. With better access to
  materials, they honed a blend of **biomancy and technomancy**.
- **The "New Gods":** An offshoot that removed its own need to sleep, eat or breathe,
  and gained advanced regeneration, flight, and eventually fast interplanetary
  flight. They can **force fleshwarping onto other organisms**. They travel between
  planets to study and reshape life.
  - **Lycath** reached Varidis and made the **Lycathi** from the beasts of one
    continent.
  - Some hold **domains** shaped to their whims, such as **Paradise**, whose subjects
    are **Dolls**: human in form, but diminished in size and strength.
- **Exodians** is the working collective term for the exodus peoples. The New Earth
  Coalition is their eventual polity.

### Beyond Terra
- Terra isn't the only source of humans. **Higher beings preside over humanity and
  the humanoid form**, which arises on worlds given time.
- **Erden:** A high-fantasy world where magic is commonplace. It has an established
  tabletop setting with substantial lore and a timeline. It's home to peoples such
  as the **Haelians**.

## Observations
This isn't rambling. It's coherent, and it fits the core design unusually well.

1. **The perception layer *is* this setting's theme.** A Varidis native sees nanite
   technomancy as sorcery. A Doll sees a New God as divine. An Erden mage might see
   fleshwork as necromancy. Each culture's concepts filter the others. Clarke's law
   becomes a mechanic (see `01`).
2. **The New Gods are the deific arc's precedent and rivals.** They show godhood is
   reachable by **understanding plus self-modification**, not by fiat. Mechanically,
   much of it is anatomy (see `05`): removing the need to breathe means dropping a
   function threshold from your body plan. Flight is a new function. Regeneration
   is a healing-rate modifier. The deific path can be built from systems that
   already exist.
3. **Aether density is a per-realm parameter.** Magic availability varies by world
   (Terra low, Erden high), and the moon failsafe is a realm-level modifier (with a
   mystery and a quest attached). This fits the `Realm` architecture.
4. **Convergent humanoids explain shared body templates across worlds.** The higher
   beings' influence justifies reusing the humanoid template everywhere, with
   peoples as variants.
5. **The nano network suggests a learning channel.** Network-linked beings might
   share or transfer knowledge directly, as a high-tier way to acquire knowledge
   (see `02`), with risks (corruption, eavesdropping, AI echoes).

## Choosing the starting world (needed before H2)
H1 can be setting-neutral (a small map with generic creatures). H2 needs a home.

| Candidate | For | Against |
|---|---|---|
| **A region of Erden** | Most existing lore and a timeline; your own peoples; lowest authoring cost | High fantasy with commonplace magic. A gritty start needs a low-magic corner or a low-status starting position |
| **Varidis** | Gritty potential, Lycathi beasts, bio/technomancy at the edges; ties into the exodus line | Less lore written; technology needs careful perception treatment from day one |
| **Paradise (Doll start)** | A very strong "start as nobody" premise. The Doll knows little of the outside world (the knowledge gap is built in). Path choice: transfer consciousness into a full human, or remain a Doll | Highly specific; risks pulling the New Gods into the opening rather than the endgame |

**Decided: Erden for H2–H3.** Lore is the most expensive thing for a solo developer
to produce, and Erden's already exists. The H2 region should be gritty and
low-magic, or start the character low on the social ladder. Keep **the Doll of Paradise** as a flagship *later*
starting scenario. It's too good to waste, and it shows off the knowledge system
better than anything.

## Architectural implications (cheap now, expensive later)
- **Multiple realms:** treat a world as one instance of a `Realm` (planet, plane or
  era), with parameters such as aether density, from the start.
- **Content packs per setting:** materials, body plans, peoples, cultures and items
  as data, grouped by setting.
- **Determinism and an event log** (see `03`, `08`) keep time travel possible.

## Time-travel models (decide much later)
| Model | How | Cost |
|---|---|---|
| Fixed history | The past is read-only, or changes are absorbed | Cheap, low agency |
| Branching timelines | Restore a snapshot at time T, re-sim; player changes cause divergence | Snapshots plus re-sim; each branch is a save |
| Simulated future | Fork and sim ahead for future travel and foresight | Compute; LOD helps |

## Open questions
- Which region of Erden for H2? It should be gritty and low-magic, or start low on
  the social ladder.
- Bring in the existing Erden lore. It currently lives in a local worldbuilding
  repository and isn't yet reachable from cloud sessions.
- How does Erden connect to the exodus line, if at all? Do the New Gods reach it?
- What is the ancient threat behind the moon failsafe? Is it the same one in several
  realms?
- Magic: what are its sources on each world, how is it learned (through the knowledge
  model), and what does "hard to master" mean mechanically?
- What does godhood mean mechanically beyond self-modification: worshippers,
  domains, reshaping others?
