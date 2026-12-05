# Abhelm — Pitch

> Draft 2. Living document: revise as design decisions land.

## One line

A top-down, simulation-driven RPG where you see the world only as your character
understands it, and a nobody can learn their way to godhood.

## Thirty seconds

Abhelm is a single-player RPG built on one idea: **you and your character are not
the same person.** The game shows you the world through their understanding. A
dragon is "a huge lizard" until they learn otherwise. The road home exists only if
they remember it or wrote it down. A sword they've never been taught to forge comes
out crude, but it still comes out.

Creatures, places, crafts, combat techniques and magic are all learned: by
observing, practising, studying or being taught. Without use or a written record,
that knowledge fades. Meanwhile the world keeps simulating, whether or not you're
watching: wounds down to the bone, people with their own knowledge and needs, paths
worn into roads by travellers.

Start as nobody. Become a monster-hunter, a scholar, a bandit lord. Or learn enough
of the world's hidden rules to step beyond it, across planets, planes and time.

## Pillars

Every feature is judged against these.

1. **Knowledge is earned, and can be lost.** The character's understanding is the
   progression system. It's how you see the world, and it decays without care.
2. **You become what you do.** Skills, abilities and proficiencies emerge from
   behaviour, study and teaching, not from spending points on a tree.
3. **The world doesn't wait for you.** Time passes, people live and die, and
   consequences persist. No one is essential.

## Design principles

- **Knowledge gates information and effectiveness, never the freedom to try.** The
  player may act on hunches and their own memory. The character's knowledge decides
  what is shown and how well the action works.
- **Reward learning; don't punish ignorance.** An ignorant attempt yields a baseline
  result. Knowledge, skill, tools and materials improve it.
- **Carrot, not stick.** Discovery should be self-driven and resist a solved,
  wiki-able meta.
- **No single point of failure.** No NPC is required. Critical knowledge always has
  more than one carrier.
- **Everything speaks through the character.** The presentation renders the
  character's beliefs, never the ground truth.

## Shape

- Single-player, desktop, top-down 2D.
- A speed-based, tick-driven simulation, played step by step or continuously with
  auto-pause.
- A hybrid world: a planet-scale overworld, authored regions, and procedural fill.
- A persistent world across character deaths. Fresh worlds are separate saves.
- Solo developer, not an artist: a low-fidelity visual style is on-theme (see
  `design/01`).

## Horizons

| Horizon | Goal |
|---|---|
| **H1: first playable** | Prove that the knowledge gap is fun. A small map and a few creatures. Perception tiers, learning and decay, a journal, a simple anatomy and combat loop. |
| **H2: a region** | One low/dark-fantasy region: settlements, teachers, crafting, hunting, radiant quests, death and succession. |
| **H3: a world** | A planet-scale overworld, factions, sim level-of-detail, authored questlines, magic. |
| **H4: cosmology** | High fantasy, high tech and biomancy, planar and temporal travel, the deific arc. |

See `README.md` for the design explorations and their status.
