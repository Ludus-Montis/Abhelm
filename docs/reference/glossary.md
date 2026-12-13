# Glossary: the project language

The words Abhelm uses for its concepts, in design, code, data and docs (Decision 0009-1).

**Before naming anything new** (a type, module, field, function, content key or data file),
look the concept up here and use its term. If it isn't here, add it **in the same PR**.
Where a design doc uses a different word, the glossary wins, and the doc gets fixed when
next touched.

Columns:
- **In code:** the identifier forms (`TypeName`, `field_name`, `module`). Forms marked
  *proposed* are not in code yet; the first PR that uses a term confirms or changes its
  form here.
- **Side:** `truth` (sim-internal, never reaches a frontend), `belief` (what a character
  holds; may reach a frontend through `abhelm-api`), `both` (exists on each side as two
  types), or `n/a`.
- **Avoid:** words that mean the same thing and must not be used for it.

## Architecture

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Truth | The actual state of the world, held only by the sim | `abhelm-sim` types | truth | real, actual, ground state | 01, 08 |
| Belief | What a character holds to be so; may be wrong, faded or missing | `abhelm-perception` types | belief | knowledge state, view model | 01, 08 |
| Perceived view | Everything a frontend may render: the controlled character's beliefs plus what they currently sense | `PerceivedView` in `abhelm-api` (its `character_at` tile, its `tiles` in sight and its `percepts`), built by `abhelm_perception::present::view` | belief | world view, snapshot, render state | 08 |
| Command | A request from a frontend to the sim (move, attack, craft, ask…), for the controlled character | `abhelm_api::Command` (`Wait`); the sim's twin `abhelm_sim::sim::Command` (`Act(Action)`) | both | input, action request, message | 08 |
| Frontend | Anything that turns perceived views into presentation and input into commands: glyph, engine, headless | `abhelm-glyph`, `abhelm-headless` | n/a | client, renderer, UI layer | 08 |
| Belief-side crate | A crate that depends only on `abhelm-api` (and other belief-side crates), so a frontend may depend on it | `abhelm-play`; checked by `xtask arch-check` | belief | shared client, frontend core | 0341-1 |
| Play session | The player's side of a run: the last advance, the look cursor and the target; turns intents into commands and advances the port step by step | `PlaySession` in `abhelm-play` | belief | game loop, controller, input manager | 0341-1 |
| Intent | What the player means by an input, before it is a command: step in a direction, wait, look, cycle, slay, quit | `Intent` in `abhelm-play` | belief | input event, key action | 0341-1 |
| Key map | The pure function from a pressed key to an intent (arrows and `kulnjbhy` or numpad digits step, `.` waits, `q` quits); a frontend's input adapter | `key_intent` in `abhelm-glyph` | belief | key bindings, controls | 0341-1 |
| Wait span | How long one wait intent lets the world run: one second of sim time | `WAIT_SPAN` in `abhelm-glyph` | belief | wait time, rest length | 0341-1 |
| Seed | The number from which every random stream in a run derives | `seed` | n/a | random state | 03, 08 |
| RNG stream | A system's named label in every keyed draw, so systems never share random numbers | `RngStream` in `abhelm_sim::random` | truth | rng, random | 08, 0004-6 |
| Keyed draw | A random value computed as a pure hash of seed, stream, tick and salt; no stored state | `draw`, `draw_unit`, `draw_range` in `abhelm_sim::random` | truth | roll, rand | 0004-6 |
| Event log | Append-only record of meaningful world events | `EventLog`, `WorldEvent` in `abhelm_sim::event_log`; `WorldEvent::{Spawned, Despawned, ActionResolved}`; `Spawned` carries the expanded traits (0044-1) | truth | history list, journal (journal is the character's) | 08, 0004-8 |
| Snapshot | A serialised copy of the whole world state, versioned; JSON through our own serde types | `Snapshot`, `save_version`, `SAVE_VERSION`, `Sim::snapshot`, `Sim::from_snapshot` in `abhelm_sim::snapshot` | truth | save state, dump | 08, 0004-8 |
| Component registry | Every component kind a snapshot covers, by name, with how to export and import it | `ComponentRegistry` in `abhelm-storage` | truth | serializer table, type map | 0004-8 |
| World | The storage facade holding every entity and its components; hides the storage library | `World` in `abhelm-storage` | truth | registry, store, ECS | 0004-1 |
| Entity id | Names an entity; never ranks it (no `Ord`) | `EntityId` | truth | handle, key, index | 0004-1 |
| Component | One kind of state an entity may hold (a body, an inventory, a mind); gained and lost at runtime | `Component` bound; `ComponentRef` (a borrow from `World::get`) | truth | property, attribute (traits are data, not components) | 0004-1 |
| Intent | What a rule's gather phase proposes for one entity, before apply resolves it | `Intent` (the type parameter of `resolution::gather`; each rule names its own, e.g. `Move`) | truth | action request, delta | 0004-2 |
| Gather, apply | The two phases of resolution: pure (parallel) gather of intents from one state, then serial apply by rule | `gather`, `gather_then_apply` in `resolution`; a rule's `apply` closure | truth | update, tick (a tick is time) | 0004-2 |
| Actor | An entity that takes actions on the clock; a resolution batch is a set of actors | `actor`, `actors` | truth | agent, unit, mover | 03, 0004-2 |
| Stop condition | When `advance` returns: a decision needed, ticks elapsed, a tick reached, an auto-pause | `StopCondition::{NeedsDecision, TicksElapsed, UntilTick}` in `abhelm-api`, twinned in `abhelm_sim::sim` | both | breakpoint | 0004-5 |
| Command script | A run's commands as `(Tick, Command)` pairs | `CommandScript` (`entries`, `run`) in `abhelm-api` | n/a | input log, macro | 0004-5 |
| Port | What a frontend drives the world through: commands in, perceived output out; depends on no truth crate | `Port` trait in `abhelm-api` | n/a | interface, facade, gateway | 0039-1 |
| Sim port | The adapter that implements the port over the sim, mapping between the port's types and the sim's | `SimPort` in `abhelm_perception::sim_port` | truth | bridge, wrapper | 0039-1 |
| Advance | One call that applies commands and runs the world until a stop condition holds; also what it returns (why and when it stopped) | `advance`, `Advance` in `abhelm-api`; `Sim::advance`, `Advance` in `abhelm_sim::sim` | both | step, update, tick | 0004-5 |
| Stop reason | Why an advance returned | `StopReason::{NeedsDecision, TicksElapsed, TickReached, NoControlledCharacter}` | both | exit code, status | 0004-5 |
| Sim | One run's whole state: world, clock, event log and seed | `Sim` in `abhelm_sim::sim` | truth | game, engine, state | 0004-5 |
| Controlled character | The character the player's commands are for; the run needs a decision when its action ends | `Sim::controlled`; a scenario's `character` (`ScenarioCharacter`) puts it on a tile | truth | player, avatar, hero | 03, 0004-5 |
| Logged event | One event-log entry: a tick and a `WorldEvent` | `LoggedEvent` | truth | log line | 0004-8 |
| Tick before last | A refused event-log append: its tick is earlier than the log's last entry (the log stays in tick order) | `TickBeforeLast` | truth | out of order error, invalid tick | 0004-8 |
| Scenario | A seed, starting content and a command script, run headless | `Scenario` (`seed`, `actors`, `script`, `last_tick`, `load`, `with_actors_reversed`), `ScenarioActor` (`creature`, a content reference), `ScriptEntry`, `ScenarioCommand`, `ScenarioError` in `abhelm-scenario`; `scenarios/` | n/a | test case, level | 0002-11, 0026-1 |
| Launcher | The composition root a frontend starts from: builds the sim behind the port and runs it; only a frontend binary's root file may name it | `abhelm-scenario` (`load_content`, `run`) | truth | bootstrap, harness, runner | 0026-1 |
| Run record | What a scenario run leaves: the end snapshot (event log included), its digest, and each actor's resolution ticks | `RunRecord` (`snapshot`, `digest`, `resolutions_by_actor`, `write`), `run` in `abhelm-scenario` | truth | result, report, output | 0026-1 |
| Golden run | A scenario whose end snapshot is pinned (`insta`); a changed outcome fails it and shows the diff | `tests/snapshots/golden__<scenario>.snap` in `abhelm-scenario` | n/a | baseline, fixture | 08, spec 0003 |
| Showcase scenario | The scenario a slice ends in, demonstrating it end to end; a golden run, captured for Gate 2 (spec 0004's is `scenarios/core-tech-two-wolves.json`) | `scenarios/<spec-slug>-<subject>.json`, tested in `abhelm-scenario/tests/<spec_slug>_showcase.rs` | n/a | demo, example | workflow, spec 0004 |
| Swapped-order trial | A scenario rerun with its actors created in reverse order; each actor's outcomes must agree | `Scenario::with_actors_reversed` | n/a | shuffle test | spec 0003, 0004-6 |
| Digest | A pinned hash (FNV-1a) of a snapshot's canonical bytes, compared for determinism | `digest` in `abhelm_sim::snapshot` | n/a | checksum | spec 0003, 0004-8 |

## Time

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Tick | The sim's atomic unit of time: 1 ms (Decision 0004-3). `Tick` is an instant, `Ticks` a span | `Tick`, `Ticks`, `TICK_LENGTH` (`abhelm-quantities`) | truth | turn, frame, step (step is a clock mode) | 03 |
| Scheduler | Priority queue keyed by the tick each actor is next ready | `Scheduler` in `abhelm_sim::scheduler` | truth | turn manager, game loop | 03, 08 |
| Batch | Every actor ready at one tick, popped together by the scheduler and resolved by one gather/apply; a set, its order means nothing | `Batch` (`tick`, `actors`), `Scheduler::next_batch` | truth | turn, group, wave | 03, 0004-2 |
| Tick overflow | A span that would make an instant pass the last tick; refused as an error, never a panic or a wrap | `Tick::checked_add` (`abhelm-quantities`), `TickOverflow` (`abhelm_sim::scheduler`) | truth | wraparound, max time | 0009-3 |
| Action | Something an actor does over time | `Action::Wait` in `abhelm_sim::action` | both | move (a move is one kind of action) | 03 |
| Step | An action that moves its actor one tile in one of eight directions, taking its length over the actor's walking pace; a blocked step spends the time and the actor stays | `Command::Move(Direction)` in `abhelm-api`; `Action::Step(Direction)` in `abhelm_sim::action` | both | move (for the action's name), walk command | 0341-2 |
| Walking pace | How fast a body walks: a speed, authored for now, derived from stats and form later | `WalkingPace(Speed)` in `abhelm_sim::action`, `Speed` in `abhelm-quantities`; a scenario character's `walking_pace` | truth | move speed, speed (alone) | 0341-2, 03 |
| Underway | The action the controlled character has started and not finished, kept so it resolves when its time is up; only a step needs it | `Underway(Action)` (a component); `Sim::action_underway` reads it, or the action another actor repeats | truth | current action, pending action | 0341-2 |
| Wait | An action of doing nothing for a span | `Action::Wait`, `Command::Wait` | both | idle, pass, skip | 0004-5 |
| Repeat action | Placeholder until speed derivation: the action a non-controlled actor takes again each time it is ready | `RepeatAction` (a component) | truth | loop, default action | spec 0004 |
| Wind-up | The phase before an action takes effect; can be read and interrupted | `WindUp` / `wind_up` (proposed) | both | startup, cast time | 03 |
| Resolve | The instant an action takes effect | `Resolve` (proposed) | truth | hit, apply | 03 |
| Recovery | The phase after an action before the actor is ready again | `Recovery` (proposed) | both | cooldown (a cooldown is per ability) | 03 |
| Telegraph | A perceived sign of another actor's wind-up, gated by knowledge | `Telegraph` (proposed) | belief | tell, warning | 03 |
| Clock mode | How the frontend advances ticks: step, or continuous with auto-pause | `ClockMode::{Step, Continuous}` (proposed) | n/a | game speed | 03 |
| Auto-pause | Continuous mode stopping on an interrupt (hostile seen, damage, dialogue) | `auto_pause` (proposed) | n/a | | 03 |
| Foresight | A rare power that simulates a fork of the state ahead and shows it | `Foresight` (proposed) | belief | prediction (predictions are telegraphs) | 03 |

## Perception and knowledge

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Fact | One unit of belief: a subject, an aspect and a depth, with clarity, evidence and trust | `Fact` (proposed) | belief | memory, info, data | 02 |
| Subject | What a fact is about; sits in a taxonomy (`Beast → Canine → Wolf → Grey wolf`) | `SubjectId` in `abhelm_sim::mind` (a creature or classification key); `Subject::{Kind, Classification}` and `Subjects` in `abhelm_perception::recognise` (a subject as content describes it, built by the launcher) | both | topic, entity type | 02 |
| Name | What a subject is called, and by whom (a given name, a nickname, a regional or cultural name); a fact like any other, held apart from recognition and description. A subject can have many | `Name` (proposed) | belief | label, title, alias | 02 |
| True name | The one hidden name of an instance, generated per world; can be learned and used | `TrueName` (proposed) | both | secret name, real name | 02 |
| Identity link | A fact that two subjects the character holds are the same thing ("the wolf with the torn ear is Wolvar"); told, inferred, or asserted by the player as a hypothesis | `IdentityLink` (proposed) | belief | merge, alias | 02 |
| Aspect | One facet of a subject, defined per subject type (Recognition, Behaviour, Anatomy…) | `Aspect::{Recognition, Trait, Part}` in `abhelm_sim::mind` (Behaviour, Anatomy… later) | belief | category, field | 02 |
| Depth | How far into an aspect the character knows (about 0–4) | `Depth` (proposed) | belief | level, rank (rank is a stat term) | 02 |
| Clarity | How well a fact is still held, 0–1, decaying on a forgetting curve | `Clarity` (proposed) | belief | strength, freshness | 02 |
| Stability | How resistant a fact is to fading; past a threshold it is retained | `stability` (proposed) | belief | | 02 |
| End state | Where a fact settles: retained, distorted or forgotten | `EndState::{Retained, Distorted, Forgotten}` (proposed) | belief | | 02 |
| Trace | What a forgotten fact leaves, making relearning faster | `trace` (proposed) | belief | residue | 02 |
| Evidence | How the character came by a fact: heard/read → seen → experienced | `Evidence::{Heard, Seen}` in `abhelm_sim::mind` (`Experienced` proposed) | belief | source (a source is who or what told you) | 02 |
| Source | Who or what a heard or read fact came from; its reliability is itself learned | `Source` (proposed) | belief | origin | 02 |
| Trust | How far the character relies on a fact; from evidence, source reliability, testing, contradiction, reflection | `Trust` (proposed) | belief | confidence, certainty | 02 |
| Misbelief | A fact held with trust that is false in truth | (a fact whose content differs from truth) | belief | lie, error | 02 |
| Perception gate | Learning needs perceiving why: you learn only what you can perceive | (rule) | n/a | | 02 |
| Absorption capacity | How much new learning a character can take in before mental fatigue | `absorption` (proposed) | truth | XP cap | 02 |
| Mental fatigue | Rolling cost of learning that rest relieves | `mental_fatigue` (proposed) | truth | tiredness | 02 |
| Technique | Procedural skill grown by practice (a craft, a strike) | `Technique` (proposed) | truth | skill (too broad), ability | 02, 04 |
| Proficiency | Broad competence that grows by use | `Proficiency` (proposed) | truth | level | 02 |
| Score, Rank | The stat split from Abbrew: Score grows by use; Rank is its banded tier | `Score`, `Rank` (proposed) | truth | | 02 |
| Sight, Memory, Record | The map's three layers: what is seen now, what is remembered, what is written | `MapLayer::{Sight, Memory, Record}` (proposed) | belief | fog of war | 01 |
| Journal | The character's written record: notes, maps, recipes; restores clarity when read | `Journal` (proposed) | belief | log (the game log is different), notebook | 01, 02 |
| Game log | The text log of what the character perceives happening | `GameLog` (proposed) | belief | console, event log (that is truth) | 02 |
| Descriptor | Words shown for a belief at its depth and clarity ("a huge lizard"), by class: a size comparison, a posture, a motion, a trait seen (`short`) | `Descriptor::{SizeComparison, Posture, Motion, Trait}` in `abhelm-api` | belief | label, name | 01, 04 |
| Percept | One thing the controlled character perceives, as believed: its believed tile and its recognition (identification tier, matched subject, likeness, description and facts); never named by an entity id | `Percept` in `abhelm-api` (the port's own `Aspect`, `IdentificationTier`, `Likeness`, `PerceivedElement`, `SizeComparison`, `TrustMark` and key types `SubjectId`, `TraitId`, `PartKindId` mirror perception's) | belief | handle (banned), sprite, target | 0137-3 |
| Description | What a percept is taken to be, then what is perceived about it, as data a frontend phrases: the identification (the matched held subject, none when nothing held matches) and descriptors in class order (size first); no prose, and never the official kind name unless held | `Description`, `Descriptor` in `abhelm-api`, filled by `abhelm_perception::present` | belief | caption, label, text | 0297-2 |
| Percept id | Names a percept while it is believed the same from one view to the next; minted by perception in order of believed tile then subject key, never derived from an entity id | `PerceptId` in `abhelm-api`; the identity map `PerceptIds` in `abhelm_perception::present` | belief | handle (banned), entity id, index | 0137-3 |
| Self percept | The controlled character's percept of themself, on their own tile | `Percept::is_self` | belief | player percept, avatar | 0341-3 |
| Target | What a command acts on and Inspect shows: a percept or a tile's ground | `Target::{Percept(PerceptId), Ground(TilePosition)}` in `abhelm-api` | belief | selection (the frontend's old word), handle | 0341-3 |
| Tile stack | Everything perceived on one tile: its percepts in percept id order, then its ground | `TileStack` in `abhelm-play` | belief | pile, layer | 0341-3 |
| Look cursor | The tile in sight the player is looking at; its stack holds the target | `LookCursor` in `abhelm-play` | belief | crosshair, selector | 0341-3 |
| Perceived ground | A tile's ground as the character perceives it: its recognition against held grounds (exact, a likeness, or unknown), described by its visible traits | `PerceivedGround` on `TileInSight` in `abhelm-api`; `RecognisedGround`, `recognise_ground`, `grounds_in_sight` in `abhelm_perception::recognise` (memoised per view) | belief | terrain view, ground kind (truth) | 0341-4 |
| Posture | How a body is held, as sight reports it: standing or lying | `Posture` in `abhelm_sim::body` (a component a lying body holds); `Posture` in `abhelm-api`, the descriptor class `Descriptor::Posture` | both | stance, pose | 0341-5 |
| Motion | Whether a perceived body is moving (its action is a step) or still | `Motion` in `abhelm-api`, the descriptor class `Descriptor::Motion`; `abhelm_perception::sense::Motion` on a sensed thing, read from `Sim::action_underway` | belief | movement state, animation | 0341-5 |
| Glyph | The character a frontend draws a percept or a ground as; the glyph frontend's own table from subject key (a kind, then a classification; a ground by its identification), `?` for anything else (an unheld ground in the visible mark's style); never in content | `glyphs::glyph`, `glyphs::ground_glyph` in `abhelm-glyph` | belief | icon, sprite (an engine's word) | 0137 step 9 |
| Inspect panel | The panel showing the selected percept's elements, not prose: what it is taken to be, how a likeness differs, and its description phrased as the header ("A rat the size of a dog") and each trait and part styled by its trust mark (confirmed bold, heard plain, visible green, open `?`) | `inspect` in `abhelm-glyph`; the selection is the frontend's own `Option<PerceptId>` | belief | details, tooltip | 0137 step 9 |
| Tile in sight | A tile the controlled character sees, with its perceived ground (never its ground's key, Decision 0341-4) | `TileInSight` (and the port's own `TilePosition`) in `abhelm-api` | belief | visible cell, fov tile | 0137-3 |
| Presentation | Stage 3 of perception: the tiles in sight and each recognised thing mapped onto the port's types, each percept named by its percept id | `abhelm_perception::present` (`view`) | belief | rendering, view model | 0137-3 |
| Perception inputs | What perception needs beyond the sim: the trait registry, the subjects and the sight range; the launcher builds them from content and the scenario | `Perception` in `abhelm_perception::sim_port`, the second argument of `SimPort::new` | n/a | config, settings, context | 0137-3 |
| Identification tier | How specifically a percept or ground is identified: unknown, category (a classification), kind (a held creature kind or ground, exact or as a likeness), later variant and individual | `IdentificationTier::{Unknown, Category, Kind}` in `abhelm_perception::recognise` | belief | level, rank | 01, 0137-2 |
| Recognition | Matching perceived elements against held subjects to pick a tier and subject: exact, then likeness, then category, then unknown | `recognise` and its result `Recognised` in `abhelm_perception::recognise` (stage 2 of perception; perception-internal); the port's `Recognised` in `abhelm-api`, the one shape every inspectable thing carries (Decision 0364-1) | belief | identify, classify (classification is truth's derived form) | 02, 0137-2 |
| Perceived element | A trait, a body part or the size of a thing, as a sense reveals it | `PerceivedElement::{Trait, Part, Size}` in `abhelm_perception::recognise` (a part by its kind) | belief | feature, attribute | 0137-2 |
| Likeness | A kind-tier match to a held kind that is not exact; its facts carry over keeping how they are held (Decision 0297-1), and the differing elements are shown | `Likeness` (its `differing` elements) in `abhelm_perception::recognise` | belief | approximation, guess | 0137-2 |
| Description | What the character takes a percept to be, then its perceived descriptors in class order; data a frontend phrases, never prose (Decision 0297-2) | `Description` in `abhelm-api` (proposed) | belief | summary, caption, label | 0297-2 |
| Size comparison | A perceived size shown as the nearest held kind's typical size ("about the size of a dog") | `SizeComparison` (its `nearest` held kind) in `abhelm_perception::recognise` | belief | size class | 0137-2 |
| Trust mark | How a fact shows on screen, by how it is held: confirmed, heard, visible (perceived now but not held) or open (`?`: seen but not understood, Decision 0275-5) | `TrustMark::{Confirmed, Heard, Visible, Open}` in `abhelm_perception::recognise` | belief | confidence | 0137-5, 0275-5, 0297-1 |
| Reading order | The order percepts are minted and listed in: row from the north, then column from the west, then subject key | `reading_order` in `abhelm_perception::present` | belief | sort order, list order | 0275-5 |
| Legend | The Inspect panel's title, naming each trust mark in its own style | `inspect::legend` in `abhelm-glyph` | belief | key, caption | 0275-5 |
| Distinctness | How distinctly the character senses a percept or a tile right now, 0–1; set from range (1 − distance ÷ sight range) until fog, light and acuity change it (#79); limits how much is made out (the tier shown, a tile's detail), never drawn as fading | `Distinctness` in `abhelm-api` (proposed) | belief | clarity (a fact's), confidence, opacity (a frontend's word) | 0342-6 |
| Spread | How far around its believed tile the character places a percept, as a `Length`; zero for what is seen; a frontend draws a non-zero spread as an area | `Percept::spread` in `abhelm-api` (proposed) | belief | radius, error, fuzz | 0342-3 |
| No-leak rule | Everything a frontend draws has a belief source in the perceived view; checked by two truths with one belief drawing alike | `crates/abhelm-scenario/tests/no_leak.rs` (proposed) | belief | sanitising, filtering | 0342-2 |
| Theme | A frontend's look as data: held subject and ground keys, tiers, trust marks and distinctness bands mapped to glyphs and styles; keyed by belief only | `frontends/abhelm-glyph/themes/default.json`, `theme` in `abhelm-glyph` (proposed) | belief | skin, palette, tileset (an engine frontend's part of a theme) | 0342-4 |
| Tier as form | The rule that a percept is drawn more specifically the more is made out and held: drawn as the first key in its form chain the theme has art for, else an unknown form for its scale class | a theme's per-form-key glyphs (proposed) | belief | level of detail | 0342-6, 0342-8 |
| Scale class | A thing's or element's scale as a power of 2, a person being 0: a holder's from its size (round(log2(size ÷ 1.7 m))), an element's as its holder's plus the element's scale offset | `ScaleClass` (`abhelm-traits`, proposed); `scale` on a trait or body plan in content | both | size class, LOD | 0342-7 |
| Made out | Of a perceived element: its scale class is at least the smallest class the sense resolves at the thing's distinctness (finest class + ⌊(1 − distinctness) × span⌋); recognition and description run only on what is made out | the made-out stage in `abhelm_perception::sense` (proposed) | belief | visible, resolved, detected | 0342-7 |
| Silhouette | A thing's body form as one perceived element: its body plan's sight-revealed parts, made out together; it fits classifications but names no kind | the made-out stage in `abhelm_perception::sense` (proposed) | belief | outline, shape | 0342-7 |
| Form chain | A percept's or perceived ground's forms: its identified kind, then every held classification its made-out elements fit, most specific first; empty when unknown. A frontend draws the first it has art for | `Percept::forms` in `abhelm-api` (proposed) | belief | sprite fallback, type list | 0342-8 |
| Common knowledge | The subjects every mind holds before a scenario's own knowledge (`creature`, `object`, `plant`, `quadruped`) | `content/knowledge/common.json` (proposed) | belief | defaults, innate knowledge | 0342-8 |
| Classification ladder | The order of classifications by specificity: below another when its requirements include the other's, else by more requirement entries, then key; never parent links | ranking in `abhelm_perception::recognise` (proposed) | belief | taxonomy, hierarchy | 0342-8 |
| Held fact | A fact the character holds about a subject (recognition, a trait, a part), with its evidence; seeded by a scenario for now | `HeldFact`; the `Knowledge` component in `abhelm_sim::mind`; a scenario's `knowledge` (`ScenarioFact`) | truth (of the mind) | memory, lore | 0137-5 |
| Sensed | Stage 1 of perception: the tiles in sight range and each thing on them as the senses reveal it (its tile, size, and the traits and parts a sense reveals), never an entity id; perception-internal, never crosses the port | `Sensed`, `SensedThing` in `abhelm_perception::sense` | belief | observation, scan, detection | 0137-4 |
| Sense | A way a character perceives; an open set, sight first | `Sense::Sight` in `abhelm-traits` | both | channel | 01, 0137-4 |
| Revealed by | The senses that can reveal a trait or part; none means only knowledge can supply it | `revealed_by` on `RawTrait`/`CheckedTrait` and `RawPart`/`CheckedPart` | truth | visible flag | 0137-4 |
| Sight range | How far the controlled character sees; a `Length` | `sight_range`, the argument of `abhelm_perception::sense::by_sight`, a field of `Perception`; a scenario's `character.sight_range` (metres) | truth | view distance, radius | 0137-4 |

## Body and physical model

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Body | The parts a creature owns and its size, copied from its body plan at spawn; from then on its own | `Body`, `Part` in `abhelm_sim::body`, a component; `Sim::give_body`, `Sim::body` | truth | anatomy (a field of knowledge), model, rig | 0078-3 |
| Body plan | A starting graph of parts a creature entry names (Abbrew's creature form); copied into the creature at spawn, then owned and mutable | `RawBodyPlan`, `CheckedBodyPlan`, `BodyPlanId` in `abhelm_content::body_plans`; `CheckedContent::body_plans`, `body_plan` on a creature | truth | skeleton, rig, template, creature form (in code) | 05, 0078-3 |
| Classification | A form a creature currently fits (quadruped, canine, winged), derived from its body and traits; recognised on the belief side by anatomy knowledge | `RawClassification`, `CheckedClassification`, `ClassificationId` and `fits` in `abhelm_content::classifications`; `CheckedContent::classifications` | both | form tag, type, race | 0078-3 |
| Part | A node in a body: has tissue layers and functions, connects to other parts | `RawPart`, `CheckedPart`, `PartId` in `abhelm_content::body_plans` (its key in a plan); `Part`, `PartId` in `abhelm_sim::body` (a creature's copy); tissue and functions later (#81) | truth | limb (a limb is a kind of part), bone | 05 |
| Part kind | What kind of part a part is (head, torso, leg, tail, heart); a closed set that grows with the anatomy slice | `PartKind` in `abhelm_content::body_plans` (`PartKind::key`); `PartKindId` (its key) in `abhelm_sim::body`, re-exported by `abhelm_sim::mind`, since the sim doesn't depend on content | truth | part type, slot | 0137-2 |
| Inside | The part of the same body plan a part sits within (a heart inside the torso) | `inside` on `RawPart`/`CheckedPart` | truth | parent (inheritance), container | 0137-2 |
| Tissue layer | One layer of a part (skin, muscle, bone…), with material properties | `TissueLayer` (proposed) | truth | | 05 |
| Function | What a part contributes to life or action (circulation, grip…); life fails at thresholds | `BodyFunction` (proposed) | truth | stat, ability | 05 |
| Connection | How parts link in the body graph | `Connection` (proposed) | truth | joint (a joint is one kind) | 05 |
| Wound | Damage to tissue layers of a part | `Wound` (proposed) | both | injury, hp loss | 05 |
| Condition | The perceived state of a creature's body ("limping") | `Condition` (proposed) | belief | health bar | 01, 05 |
| Contact feature | The part of an object that meets a target (edge, point, face) | `ContactFeature` (proposed) | truth | | 05 |
| Handling | How an object is held and used; "weapon" is a use, not a type | `Handling` (proposed) | truth | weapon type | 05 |
| Material | Physical properties of a substance (density, hardness…), SI units | `Material` (proposed) | truth | | 04, 05 |
| Size | A creature's typical size in content: a `Length` | `size` on `RawCreature`/`CheckedCreature`; `RawLength` as read | truth | scale, size class | 0137-2 |

## Crafting

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Pattern | Knowing the right form of an item (geometry, proportions) | `Pattern` (proposed) | belief | recipe, blueprint | 04 |
| Appraisal | Judging an item's quality | `Appraisal` (proposed) | belief | inspect | 04 |
| Auto-resolve | Resolving a craft or minigame without playing it | `auto_resolve` (proposed) | n/a | skip | 04 |

## World

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Overworld | The planet-scale map | `Overworld` (proposed) | truth | world map | 06 |
| Detail map | A local map generated on demand and persisted as diffs; a tile grid for now (Decision 0137-4) | `DetailMap` in `abhelm_sim::space`; `Sim::detail_map`; a scenario's `map` | truth | level, zone, chunk | 06 |
| Objective | A world-state goal a quest asks for | `Objective` (proposed) | truth | quest step | 06 |
| Carrier | Someone or something that holds a piece of critical knowledge; there are always two or more | `Carrier` (proposed) | truth | quest giver | 06 |
| Lead | A pointer from one carrier towards another or an objective | `Lead` (proposed) | belief | hint, clue | 06 |
| Worn path | A route that becomes a road through repeated travel | `WornPath` (proposed) | truth | | 06 |
| Landmark | A notable feature used for navigation and memory | `Landmark` (proposed) | both | point of interest | 01 |
| Tile | One cell of a detail map, at integer coordinates, with one ground kind; its size is a `Length` | `TilePosition` in `abhelm_sim::space` (an entity's truth position, a component); `Sim::place`, `Sim::position` | truth | cell, square, hex | 0137-4 |
| Ground | A content entry for what a tile is made of (grass, brush, tree, camp), listing its traits; a subject a character can hold | `RawGround`, `CheckedGround`, `GroundId` in `abhelm_content::grounds`; `CheckedContent::grounds`; the sim holds a tile's ground as `abhelm_sim::space::GroundId`; perception's `Grounds` table and `Subject::Ground` | truth | terrain type, floor | 0137-4 |
| Slay | A stub action: a living body in reach (the actor's tile or an adjacent one) gains the Dead state; anatomy replaces it | `Action::Slay`; `Command::Slay(Target)`, its target resolved inside the sim port | both | kill, attack | 0341-5 |
| Dead | A body's state once it has died: it stays where it was, stops acting and lies; sight never reports it as such | `Dead` component in `abhelm_sim::body`; `StopReason::ControlledCharacterDead` when it is the controlled character | truth | corpse (a separate entity), killed flag | 0341-5 |
| Space module | The facade that alone knows positions are tiles: positions, distances, range queries, an occupancy index | `abhelm_sim::space`; `Sim::distance`, `Sim::tiles_within`, `Sim::within` | truth | grid manager, map system | 0137-4 |

## Process

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Step issue | The GitHub issue for one spec step, a sub-issue of the spec's own issue; made by `github-sync` | `StepIssue`, `STEP_ISSUE_LABEL` (`ci/github/`) | n/a | task, ticket | spec 0003 |
| Cascade record | The one issue labelled `cascade` that a cascade coordinator keeps: its body is the cascade's state, it is blocked by each step issue it covers, and its `State` line sets its Project Status | `CASCADE`, `STATUS_BY_STATE` (`ci/github/cascade_status.py`) | n/a | cascade ticket, tracker issue | issue #125 |
| Coordinator task | Retired: the scheduled task Decision 0221-1 fired to start a fresh coordinator run. Replaced by the coordinator session (Decision 0313-1) | n/a (record line `**Coordinator task:**`, gone once spec 0313 step 1 lands) | n/a | — | Decision 0221-1 |
| Coordinator session | The session that started a cascade (or took it over at a hand-off). GitHub events on step PRs wake it through its coordinator wake; it hands off once summarised more than once. Its link is on the cascade record | n/a (record line `**Coordinator session:**`) | n/a | coordinator task, watcher, daemon | Decisions 0313-1, 0410-1 |
| Cascade plan | Every step of a cascade in run order, with its base and what it waits on, written on the cascade record when the cascade starts | n/a (*proposed* record section `**Plan:**`) | n/a | schedule, queue | Decision 0313-2 |
| Deviation | A step report's statement that the step went other than its spec and plan expected: blocked, failed, or steered by context someone gave in the step session. `none` means the report takes the fast path | n/a (*proposed* report line `Deviation:`) | n/a | drift, exception | Decision 0313-2 |
| Fast path | A coordinator run for a report with `Deviation: none`: tick the step off and start the planned steps whose waits are met, reading only the record | n/a | n/a | shortcut | Decision 0313-2 |
| Ready report | A cascade step's comment on the record, posted just before its PR is marked ready: outcome, PR, paths touched outside, and its `Deviation:` | n/a (*proposed* comment `Step <id>: ready …`) | n/a | final report, step done | Decision 0410-1 |
| Merge report | The record comment the `cascade-report` workflow posts when a step PR closes: merged or closed unmerged | n/a (*proposed* `ci/github/cascade_report.py`) | n/a | completion report | Decision 0410-1 |
| Reconcile | A coordinator run's first act: read each Running step with no report from facts (a merged PR, a ready PR, an ended session), so a lost report costs at most one wake | n/a | n/a | sweep, fallback check | Decision 0410-1 |
| Coordinator wake | The carrier by which GitHub's PR ready and closed events wake the coordinator session: the cascade inbox PR, which spec 0410's spike picked over a GitHub-event task; on the record as `**Wake:**` | n/a (record line `**Wake:**`) | n/a | ping, poll, heartbeat | Decision 0410-2 |
| Cascade inbox PR | A draft PR per cascade, never merged, that the coordinator subscribes to so that workflow comments on it wake it; the coordinator wake the spike picked | n/a | n/a | record PR | Decision 0410-2 |
| Restack | Bringing a stack of PR branches up to date by merging each base into the branch above it, bottom first; never a rebase | n/a | n/a | rebase, restack by force-push | Decision 0221-3 |
| Sync marker | The hidden line `<!-- github-sync: step NNNN-<id> -->` by which `github-sync` knows its own issues | `MARKER` (`ci/github/`) | n/a | tag | spec 0003 |
| Filing | The labels and milestone a PR carries: inherited from the issues it closes, its type from its title, its areas from its paths (Decision 0071-1) | `Filing`, `filing`, `pr_filing.py` (`ci/github/`) | n/a | PR metadata, tagging | 0071-1 |
| Playtest issue | The one issue labelled `playtest` that opens when a spec's milestone closes, carrying its showcase scenario, a link to its slice build, the run lines and the prompts (Decision 0344-2) | `playtest_issue`, `playtest_marker` (`ci/github/milestones.py`) | n/a | review ticket, QA issue | 0076-1, 0344-2 |
| Gate 1 metrics | The mechanical trend for one run: tests, line coverage per crate, clippy warnings, files over the size limit (Decision 0002-9) | `Metrics`, `metrics` (`xtask/src/metrics.rs`) | n/a | stats, progress log | spec 0003 |
| Binary store | The `binary-store` pre-release holding built `abhelm-headless` and `abhelm-glyph`, one zip per store key | `store.sh` (`ci/binaries/`), `binary-store.yml` | n/a | cache, artifact store | 0075-1 |
| Store key | A built binary's identity: a hash of the git ids of every build input, plus toolchain, profile and target | `store_key.sh` (`ci/binaries/`) | n/a | cache key, hash | 0075-1 |
| Build input | A path whose content a built binary depends on (`crates/`, `frontends/`, `xtask/`, `Cargo.toml`, `Cargo.lock`, `.cargo/`, `rust-toolchain.toml`); every build flag lives in one (Decision 0075-1) | `BUILD_INPUTS` (`store_key.sh`), `check_build_inputs.py` (`ci/binaries/`) | n/a | source, dependency | 0075-1 |
| Playable package | A zip the owner downloads and runs with no toolchain: every frontend binary from the binary store for one target, plus `content/`, `scenarios/`, a build stamp and a README of run lines | `abhelm-<version>-<target>.zip`, `package()` in `package.py` (`ci/builds/`) | n/a | release build, bundle, artifact | 0344-1 |
| Build stamp | A playable package's `build.json`: the build version, the commit, store key, target and the PR or spec it was made for | `build.json`, `BuildStamp` (proposed) | n/a | version file, manifest | 0344-1 |
| Build version | A package's semantic version: the release's `X.Y.Z`, or `<next>-dev+<short sha>` between releases, the next version computed from the commits since the last `v*` tag | `next_version`, `build_version` in `ci/release/version.py` (proposed) | n/a | build number, revision | 0344-4 |
| Slice build | The lasting pre-release `build-spec-NNNN` holding a spec's playable packages, made from `main` when its milestone closes | `build-spec-NNNN` (`ci/github/milestones.py`) | n/a | release, snapshot | 0344-2 |
| Content root | The `content/` folder a frontend loads: the one beside its executable, else the working directory's | `content_root` (`abhelm-scenario`) | n/a | data dir, assets path | 0344-1 |
| Store prune | The daily deletion of binary store keys that no retention rule keeps: a release's forever, `main`'s last 20 input trees, others for 14 days, then the oldest past 1 GB | `prune.py`, `plan` (`ci/binaries/`), `binary-store-prune.yml` | n/a | cleanup, eviction, GC | 0075-1 |
| Showcase capture | A scenario played through the glyph renderer into screens, then a clip and four stills for the PR and the site (spec 0003 step 7) | `abhelm-glyph capture <scenario> <out>`, `capture` (`frontends/abhelm-glyph/src/capture.rs`), `capture.json` | n/a | recording, demo video | spec 0003 |
| Mock still | An SVG drawn from a perceived-view fixture in one candidate look, for judging a look before an engine is picked; one per look, never from truth (spec 0342 step 1) | `cargo xtask mock-stills [fixture] [out]`, `mock_stills` (`xtask/src/mock_stills.rs`), `docs/design/mocks/0342/<look>.svg` | belief | mock-up, render, screenshot | 0342-3 |
| Candidate look | One way of drawing the same belief, judged from mock stills: `glyph` (terminal glyphs), `flat` (flat tiles and plain shapes), `soft` (rounded tiles, blur as distinctness falls), `detail` (the picked one, Decision 0342-5: soft tiles, glyph figures, nothing faded, distance limits the form) | `Look` in `xtask/src/mock_stills.rs` | n/a | style, skin, theme (a chosen look made data) | 0342-3 |
| Screen | What the glyph frontend draws for one advance, as cells: a status line, the map beside the list of percepts, and the inspect panel; a capture rasterises one every 33 ticks into `screen<NNNNNNNN>.ppm`, then one inspect screen per percept (`inspect<NN>.ppm`) | `screen::render`, `screen::render_at`, `screen::draw`, `SCREEN_SIZE`, `TICKS_PER_SCREEN` | belief | frame (frame is avoided: it reads as a tick) | spec 0003 |
| Capture moment | A screen a showcase still is cut at: `first`, `key` (the first screen on or after the script's last command), `midpoint`, `last`, then `inspect<NN>` for each inspect screen (one per percept, from 00); a clock moment whose screen digest equals the previous one's has no still, and an inspect still is named after its one behaviour (`likened`), or `screenshot<NN>` when it shows several | `moments` in `capture.json`; the `inspect<NN>` ones from its `inspect_screens` | n/a | keyframe, highlight | spec 0003, spec 0137 |
| Behaviour | Something a spec adds that its showcase should show, declared in the spec's `json behaviours` block with an id, a caption (`shows`) and a check; named elsewhere as `NNNN/id` | *proposed:* `behaviours` (`ci/showcase/behaviours.py`); `shows` in a scenario | n/a | feature, demo point | 0275-1 |
| Behaviour check | A behaviour's test as data: at a capture moment, select recorded records and match expected fields as a subset; advisory, giving shown, not shown or unknown | *proposed:* `check` (`moment`, `select`, `expect`) | belief | assertion, probe | 0275-1 |
| Truth sidecar | What each percept of a capture is in truth, written beside it for review and debugging only, behind the `showcase-truth` feature; never in a frontend | `truth.json` (`ci/showcase/capture.sh`); `SimPort::truth_of` and `Truth` in `abhelm_perception::truth`; `truth` and the `abhelm-truth` command in `abhelm-scenario`; `cargo xtask truth-feature` | truth | debug view, answer key | 0275-3 |
| Milestone capture | A capture shown by default on the Showcase tab: the first or latest to show a behaviour, or on the owner's list; the rest are folded | *proposed:* `shown`, `folded` (`ci/showcase/manifest.py`), `ci/showcase/milestones.json` | n/a | highlight, featured | 0275-4 |
| Slice review | The owner's walk of a finished slice against its spec, behaviours and truth, recorded in `docs/reviews/`, its findings captured and triaged in the same session | `/review-slice`, `docs/reviews/NNNN-slug.md` | n/a | retro, postmortem, QA pass | 0278-1 |
| Showcase category | Where a PR's captures appear on the Showcase tab: its spec milestone; areas and type are filters | `milestone`, `areas`, `type` in the showcase record (`ci/showcase/manifest.py`) | n/a | tag, group | 0075-2 |
| Showcase record | A PR's captures and its fields (title, state, showcase category), `pr-<N>.json` on the `showcase-index` pre-release; `manifest.json` merges them all, newest first | `new_record`, `add_capture`, `close`, `merge` (`ci/showcase/manifest.py`) | n/a | entry, history | spec 0003 |
| Site | The GitHub Pages site: a static shell whose tabs (Showcase, Playtests, Metrics, Devlog) are folders, built in CI from data never committed | `tools/site/`, `build`, `site-pages.yml` | n/a | website, dashboard, portal | spec 0003 |
| Site tab | One section of the site, a folder with its own `index.html` | `showcase_tab`, `playtests_tab`, `metrics_tab`, `devlog_tab`, `TABS` (`tools/site/`) | n/a | view, panel | spec 0003 |
| Showcase filter | A Showcase tab page showing only the PRs with one area label, type or state | `filter_pages` (`tools/site/showcase_tab.py`), `showcase/<area\|type\|state>/<value>/` | n/a | facet, query | 0075-2 |
| Agent playtester | An agent that plays a slice's scenarios headless through the command and perception API, recording each run as a playtest script with its playtest report | n/a (not built yet) | n/a | bot, AI tester | workflow, spec 0003 |
| Playtest script | One run of the agent playtester, recorded as a scenario (seed, actors, command script) so it replays exactly | `playtests/<name>.json` | n/a | recording, demo, replay file | spec 0003 |
| Playtest report | What the agent playtester learned in a run and where it got stuck, beside its script | `playtests/<name>.md`, `report` in the playtest record | n/a | notes, log, summary | spec 0003 |
| Playtest record | The last replay of every playtest script, each a showcase capture with its report, `playtests.json` on the `playtests` pre-release; the Playtests tab reads it | `record`, `removed` (`ci/showcase/playtest_record.py`), `playtest-capture.yml` | n/a | playtest manifest, history | spec 0003 |
| Metrics history | The Gate 1 metrics of every push to `main` still kept (90 days), one `gate1-metrics` artifact each, shown on the Metrics tab | `read_metrics_history`, `fetch_metrics.sh` (`tools/site/`) | n/a | trend log, stats | spec 0003 |
| Game change | A PR whose diff touches what a capture plays (`crates/`, `frontends/`, `content/`, `scenarios/`, `Cargo.toml`, `Cargo.lock`; `.md` excepted); only it is captured | `is_game_change` (`ci/showcase/is_game_change.py`) | n/a | code change, functional PR | spec 0003 |
| Baseline | The Gate 1 metrics of the latest push to `main`, kept as the `gate1-metrics` artifact, that a PR is compared with | `baseline` | n/a | reference, previous | spec 0003 |
| Regression | A Gate 1 metric worse than the baseline: a removed test, lower coverage, more warnings or long files | `Standing::Regressed` | n/a | drop, decline | spec 0003 |
| Drop reason | The PR body line `Metrics drop: <reason>` that lets a regression pass | `DROP_REASON` | n/a | waiver, excuse | spec 0003 |
| Line coverage | Lines run by the tests out of the lines that can run, from lcov | `LineCoverage` | n/a | code coverage percentage | spec 0003 |
| Missed mutant | A change `cargo-mutants` made to the code that no test noticed: a test runs that code without asserting on its result | `missed_mutants`, `MISSED` (`ci/mutants/`) | n/a | surviving mutant, escaped mutant | spec 0003 |
| Sticky comment | The one PR comment a check keeps and edits in place, known by its hidden marker line (e.g. `<!-- mutants -->`, `<!-- gate1-metrics -->`) | `MARKER` (`ci/mutants/`, `xtask/src/metrics.rs`) | n/a | bot comment, status comment | spec 0003 |
| Advisory | A RustSec security advisory against a crate version in `Cargo.lock`; `cargo-deny` fails on one, and the daily advisory check keeps one `security` issue for them | `Finding`, `findings`, `advisory_id` (`ci/security/`) | n/a | vulnerability report, CVE (for the advisory itself) | `ci/security/README.md` |
| Verdict label | The one label the Claude review in CI leaves on a PR, `ai-review:approve` or `ai-review:changes`, from its review's last `Verdict:` line | `VERDICT_LABELS`, `verdict_labels` (`ci/review/`) | n/a | review status, AI label | spec 0003 |
| Nit | A small review finding about the change's own code or docs; left open at merge it becomes a follow-up issue labelled `tech-debt` (Decision 0057-1) | `NIT` (`ci/followups/`) | n/a | minor, tech debt (that is the label, not the finding) | 0057-1 |
| Doubt | A concern raised while a step is built about later work or an assumption later work must keep, such as a rubric-judge `doubts` entry; at merge it becomes a follow-up issue labelled `doubt` (Decision 0057-1) | `DOUBT`, `doubts` (`ci/followups/`) | n/a | concern, caveat, risk note | 0057-1 |
| Follow-up issue | The issue the merge-time job raises for one open nit or doubt: a sub-issue of the PR's triggering issue, with exactly one type label (Decision 0057-1) | `FollowUpIssue`, `plan_follow_ups` (`ci/followups/`) | n/a | debt ticket, todo issue | 0057-1 |
| Nit close | Closing a nit follow-up issue as `not planned` after the owner confirmed it in `/triage`: the one issue close an agent makes, through `close_nits.py`, which refuses any issue the merge-time job did not file as a nit (Decision 0266-1) | `close_nits.py`, `eligible` *proposed* (`ci/followups/`) | n/a | auto-close, cleanup, sweep | 0266-1 |
| Triggering issue | The issue a PR closes first (`Closes #N`), which the PR's follow-up issues are sub-issues of (Decision 0057-1) | `triggering_issue` (`ci/followups/`) | n/a | parent ticket, source issue | 0057-1 |
| Follow-up marker | The hidden line `<!-- review-followup: pr <P> <nit\|doubt> <item> -->` by which the merge-time job knows a follow-up issue it already filed (Decision 0057-1) | `MARKER`, `follow_up_marker` (`ci/followups/`) | n/a | tag, dedupe key | 0057-1 |
| Merge-time job | The workflow that, when a PR merges, files each review finding still open as a follow-up issue; a rerun files nothing twice (Decision 0057-1) | `run.py`, `review-followups.yml` (`ci/followups/`, `.github/workflows/`) | n/a | nightly sweep, cleanup bot | 0057-1 |
| Review finding | One item a review raised on a PR: a step-review table row, a Claude review `### Findings` bullet, an unresolved review thread or a rubric-judge doubt; it is a nit or a doubt (Decision 0057-2) | `Finding`, `parse_findings` (`ci/followups/`) | n/a | comment, issue (for the finding itself) | 0057-2 |
| Finding id | A review finding's id, taken from its place in its review: `S<round>.<n>` (step review), `C<n>` (Claude review), `D<n>` (rubric-judge doubt) (Decision 0057-2) | `finding_id` (`ci/followups/`) | n/a | finding number, ref | 0057-2 |
| Reply table | The implementing session's `### Replies` PR comment, `\| Id \| Response \|`, whose Response starts `Fixed` (best as `Fixed in <sha>`), `Kept:`, `Recorded in` or `Later:` (Decision 0222-1) | `REPLIES_HEADING`, `Reply` (`ci/followups/`) | n/a | answers, response comment | 0222-1 |
| Reply tie | Replies to one finding id posted at the same time that say different things; the later-posted one (higher comment id) is accepted, and the run shows both (spec 0057 step 2) | `ReplyTie`, `reply_ties` (`ci/followups/`) | n/a | conflict, race | 0057-2 |
| Open finding | A review finding with no closing reply when its PR merges (no reply, `Later:`, or unreadable); it becomes a follow-up issue (Decision 0057-2) | `open_findings` (`ci/followups/`) | n/a | unresolved nit, leftover | 0057-2 |

## Content

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Content entry | One authored record in a content section (a creature, a trait); has an entry id and an entry key. Not a live sim entity | `*Entry`, `Raw*`/`Checked*` types (proposed) | n/a | entity (a live sim thing), record, definition, item (a game thing) | 0088-1 |
| Entry id | A content entry's identity: a random v4 UUID minted once by `cargo xtask content new` and stored as `"id"`; every reference is written as one | `EntryId`, `*Id` wrapping `Uuid` (proposed), `"id"` | n/a | guid, handle, entity id (a live entity) | 0088-1 |
| Entry key | A content entry's readable name (`grey_wolf`), its map key in its section; unique within its namespace | `EntryKey` (proposed) | n/a | id, slug, name (display) | 0088-1 |
| Namespace | The name of a package (`base`); prefixes its entry keys | `Namespace` (proposed), `"namespace"` | n/a | prefix, scope, mod id | 0088-2 |
| Namespaced key | `namespace:entry key` (`base:grey_wolf`); derived, never written in an entry; used in errors, `explain`, `content id` and locale files | `NamespacedKey` (proposed) | n/a | full id, qualified id | 0088-1 |
| Package | A folder of content under `content/<namespace>/` with a manifest; `base` ships the game, mods are packages | `Package` (proposed), `content/<ns>/` | n/a | mod (a package not shipped with the game), plugin, bundle, pack | 0088-2 |
| Package manifest | A package's `package.json`: `namespace`, `version`, `depends_on`; load order is derived from it | `PackageManifest` (proposed) | n/a | load order list, mod info | 0088-2 |
| Override | A package's whole replacement of a dependency's entry, written in its `overrides` section by entry id; keeps the target's entry id and key | `overrides` section, `Override` (proposed) | n/a | patch, shadow, replace (as nouns) | 0088-2 |
| Shadowed definition | A definition of an entry that an override replaced; listed by `explain` | (in `Provenance`, proposed) | n/a | hidden, overwritten | 0088-2 |
| Display name | An entry's truth-side name in a locale file (`base:grey_wolf.name`); never what a character perceives a thing as | `DisplayNames` (proposed), `content/<ns>/locale/<lang>.json` | truth | label, title; perceived name (belief, #79) | 0088-3 |
| Content file | One JSON file under `content/`: a section per kind of entry, each mapping ids to entries | `ContentFile` | n/a | asset, data file | 0004-7 |
| Raw content | Content as deserialised, before references are resolved and fields checked | `RawContent`, `RawCreature` (`raw`) | n/a | unparsed data | 0004-7 |
| Sourced entry | A content entry together with the file it is defined in | `Sourced<T>` | n/a | located, tagged | 0004-7 |
| Content error | One load error with its file and JSON path; a load collects them all | `ContentError`, `ContentErrorKind`, `ContentErrors` | n/a | validation failure | 0004-7 |
| JSON path | Where in a content file something is, as `$.creatures.grey_wolf.wind_up` | `JsonPath` | n/a | pointer, location | 0004-7 |
| Dangling reference | A reference to an entry id that doesn't exist; a load error | `ContentErrorKind::DanglingReference` | n/a | broken link | 0004-7 |
| Creature | A content entry for a kind of living thing (`grey_wolf`), keyed by id in `creatures` | `RawCreature`, `CheckedCreature`, `CreatureId` | truth | monster, mob, unit | 0004-7 |
| Reference | A content entry naming another entry by id (a trait, later a body plan); content composes by reference and inherits nothing | `*Id` types (proposed) | n/a | template, parent, inheritance, prototype | 0078-1 |
| Provenance | Where a checked value came from: its file and JSON path, or the trait that conferred it | `Provenance` (proposed), `cargo xtask content explain` | n/a | origin, lineage, source map | 0078-1 |
| Trait | A data-defined quality with a level (fiendish, fire affinity 2); may confer other traits and modifiers | `RawTrait`, `CheckedTrait`, `TraitId`, `TraitLevel` (the last three in `abhelm-traits`), `traits` section | truth | perk, feat, tag | 0004-7, 0044-1 |
| Confers | What a trait grants when held: other traits with levels, and modifiers | `confers`, a `TraitSet` (traits only so far; modifiers wait for #67) | truth | grants, implies | 0004-7 |
| Trait level | How strongly a trait is held (`fire_affinity 2`); where a trait arrives twice, the higher wins | `TraitLevel` | truth | rank, tier (rank is a stat term) | 0004-7 |
| Trait registry | Every checked trait by id; built by a load, so its conferrals resolve and are acyclic | `TraitRegistry` in `abhelm-traits` (`new`, `get`, `expand`; `CheckedContent::traits`) | truth | trait table, catalogue | 0004-7, 0044-1 |
| Trait conferral cycle | A chain of conferrals that leads back to its start; a load error | `ContentErrorKind::TraitCycle` | n/a | loop | 0004-7 |
| Listed traits | The traits a holder's entry names, with levels; kept as authored, and expanded at spawn and on every gain or loss | `traits` field (`RawCreature::traits`, `CheckedCreature::traits`) | truth | base traits, innate traits | 0078-2 |
| Expanded traits | The closure of a holder's listed traits through the registry, each traced to listed or conferred-by | `TraitRegistry::expand` (levels now; the listed/conferred-by trace comes with `explain`) | truth | effective traits, all traits | 0078-2 |
| Held traits | The traits an entity holds: its listed set and their expansion, cached and re-expanded only on a gain or loss | `Traits` component (`listed`, `expanded`, `expand`) in `abhelm_sim::traits`; `Sim::spawn`, `Sim::traits` | truth | trait cache, effective traits | 0044-1 |
| Holder | Whatever holds a trait: a creature, one of its parts, or an item | `TraitHolder` (proposed) | truth | owner, bearer, carrier | 0078-2 |
| Checked content | Content after references are resolved and checked; the only form the sim receives | `CheckedContent`, `Checked*` types | truth | validated data | 0004-7 |
| Content schema | The JSON Schema of a content file: the valid authored shape, generated from the annotated raw content types | `schema/content-file.schema.json`, `schema::content_file_schema`, `cargo xtask schema` | n/a | | 0004-7, 0105-1 |
| Package schema | The JSON Schema of a package manifest (`package.json`) | `schema/package.schema.json` (proposed) | n/a | | 0105-3 |
| Locale schema | The JSON Schema of a locale file (`locale/<lang>.json`) | `schema/locale.schema.json` (proposed) | n/a | | 0105-3 |
| Schema agreement | The check that a schema and the loader give the same verdict on every fixture, and on every field removed or set to null | `xtask/tests/schema.rs` | n/a | raw schema test | 0105-1 |

## Units (Decision 0009-2)

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Quantity types | SI quantities as `f64` newtypes in `abhelm-quantities`; the set grows by first use (Decision 0004-4) | crate `abhelm-quantities`; e.g. `Metres`, `Kilograms`, `Newtons` (proposed) | n/a | `f32` with a unit suffix (`depth_m`) | 05, 0009-2, 0004-4 |
| Seconds | Game-time duration as authored in content; converted to `Ticks` at load | `Seconds`, `RawSeconds` (as read from content), `Ticks::try_from_seconds` | n/a | `secs`, `duration_s` | 0004-3 |
| Length | A distance, in metres: a creature's size, a sight range, a tile's side | `Length`, `RawLength` (as read from content) | n/a | `metres`, `size_m`, distance (as a type name) | 0137-2 |
| Zero duration | An authored duration of zero seconds; a load error, since every duration is above zero | `ContentErrorKind::ZeroDuration` | n/a | | 0105-1 |
| Tick conversion error | Why a duration in seconds can't become ticks: shorter than a tick, too long, or not a duration | `TickConversionError` | n/a | rounding error | 0004-3 |

## Project process

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Devlog entry | A short prose record (300 to 600 words) of design thinking, lessons and visible progress, for the owner's record and talks; drafted with the owner in a devlog interview | `devlog/YYYY-MM-DD-slug.md` | n/a | blog post, report, log | 0192-1 |
| Devlog interview | How `/devlog` drafts an entry with the owner: candidate topics, two to four questions, then a near-final entry | `.claude/skills/devlog/SKILL.md` | n/a | survey, questionnaire | 0192-2 |
| Devlog briefing | The material gathered since the newest entry, grouped by kind, from which the interview proposes topics | `briefing` (`devlog_entry.py`) | n/a | skeleton, report | spec 0192 |
| Material progress | Since the newest entry: a merged PR that changed the game, a Decision added, or a spec milestone closed | `material_progress`, `material_progress.py` | n/a | activity, changes | 0192-3 |
| Devlog nudge | The nightly push notification, sent when material progress has landed; it drafts nothing | the owner's scheduled task | n/a | reminder, alert | 0192-3 |
| Devlog source | Something a devlog entry cites, gathered since the last entry (merged PRs, Decisions, showcase captures, event-log stories) | `Source`, `MergedPullsSource`, `DecisionsSource` | n/a | feed, provider | spec 0003 |
| Citation | One linked item a source contributes to a devlog entry | `Citation` | n/a | reference, entry (an entry is the whole file) | spec 0003 |
| Changelog | `CHANGELOG.md`, generated by git-cliff from Conventional Commits when a release is cut | `cliff.toml` | n/a | release notes (hand-written) | 0002-8 |

## Banned names (Decision 0009-1)
`util`, `utils`, `helper`, `helpers`, `common`, `manager`, `data`, `info`, `process`,
`handle`, `base`, `stuff`, `misc`, `foo`, `bar`, `baz`. A narrowly scoped method (e.g.
`process` on a type whose name says what it processes, never called by that short name
from outside) is the only exception. Mark it on the line above the item with
`// glossary-exception: <reason>`; clippy checks bindings and `cargo xtask banned-names`
checks items and file names.
