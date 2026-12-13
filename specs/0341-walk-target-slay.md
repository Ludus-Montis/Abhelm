---
spec_type: code
issue: 341
status: draft
---

# Spec 0341: Walk, target anything, slay

The first playable loop. The player walks the character around the camp map, moves a look
cursor over anything perceived (a creature, the ground, the character themself), inspects
it, and kills a creature with a slay stub. The body stays and reads as lying still.

## Pre-mortem
- **Regret in a month:** an input loop welded to the glyph frontend, rewritten for the
  engine (Decision 0002-1). Guarded by Decision 0341-1: the loop lives in `abhelm-play`,
  a belief-side crate every frontend shares.
- **Riskiest assumption:** that the step driver (one command, then the world runs until the
  character needs a decision) feels like play, not like filling in a form. Every view so
  far has been scripted.
- **Cheapest test:** steps 1–3: walking, the play session and a `play` verb in the glyph
  frontend. The owner plays step 3's PR (walk the camp map) before steps 6–7 build
  targeting on the loop; steps 4, 5, 8 and 8b don't depend on the loop and may run beside it.

## Context
**The player can now:** walk the character around the camp map, target and inspect
anything they perceive (a creature, the ground under it, themself), and slay a creature
next to them, which then lies still.

- Issue #341. Decisions 0341-1 to 0341-5; builds on 0004-2 (ordered apply), 0004-5 (the
  entry contract), 0039-1 (the port), 0078-2 (traits on any holder), 0137-2 (recognition
  by best overlap), 0137-3 (percepts), 0137-5 (seeded knowledge), 0275-5 (seen but not
  known), 0297-2 (descriptions as data); design 03 (timed actions, the step driver).
- The glyph view is a stand-in, not the agreed look (#342, Decision 0002-1).
- Later: travel to a chosen tile (pathing, #352), the continuous clock driver, what a kill
  teaches (#140), breath and other senses (#79), anatomy and wounds (#81, #282).

### Qualitative questions
- **General rule:** a step's duration is length over walking pace for every direction;
  every step and slay resolves the same way whether its tile or target is free, held,
  out of reach or gone (the time is spent). Every perceived thing on a tile is in its
  stack; the character is a percept like any other. Grounds are recognised by the
  creatures' rule. Posture and motion are read from every body; Dead only sets posture.
- **Order independence:** two steps into one tile on one tick resolve in the ordered apply
  (Decision 0004-2), not creation order; the stack is in percept id order, then the
  ground; descriptors in class order.
- **Bounded work:** a step checks one tile's occupancy through the space module's index; a
  slay checks one target's tile; posture and motion are read per perceived body, once per
  perceive; ground recognition is one best-overlap pass per tile in sight (bounded by
  sight range), as for percepts.
- **Truth/belief:** `abhelm-play` sees only `abhelm-api`. A tile carries its perceived
  ground, no longer its ground key. A step or slay that finds nothing is never refused, so
  no refusal reveals an unseen body. Sight reports lying and still, never dead.
- **Pillars:** the character reads the world through what it knows: the grass it doesn't
  hold is "short green foliage", and the body it killed is only lying still.

## Decisions
- [0341-1](../docs/decisions/0341-1-belief-side-play-crate.md): the play loop lives in a
  belief-side crate, driven step by step.
- [0341-2](../docs/decisions/0341-2-a-step-is-a-timed-move.md): a step is a timed move in
  eight directions, never refused.
- [0341-3](../docs/decisions/0341-3-every-perceived-thing-is-a-target.md): everything
  perceived on a tile is a target, cycled as a stack.
- [0341-4](../docs/decisions/0341-4-ground-perceived-by-its-traits.md): a ground is
  perceived by its visible traits and recognised like a creature.
- [0341-5](../docs/decisions/0341-5-slay-stub-and-death.md): a slay stub kills what is in
  reach; death is a state, seen as lying still.

## Behaviours

```json behaviours
[
  {
    "id": "self-perceived",
    "shows": "The character perceives themself on their own tile, like anything else",
    "check": {
      "moment": "first",
      "select": { "in": "percepts", "where": { "is_self": true } },
      "expect": { "at": { "x": 7, "y": 3 } }
    }
  },
  {
    "id": "walked",
    "shows": "Steps move the character, and sight moves with them",
    "check": {
      "moment": "walked",
      "select": { "in": "percepts", "where": { "is_self": true } },
      "expect": { "at": { "x": 17, "y": 3 } }
    }
  },
  {
    "id": "sight-follows",
    "shows": "A tile out of sight at the start is in sight after the walk",
    "check": {
      "moment": "walked",
      "select": { "in": "tiles", "where": { "at": { "x": 23, "y": 3 } } },
      "expect": { "at": { "x": 23, "y": 3 } }
    }
  },
  {
    "id": "ground-recognised",
    "shows": "A held ground reads as what is seen, identified",
    "check": {
      "moment": "first",
      "select": { "in": "tiles", "where": { "at": { "x": 7, "y": 3 } } },
      "expect": { "ground": { "description": { "identified_as": "grass" } } }
    }
  },
  {
    "id": "ground-seen-not-known",
    "shows": "A ground the character doesn't hold reads only as what is seen",
    "check": {
      "moment": "first",
      "select": { "in": "tiles", "where": { "at": { "x": 0, "y": 0 } } },
      "expect": { "ground": { "description": { "identified_as": null } } }
    }
  },
  {
    "id": "standing-still",
    "shows": "A living creature that isn't stepping reads as standing still",
    "check": {
      "moment": "first",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "description": { "descriptors": [{ "size_comparison": "dog" }, { "posture": "standing" }, { "motion": "still" }] } }
    }
  },
  {
    "id": "slain-lies-still",
    "shows": "A slain creature's body stays, lying still; nothing says dead",
    "check": {
      "moment": "slain",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "subject": "rat", "description": { "descriptors": [{ "size_comparison": "dog" }, { "posture": "lying" }, { "motion": "still" }] } }
    }
  }
]
```

## Steps

### Step 1: A step is a timed move
**Needs:** none
**Touches:** `crates/abhelm-api/src/command.rs`, `crates/abhelm-quantities/src/lib.rs`, `crates/abhelm-sim/src/action/`, `crates/abhelm-sim/src/resolution/`, `crates/abhelm-sim/src/sim/`, `crates/abhelm-sim/tests/step.rs`, `crates/abhelm-perception/src/sim_port.rs`, `crates/abhelm-scenario/src/scenario.rs`, `crates/abhelm-scenario/src/spawning.rs`, `schema/`, `docs/reference/glossary.md`
**Pattern:** *Command pattern over timed actions* (Decision 0341-2, design 03): the port's
`Command::Move(Direction)` becomes `Action::Step(Direction)`, scheduled for length over
the mover's `WalkingPace` and resolved in the ordered apply (Decision 0004-2), where the
space module's occupancy index decides whether the mover enters. Alternatives: move at
command time and wait out the duration after (the body would arrive before the time
passes); refuse a blocked step at the port (leaks an unseen body).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the character at (7, 3) with a walking pace of 1.4 m/s on 1 m tiles, when it steps
  east, then it is at (8, 3) once 714 ticks have passed, and needs a decision then.
- Given a diagonal step, then it takes the tile size × √2 over the pace (1010 ticks).
- Given a step off the map, or into a tile holding a body, then the character stays and
  the step's time is spent.
- Given two movers stepping into one free tile on the same tick, then the first in apply
  order enters and the other stays, whichever was created first.

Done when: `crates/abhelm-sim/tests/step.rs` is green; a scenario's `character` takes an
optional `walking_pace` (the schema updated).

### Step 2: The play session
**Needs:** step 1
**Touches:** `crates/abhelm-play/` (new), `Cargo.toml`, `xtask/src/arch_check.rs`, `CLAUDE.md`, `docs/reference/glossary.md`
**Pattern:** *Application service over a port* (Decision 0341-1): `PlaySession<P: Port>`
holds the last `Advance` and takes an `Intent` (`Step(Direction)`, `Wait`, `Quit`),
gives the port its `Command` and advances until a decision is needed. A frontend owns no
play state. `arch-check` learns belief-side crates: a frontend may depend on
`abhelm-api` and crates that depend only on it. Alternatives: a module in `abhelm-api`
(player-side state in the port); `play.rs` in the glyph crate (the pre-mortem's regret).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a session over a fake port, when the intent is `Step(East)`, then the port is
  given `Command::Move(East)` with `StopCondition::NeedsDecision`, and the session holds
  the advance it returned.
- Given `Quit`, then the session ends without advancing.
- Given a frontend depending on `abhelm-play`, then `arch-check` passes; given
  `abhelm-play` depending on `abhelm-perception`, then it fails.

Done when: `crates/abhelm-play/tests/session.rs` and the arch-check test are green.

### Step 3: Play the glyph frontend
**Needs:** step 2
**Touches:** `frontends/abhelm-glyph/src/main.rs`, `frontends/abhelm-glyph/src/play.rs` (new), `frontends/abhelm-glyph/Cargo.toml`, `frontends/abhelm-glyph/tests/keys.rs`, `scenarios/walk-target-slay.json` (new), `docs/reference/glossary.md`
**Pattern:** *Passive view with an input adapter* (Decision 0341-1): `abhelm-glyph play
<scenario>` runs a terminal loop: a key map turns keys into intents (arrows and `yubn` or
the numpad for the eight directions, `.` wait, `q` quit), the session advances, the
screen redraws the perceived view. The key map is a pure function, tested apart from the
terminal. The new scenario (the camp map; the character at (7, 3) with a walking pace of
1.4 m/s; the wolf, the giant rat at (18, 3) and the snake as in `know-your-enemy-seen`;
knowledge of creatures as there) is what the owner plays.
Alternatives: keep capture-only and script feel (tests nothing about feel).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the key `l` or right arrow, then the intent is `Step(East)`; given `u`, then
  `Step(NorthEast)`; given `.`, `Wait`; given `q`, `Quit`; given an unmapped key, none.
- Given `play` with a scenario path, then the binary starts the loop (smoke-tested with a
  scripted key stream ending in `q`).

Note: `scenarios/walk-target-slay.json` copies the map of `know-your-enemy-seen`; a step that
edits the camp map edits both.

Done when: `frontends/abhelm-glyph/tests/keys.rs` is green. **The owner plays the PR**
before step 6 starts (the pre-mortem's test).

### Step 4: The character perceives themself
**Needs:** none
**Touches:** `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/src/sense/`, `crates/abhelm-perception/tests/self_percept.rs`, `crates/abhelm-scenario/tests/snapshots/`, `frontends/abhelm-glyph/src/`, `docs/reference/glossary.md`
**Pattern:** *One rule over every perceived thing* (Decision 0341-3): the controlled
character is sensed on its own tile as any body is, and its percept is marked `is_self`.
`character_at` stays as a convenience read from the self percept. The glyph draws the self
percept with the character's `@`. Alternatives: a separate self panel (a second path
through Inspect).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the character at (7, 3), then the view has exactly one percept marked `is_self`,
  at (7, 3), and `character_at` equals its tile.
- Given the scene built in the opposite order, then the views are equal.
- Given any view, then no other percept is marked `is_self`.

Done when: `crates/abhelm-perception/tests/self_percept.rs` is green; goldens updated.

### Step 5: Grounds are perceived by their visible traits
**Needs:** none
**Touches:** `content/grounds/`, `content/traits/`, `crates/abhelm-content/src/grounds.rs`, `schema/`, `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/recognise/`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/ground.rs`, `crates/abhelm-scenario/src/knowledge.rs`, `crates/abhelm-scenario/tests/snapshots/`, `scenarios/know-your-enemy-seen.json`, `frontends/abhelm-glyph/src/map.rs`, `frontends/abhelm-glyph/tests/`, `docs/reference/glossary.md`
**Pattern:** *Reuse of the recognition rule* (Decisions 0341-4, 0137-2, 0297-2): grounds
list traits; a tile in sight carries a `PerceivedGround` whose description lists the
visible traits and is identified by best overlap against held ground subjects. Recognition
runs once per distinct ground per view (*memoised per view*), not once per tile. This is
the one ground step for H1: spec 0342's ground step was merged into it, so spec 0342
builds on this one. The glyph
map draws a held ground by its identification and an unheld one with the seen-not-known
mark (Decision 0275-5). Alternatives: show the ground's name (a special case of
knowledge); a feature list apart from traits (a second recognition path).
**Model:** opus
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given grass with traits `foliage_covered`, `short`, `green` and the character holding
  `grass`, then the tile's ground is identified as `grass` with those descriptors.
- Given brush the character doesn't hold, then its ground has no identification and its
  descriptors are what is seen (`foliage_covered`, `low`, `dense`, `green`).
- Given any tile in sight, then the view holds no `GroundId`.
- Given a `camp` tile the character holds nothing about, then `camp` appears nowhere in
  the view: not as an identification, a key or a description word.
- Given a view with many tiles of two ground kinds, then recognition runs twice, not once
  per tile (counted by a test probe).
- Given the map built in the opposite order, then the views are equal.

Done when: `crates/abhelm-perception/tests/ground.rs` is green; the `know-your-enemy-seen`
scenario seeds the grounds it held before (so its stills read as they did), and the
goldens are updated.

### Step 6: Target anything on a tile
**Needs:** steps 2, 4, 5
**Touches:** `crates/abhelm-api/src/target.rs` (new), `crates/abhelm-api/src/lib.rs`, `crates/abhelm-play/src/`, `crates/abhelm-play/tests/target.rs`, `docs/reference/glossary.md`
**Pattern:** *Presentation state in the application service* (Decision 0341-3): the
session holds a `LookCursor` (a tile in sight) and the target, kept by identity, in that tile's
`TileStack` (its percepts in percept id order, then its ground); intents `Look(Direction)`
and `Cycle` move them; `target()` names the stack entry as a `Target`. The cursor
starts on the self percept. Alternatives: the frontend picks from the tile (it would
decide what a command acts on).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the cursor on the giant rat's tile, then the stack is the rat's percept, then the
  ground, and `Cycle` moves from one to the other and back.
- Given the cursor on the character's own tile, then the first target is the self percept.
- Given a `Look` intent that would leave the tiles in sight, then the cursor stays.
- Given the targeted percept is no longer perceived after an advance, then the target
  falls back to the cursor tile's first stack entry.

Note (step 4 review): the self percept is a target like any other, so a command on it
(Slay on yourself) must be handled on purpose. The truth sidecar maps its id to the
controlled entity.

Done when: `crates/abhelm-play/tests/target.rs` is green.

### Step 7: Look and inspect in the glyph frontend
**Needs:** steps 3, 6
**Touches:** `frontends/abhelm-glyph/src/`, `frontends/abhelm-glyph/tests/render.rs`, `frontends/abhelm-glyph/tests/keys.rs`, `docs/reference/glossary.md`
**Pattern:** *Passive view* (spec 0137 step 9, Decision 0341-1): `x` toggles look mode,
where direction keys move the cursor and `Tab` cycles the stack; the map marks the cursor
tile; the Inspect panel shows the target, a percept as today or a ground by its
description ("Short green foliage: grass", or "Low dense green foliage" with `?`).
Alternatives: a separate ground panel (a second Inspect path).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given look mode on the character's tile, then Inspect shows the self percept.
- Given `Tab` on the giant rat's tile, then Inspect moves from "A rat the size of a dog" to
  the grass under it.
- Given the cursor on brush, then Inspect phrases only what is seen, marked `?`.

Done when: `frontends/abhelm-glyph/tests/render.rs` is green.

### Step 8: Slay and death as a state in the sim
**Split at build:** step 8 was over size, and `Command::Slay(Target)` needs step 6's
`Target`, which was being built beside it. As the spec allowed, this step is the sim half
(`tests/slay.rs`) and keeps the plain heading, so the issue sync still matches it (#367);
step 8b, its second half, perceives posture and motion and takes the slay through the port.
**Ordering:** slay and death go through the same keyed apply order as steps (step 1's `Sim::apply_steps`, now `Sim::apply_actions`).
**Needs:** step 1
**Touches:** `crates/abhelm-api/src/advance.rs`, `crates/abhelm-sim/src/action/`, `crates/abhelm-sim/src/body/`, `crates/abhelm-sim/src/sim/`, `crates/abhelm-sim/src/snapshot/`, `crates/abhelm-sim/tests/slay.rs`, `crates/abhelm-perception/src/sim_port.rs`, `crates/abhelm-scenario/tests/snapshots/`, `docs/reference/glossary.md`, `docs/reference/snapshot-format.md`
**Pattern:** *State kind as a component* (Decision 0341-5, design 09): `Action::Slay`
resolves in the ordered apply (`Sim::apply_actions`, which orders steps and slays alike); a
living body in reach gains `Dead`, leaves the scheduler (its repeat is removed; a queued
tick is dropped when it pops, as for a despawned actor) and is set `Posture::Lying`.
Alternatives: a corpse entity (loses identity); removing the dead from the scheduler's
queue at once (a scan of the queue for nothing the lazy drop doesn't give).
**Model:** opus
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the character at (17, 3) and the giant rat at (18, 3), when it slays the rat, then
  after the slay's duration the rat is `Dead`, still at (18, 3), and is no longer
  scheduled.
- Given a target two tiles away, nothing named (a ground), or a body already dead, then
  nothing changes and the time is spent.
- Given the character slays themself, then an advance waiting for a decision returns
  `ControlledCharacterDead`.
- Given a snapshot taken after the slay, then it restores with the rat `Dead` and lying.

Done when: `crates/abhelm-sim/tests/slay.rs` is green.

### Step 8b: Posture and motion seen, and slay through the port
**Split at build:** the second half of step 8 (see there).
**Needs:** steps 6, 8
**Touches:** `crates/abhelm-api/src/command.rs`, `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/`, `crates/abhelm-perception/tests/posture.rs`, `crates/abhelm-perception/tests/` (descriptor expectations), `crates/abhelm-scenario/tests/`, `frontends/abhelm-glyph/src/record.rs`, `frontends/abhelm-glyph/src/percept_list.rs`, `frontends/abhelm-glyph/tests/`, `docs/reference/glossary.md`
**Pattern:** *Anti-corruption layer* (Decisions 0039-1, 0341-5): sight reads `Posture` and
motion (stepping or still) as perceived elements, listed in the description after size.
`Command::Slay(Target)` reaches the sim as `Action::Slay`: the port resolves a
`Target::Percept` to the entity it names, inside the adapter (from the last view's
percepts), and a ground, or a percept no longer perceived, to `Action::Slay(None)`; it
returns nothing that says whether it found one. Alternatives: sight reports dead (a fact
sight can't give); a refusal for an unknown target (reveals truth).
**Model:** opus
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the slain rat in sight, then its descriptors are size, `lying`, `still`, and no
  descriptor or fact says dead; given a living wolf, `standing`, `still`.
- Given a creature partway through a step, then its motion is `moving`.
- Given the port is given `Command::Slay(Target::Percept(id))` for the rat's percept, then
  the rat is slain; given `Target::Ground(_)` or an id not in the last view, nothing
  changes and the time is spent.
- Given the character slays themself through the port, then the advance returns
  `ControlledCharacterDead`.

Done when: `crates/abhelm-perception/tests/posture.rs` is green; the descriptor
expectations elsewhere (perception, scenario and glyph tests, goldens) list posture and
motion.

### Step 9: Slay from the play session and the showcase
**Needs:** steps 7, 8b
**Touches:** `crates/abhelm-play/src/`, `crates/abhelm-play/tests/slay.rs`, `frontends/abhelm-glyph/src/`, `frontends/abhelm-glyph/tests/record.rs`, `scenarios/walk-target-slay.json`, `crates/abhelm-scenario/src/scenario.rs`, `docs/reference/glossary.md`
**Pattern:** *Command pattern* (Decisions 0341-1, 0341-5): the `Slay` intent gives
`Command::Slay(target)`; `k` slays the target in the glyph frontend; when the controlled
character dies the session shows the view and ends. The showcase scenario's script steps
east ten times, targets the rat and slays it; the scenario now seeds the grounds `grass`,
`tree` and `camp` as held, not `brush` (step 5's ground knowledge), capturing the stills `first`, `walked` and
`slain` with the target selected. Alternatives: slay by direction (a second way to name
what a command acts on).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the target is the giant rat, when the intent is `Slay`, then the port is given
  `Command::Slay(Target::Percept(id))`.
- Given the advance returns `ControlledCharacterDead`, then the session ends.
- Given the showcase scenario `walk-target-slay`, then its capture shows
  `0341/self-perceived`, `0341/walked`, `0341/sight-follows`, `0341/ground-recognised`,
  `0341/ground-seen-not-known`, `0341/standing-still` and `0341/slain-lies-still`, over
  the three stills, the walk changing over time (Decision 0275-2).

Done when: `crates/abhelm-play/tests/slay.rs` and `frontends/abhelm-glyph/tests/record.rs`
are green; the showcase scenario is captured.

## Built
<!-- step, PR, date -->
- Step 1: a step is a timed move (#360); `Action::Step`, `WalkingPace`, snapshot `save_version` 6 (2026-12-11).
  `Sim::spawn_walker` and `SpawnError::CannotWalk` serve the shared-tile scenario. A step
  checks only its destination tile (corner-cutting is allowed); "holding a body" means any
  placed entity until bodies and items differ.
- Step 2: the play session (this PR); `abhelm-play` with `PlaySession` and `Intent`
  (`Step`, `Wait(Ticks)`, `Quit`); `arch-check` learns belief-side crates. `Wait` carries its
  span because `Command::Wait` needs one. `intend` returns whether the session has ended.
- Step 8: slay and death as a state in the sim (this PR); `Action::Slay(Option<EntityId>)`
  with an authored `SLAY_DURATION` (1 s), `Dead` and `Posture` in `abhelm_sim::body`,
  `Sim::apply_actions` (steps and slays in one keyed order, the `step_order` stream key
  kept), `StopReason::ControlledCharacterDead` (sim and port), snapshot `save_version` 7.
  A dead actor's queued tick is dropped when it pops (lazy removal): any later change to
  the scheduler or `Sim::resolve` keeps the `is_dead` filter. Split at build: 8b perceives posture
  and motion and resolves `Command::Slay(Target)` in the adapter.
- Step 5: grounds perceived by their visible traits (#364); `PerceivedGround` on `TileInSight`,
  `Descriptor::Trait`, the port's `GroundId` removed; `Subject::Ground`, `recognise_ground`,
  `grounds_in_sight` (memoised per view) and the `Grounds` table in perception; grounds list
  `traits` in content (`content/traits/grounds.json`). Ground descriptors are in trait key
  order. On the owner's word (Decision 0364-1), a percept and a perceived ground carry one
  `Recognised` shape (tier, subject, likeness, description, facts), so unheld brush beside
  held grass reads "like grass" with how it differs. The glyph map brackets the selected
  tile (`[r]`), and the stills draw reverse video, so the list's selection shows too.
- Step 6: target anything on a tile (this PR); `Target` in `abhelm-api`; `LookCursor`, `TileStack`
  and `Intent::{Look, Cycle}` in `abhelm-play`. `Look` and `Cycle` advance nothing. The session
  keeps the target by identity, so it survives an advance while still in the cursor tile's stack. If the cursor tile leaves
  sight, the cursor returns to the self percept (step 7's frontend shows this).
- Step 8b: posture and motion seen, and slay through the port (this PR); `Descriptor::{Posture,
  Motion}` with `Posture` and `Motion` in `abhelm-api`, listed after size; `Command::Slay(Target)`;
  `Sim::action_underway` (the controlled character's started action, or another actor's repeat)
  feeds motion. The sim port keeps the last view's percept-to-entity map always (no longer only
  for the truth sidecar) and resolves a slay's target through it; a ground or an unknown id is
  `Action::Slay(None)`. A slay's target must come from the last advance's view: each advance
  rebuilds the map, so steps 7 and 9 slay from the view the player was shown. The glyph list phrases them ("a grey wolf, standing still"). The
  know-your-enemy behaviours in specs 0137 and 0297 list posture and motion, since lists match by
  equality.
