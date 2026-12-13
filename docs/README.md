# Abhelm design docs

Start with [`pitch.md`](pitch.md). The explorations below each take one design
question through its options to a recommendation. Once settled, a decision gets a
short record in [`decisions/`](decisions/INDEX.md). The whole documentation index is
[`index.md`](index.md); how the project works is [`process/`](process/workflow.md).

| # | Topic | Status | The key call |
|---|---|---|---|
| [01](design/01-perception-and-presentation.md) | Perception & presentation | Leaning (journal map decided; first-slice recognition, percepts, tile grid and sight range: Decisions 0137-2 to 0137-4; marks shown by colour and style: Decision 0275-5; a fact keeps how it is held and a percept's description is data: Decisions 0297-1, 0297-2; everything perceived on a tile is a target, grounds perceived by their visible traits: Decisions 0341-3, 0341-4; a view draws only belief, the look as a theme, space headed for 3D: Decisions 0342-1, 0342-2, 0342-4; the H1 look and distance limiting what is made out, by scale class, with a classification ladder and form chain: Decisions 0342-5 to 0342-8) | The renderer shows beliefs, never truth. 2D tiles + text log; glyph mode free. Low-fidelity art is on-theme. Map notes only where the character is or still remembers. |
| [02](design/02-knowledge-and-learning.md) | Knowledge & learning | Mostly decided (numbers to tune in prototype; seeded knowledge and trust marks for the first slice: Decision 0137-5; the visible mark and `?` narrowed: Decision 0275-5) | Subject/aspect/depth facts with continuous clarity, evidence and trust. You learn what you perceive. Rolling mental fatigue. Memories are retained, distorted or forgotten. Stats grow through use. |
| [03](design/03-time-and-turns.md) | Time & turns | Leaning (tick decided: 1 ms, Decision 0004-3; the step driver, a timed step and a slay stub for the first playable loop: Decisions 0341-1, 0341-2, 0341-5) | Timed actions (wind-up → resolve → recovery) on one clock. No fixed rounds; an action timeline gated by knowledge. Predictions are telegraphs gated by knowledge; foresight is a rare power. |
| [04](design/04-crafting-quality-and-minigames.md) | Crafting, quality & minigames | Principle decided | Prerequisites feed concrete properties; descriptors are derived. The character bounds the minigame, the player plays within it; auto-resolve is always available. |
| [05](design/05-anatomy-and-physical-model.md) | Anatomy & physical model | Leaning (body plans as copied starting graphs and derived forms: Decision 0078-3; open in #81) | Body-plan graphs, tissue layers, life as function thresholds. SI units. "Weapon" is a use, not a type. |
| [06](design/06-world-quests-and-persistence.md) | World, quests & persistence | Principles decided | Hybrid overworld plus detail maps; sim LOD. Quests as world-state goals; critical knowledge has two or more carriers. |
| [07](design/07-setting-and-cosmology.md) | Setting & cosmology | Open (lore captured) | The Exodus line, New Gods and Erden recorded. Perception is the setting's theme. Starting-world choice needed before H2 (suggested: Erden). |
| [08](design/08-architecture-implications.md) | Architecture implications | Core tech decided (Decisions 0004-1 to 0004-8; the sim runs in the player's client, never on a server: Decision 0344-3) | A headless deterministic Rust sim. Truth/belief split enforced by crate boundaries. An event log. A swappable frontend. hecs behind a storage facade; parallel gather, ordered apply; 1 ms tick; keyed draws; JSON content with a schema. |
| [09](design/09-sim-storage-and-content.md) | Sim storage & content | Decided (Decisions 0004-1, 0004-7, 0078-1, 0078-2, 0088-1 to 0088-3, 0105-1 to 0105-3; granularity open in #18) | Storage options and the limits each accepts; traits are data, state kinds are components; JSON content composed by reference, with traits; entries identified by UUID in namespaced packages. |

Raw source material: [`notes/early-notes.md`](notes/early-notes.md).

## Suggested H1 (first playable)

**"Know your enemy."** A small map and 3–4 creatures:
- perception tiers ("huge lizard" → "dragon") rendered through the belief layer
- learning by observation and combat; decay; a journal that holds knowledge
- simple anatomy (humanoid and quadruped; skin, muscle, bone) driving combat and
  enemy-condition descriptors
- a walk from camp to a landmark and back, to test memory, mapping and forgetting

It tests the riskiest assumption: **that the knowledge gap is fun, not
frustrating.** It also exercises the core architecture (truth/belief split,
scheduler, data-driven content) end to end.

H1 is built as thin slices (Decision 0137-1). The first is **"Know your enemy, seen"**
([spec 0137](../specs/0137-know-your-enemy-seen.md)): three creatures read through what
the character knows. Next, each in its own round: forgetting (#139), learning through
combat (#140), senses and line of sight (#79), knowledge packs as backgrounds (#142). Its first slice review is
[`docs/reviews/0137-know-your-enemy-seen.md`](reviews/0137-know-your-enemy-seen.md); spec
[0275](../specs/0275-showcase-behaviours.md) follows from it (named, checked showcase
behaviours, truth beside belief, and what the character sees but doesn't know). The first
playable loop is [spec 0341](../specs/0341-walk-target-slay.md): walk, target anything,
slay.
