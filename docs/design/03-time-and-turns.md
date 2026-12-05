# 03 — Time & Turns

**Status:** Leaning, close to decided.

## Your position
- Every moving element acts on a speed basis, derived from its stats and form, then
  modified by traits.
- Outside combat everything moves at once. In combat there's a turn order.
- Possibly real-time, with turn-based as an option: tick every so often so actions
  don't feel choppy.
- Time is as the simulation moves. Simulating ahead could enable foresight.

## Proposal: one timeline, two clock drivers

**The simulation is always discrete.** The atomic unit is a **tick**, for example
1 tick = 0.1 s or 1 s of game time (to be decided by combat granularity). Every action
has a duration in ticks, scaled by the actor's speed. Actors go into a scheduler
(a priority queue keyed by next-ready tick). This is the well-proven roguelike
"energy/time" system.

**There's no separate combat mode.** Turn order in combat is just the scheduler: fast
actors act more often. Exploration and combat are the same system, which avoids
building and syncing two.

**The frontend chooses how the clock advances:**

| Driver | Behaviour |
|---|---|
| **Step** | Advance until the player character needs a decision. Classic turn-based. |
| **Continuous** | Advance N ticks per real second, **auto-pausing** on interrupts: a hostile perceived, damage taken, dialogue started, configurable. Real-time with pause. |

Both drive the same deterministic sim, so "realtime with turn-based as an option" is
free. Smoothness comes from the frontend interpolating animation between ticks.

## Real-time inputs within ticks
Parries, active reloads and minigames (see `04`) can be **timed prompts**. When an
incoming attack resolves, the sim waits, the frontend runs the prompt, and the result
goes back as a command. This works the same in both clock drivers.

## Speed derivation
Rather than "2 legs is half as fast as 4", derive locomotion from the body plan
(see `05`):
- the gait for the limb configuration (biped, quadruped, serpent, flier)
- stride from limb length and size
- **limb condition** (a wounded leg slows you, linking wounds to movement)
- encumbrance, terrain and fatigue
- traits as modifiers

Start with a simple formula, keeping the inputs right so it can deepen later.

## Time scales
| Scale | Use | Granularity |
|---|---|---|
| Local | Exploring and fighting on detail maps | Ticks |
| Travel | Overworld movement | Minutes or hours per step, interrupted by encounters |
| Downtime | Resting, crafting, studying, healing | Fast-forward with interrupts |
| Off-screen | Distant regions (see `06`) | Coarse cadence: hourly or daily summaries |

## Determinism
The sim is `(state, commands, seed) → state`. The same inputs always give the same
result. That's needed for:
- **Foresight:** fork the state, simulate N ticks ahead, show the outcome. Uncertainty
  can come from unknown future commands or deliberate noise.
- **Time travel** (see `07`).
- Replays, bug reproduction, and headless automated testing.

## Open questions
- What is the tick length? It decides the granularity of combat timing.
- What are the default interrupt rules in continuous mode?
- What does a timed prompt do when several enemies attack at once? (The notes say
  multiple enemies should scale difficulty.)
