# 03 — Time & Turns

**Status:** Leaning. Timed actions with knowledge-gated telegraphs proposed. The step driver,
a timed step (length over walking pace) and a slay stub are decided for the first playable
loop (Decisions 0341-1, 0341-2, 0341-5); the continuous driver is still open.

## Your position
- Every moving element acts on a speed basis, derived from its stats and form, then
  modified by traits.
- Outside combat everything moves at once. In combat there's a turn order.
- Possibly real-time, with turn-based as an option: tick every so often so actions
  don't feel choppy.
- Time is as the simulation moves. Simulating ahead could enable foresight.
- You started from a 6-second "round" (D&D-style) but **don't want to be constrained
  to 6-second effective turns**. Open questions: does everyone act in sync? Are
  predictions shown to the player, or locked behind foresight or battle knowledge?
  The goal is smooth play where actions actually resolve.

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

## Rounds, simultaneity and prediction

There are three broad models:

| Model | How it plays | Strengths | Problems |
|---|---|---|---|
| **A. Sequential rounds** (D&D initiative) | Everyone acts once per 6 s round, one after another | Familiar and simple | The fiction breaks: 6 s of action happens in order, not at once. Speed becomes "extra actions", which is coarse. |
| **B. Simultaneous rounds** ("WeGo": Frozen Synapse, Combat Mission) | Everyone declares, then the whole 6 s resolves together | Truly simultaneous; actions really play out | Declaring blind can feel random; reacting mid-round is hard; one round is long for a sword fight |
| **C. Timed actions on a continuous timeline** (recommended) | Actions have **wind-up → resolve → recovery** phases measured in seconds; actors overlap | Simultaneous *and* reactive. Speed matters smoothly. Interrupts, parries and feints fall out naturally | Needs clear telegraph presentation |

### Recommendation: C, with no fixed round
There is **no round at all**. Time is seconds on one clock, and every action takes
as long as it takes.

- **The sim tick is fine-grained** (0.1 s internally). Designers think in seconds: a
  dagger jab ~1 s, a sword cut ~1.5 s, a greatsword ~3 s, drawing and loosing a bow
  ~3 s, a spell anywhere from ~2 s to minutes, a ritual hours.
- **Everyone acts in sync**, in the sense that all actions run on the same clock and
  overlap. A slow heavy swing can be interrupted during its wind-up by a fast jab.
- **The player decides only when their character is free:** when an action finishes,
  or when an interrupt offers a reaction (parry, dodge, abort).
- **Durations and rates are per second**, not per round: bleeding in ml/s, poison
  ticks at its own interval, spell effects last N seconds.
- **Step mode advances to the next decision point.** Optionally, "wait N seconds" or
  "wait until something happens" (as in classic roguelikes).

#### What a fixed round would have given, and how to replace it
A round gives players a unit to reason in ("I can do two things before it reaches
me"). Without one, provide that through presentation instead:
- **An action timeline:** a bar showing your current action and the actions you can
  *perceive* (telegraphs, below), placed in time. It is gated by knowledge like
  everything else. An unskilled character sees "something is coming", with no
  timing.
- **Duration previews:** before committing, show roughly how long an action will
  take ("~2 s") and what you can perceive happening in that window.
- **Commitment as the trade-off:** long actions are powerful but leave you exposed.
  That's the tactical heart of a no-round system, and the timeline makes it legible.

### Predictions are telegraphs, gated by knowledge
A wind-up is a **telegraph**. How much of it the player sees comes from the
perception layer (see `01`):

| Character knowledge | What the player sees during an enemy wind-up |
|---|---|
| None | "It's moving" (motion only) |
| Basic combat skill | "It's attacking you" and roughly when |
| Weapon or technique knowledge | "An overhead cut, landing in ~1 s" |
| Knowledge of the creature | "Feint likely, it favours the left" and target body part |

**Wits and Visualisation split the work** (see `02`):
- **Wits** detects *that* a threat is coming, from where, and when: "a threat from
  the left, soon".
- **Visualisation** pictures *what* it is: a sword swing or a knee to the gut.
- Knowledge of the technique or creature adds the rest (target, likely feint).

So prediction isn't a separate system. It's **battle knowledge rendered through
belief**, and it scales with the combat skill and creature-knowledge you earn (see
`02`). True **foresight** (simulating ahead, showing outcomes) stays a rare
magical or technological power, possible because the sim is deterministic.

### Smoothness
- In continuous mode, wind-ups animate in real time and auto-pause triggers on new
  telegraphs aimed at you (configurable).
- In step mode, the sim jumps straight to the next decision point, so there's no dead
  waiting.
- Action plans ("keep attacking until it flees or I'm hurt") reduce
  micro-management.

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
- ~~Is the tick length 0.1 s?~~ Settled: 1 ms, content in seconds (Decision 0004-3).
- Typical action durations need a first-pass table.
- What are the default interrupt rules in continuous mode?
- What does a timed prompt do when several enemies attack at once? (The notes say
  multiple enemies should scale difficulty.)
