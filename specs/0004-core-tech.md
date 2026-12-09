---
spec_type: code
issue: 4
status: ready
---

# Spec 0004: Core tech

## Pre-mortem
- **Regret in a month:** all four risks the owner named.
  - Storage leaking into rules, so changing or removing a library means a refactor.
  - The tick baked into content, so changing it means re-tuning everything.
  - A content format that is painful to author, or gives useless errors.
  - Nondeterminism slipping in through a library's iteration order, threads or `HashMap`.
- **Riskiest assumption:** that ECS iteration order can be kept from deciding outcomes.
- **Cheapest test:** step 1. It builds the storage facade and gather/apply resolution with a
  toy rule. A property test spawns the same entities in forward and reversed order, and on
  1 and N threads, and asserts the outcomes agree. It goes red if storage order or thread
  scheduling leaks into an outcome.

## Context
Design round 1 (issue #4), deferred to here by Decision 0002-14. Builds on
`docs/design/03-time-and-turns.md`, `docs/design/08-architecture-implications.md` and
`docs/process/sim-rules.md`. The options and the limits each accepts are in
`docs/design/09-sim-storage-and-content.md`. Spec 0003 step 6 (the headless runner) needs
steps 1–7.

Simulation granularity (LOD tiers, what is an entity, budgets) is left to #18.

## Decisions
Decisions 0004-1 to 0004-8 (`docs/decisions/INDEX.md`):
- 0004-1: storage is hecs behind the `abhelm-storage` facade
- 0004-2: parallel gather, ordered apply
- 0004-3: a 1 ms tick, content in seconds
- 0004-4: `f64` quantity newtypes
- 0004-5: the entry contract
- 0004-6: keyed draws
- 0004-7: JSON content with a schema, templates and traits (templates superseded by
  0078-1: content composes by reference; spec 0078)
- 0004-8: event log, snapshots and digest

## Qualitative answers
- **General rule:** every step adds a mechanism, not a case. Traits, references and stop
  conditions are rules over every entry of their kind. There are no special cases.
- **Order independence:**
  - `EntityId` has no `Ord`.
  - Rules gather from one state, then apply by rule and keyed draw.
  - Trait expansion and reference resolution don't depend on file or list order.
  - Steps 1 and 11 test this with the swapped-order and thread-count trials.
- **Bounded work:**
  - The scheduler does O(log n) per event.
  - The gather phase visits only the actors ready at the current tick.
  - Continuous effects are lazy (Decision 0004-3), never visited per tick.
  - Content checks are linear in the content, with trait expansion bounded by cycle
    rejection.
- **Truth/belief:** everything here is truth-side and lives in `abhelm-storage`,
  `abhelm-sim` and `abhelm-content`. The port types (`Command`, `StopCondition`,
  `Advance`) are defined in `abhelm-api`, which depends on no truth crate; perception
  adapts them to the sim's own (Decision 0039-1). `advance` returns perceived output, never
  `World`.

## Steps

### Step 1: Storage facade and gather/apply resolution
**Needs:** spec 0003 steps 1 and 2
**Touches:** `Cargo.toml`, `crates/abhelm-storage/`, `crates/abhelm-sim/src/resolution/`, `crates/abhelm-sim/tests/order_independence.rs`, `xtask/src/arch_check.rs` (allow-list rows only)
**Pattern:**
- *Ports and adapters:* `abhelm-storage` is the port and hecs the adapter, so rules never
  name the library and swapping it rewrites one crate.
- *Two-phase update (gather, then apply):* pure parallel gather with an ordered collect,
  then serial apply. It makes thread count and creation order irrelevant.
- Alternatives considered: bevy_ecs with its scheduler (couples rules to the framework);
  sequential mutation (visiting order decides outcomes). Decisions 0004-1 and 0004-2.

**Priority:** P0
**Commit type:** feat

`abhelm-storage` exports:
- `World`, with `spawn`, `despawn`, `insert`, `remove`, `get` and `each::<T>()`
- `EntityId`, with no `Ord` or `PartialOrd`
- a `Component` bound

No hecs type is public. `abhelm-sim::resolution` runs a gather closure over a read-only
`World` with rayon, collects the `Intent`s in index order, and hands them to an apply
closure. The arch-check allow-list gains `abhelm-sim → abhelm-storage` and allows `hecs`
only under `abhelm-storage`.

Scenarios:
- Given the same entities spawned in forward and reversed order, when a toy rule (each entity
  moves towards the mean position of its neighbours) resolves one batch, then the multiset
  of outcomes is equal (a proptest over entity sets).
- Given the same batch resolved on 1 thread and on 4 threads, then the outcomes are equal.
- Given an entity gains then loses a component, when `get` is called for that component,
  then it returns `None` and the entity's other components are intact.
- Given a fixture where `abhelm-sim` depends on `hecs`, when arch-check runs, then it fails and
  names the edge.

Done when: `crates/abhelm-sim/tests/order_independence.rs` and the storage unit tests go red
to green.

### Step 2: Quantity types and tick conversion
**Needs:** spec 0003 step 1
**Touches:** `Cargo.toml`, `crates/abhelm-quantities/`
**Pattern:** *Value objects (newtypes)* with conversion at a single boundary. Units are
checked by the compiler, and the tick length is one constant. Alternatives considered:
`uom` (heavy); content authored in ticks (re-tune on change). Decisions 0004-3, 0004-4 and
0009-2.
**Priority:** P0
**Commit type:** feat

A new crate `abhelm-quantities` holds:
- `Tick` (an instant) and `Ticks` (a span), both `u64`, with `TICK_LENGTH` = 1 ms
- `Seconds` (`f64`)
- `Ticks::try_from_seconds`

Add other quantities on first use. It is shared by `abhelm-content`, `abhelm-sim` and
`abhelm-api`.

Scenarios:
- Given `Seconds(1.5)`, when converted, then the result is `Ticks(1500)`.
- Given `Seconds(0.0002)`, when converted, then it is an error naming the tick length (never
  `Ticks(0)`).
- Given `Seconds(0.0)`, then the result is `Ticks(0)` (an instant is valid).
- Given a `Tick` plus `Ticks`, then the result is a `Tick`, and `Tick - Tick` is `Ticks`
  (proptest: the round trip holds).

Done when: `crates/abhelm-quantities/tests/tick_conversion.rs` goes red to green.

### Step 3: Keyed random draws
**Needs:** spec 0003 step 1
**Touches:** `crates/abhelm-sim/src/random/`, `crates/abhelm-sim/tests/keyed_draws.rs`
**Pattern:** *Counter-based (stateless) random generation:* a draw is a pure hash of
`(seed, stream, tick, salt)`, so it is independent of draw order and thread. Alternatives
considered: a stateful ChaCha8 generator per system (order-dependent). Decision 0004-6.
**Priority:** P0
**Commit type:** feat

`RngStream` is a named label. `draw(seed, stream, tick, salt)` returns a `u64`, with
`draw_unit` in [0, 1) and `draw_range`. The mixing function is pinned by a known-answer
test.

Scenarios:
- Given the same key, when drawn twice or from two threads, then the values are equal.
- Given keys differing only in stream, then the values differ (proptest over many keys: no
  collisions beyond chance).
- Given a known key, then the value equals the pinned constant (changing the hash fails this
  test).
- Given 100 000 draws of `draw_unit`, then the mean is within 0.01 of 0.5.

Done when: `crates/abhelm-sim/tests/keyed_draws.rs` goes red to green.

### Step 4: Scheduler with simultaneous batches
**Needs:** steps 1, 2
**Touches:** `crates/abhelm-sim/src/scheduler/`, `crates/abhelm-sim/tests/scheduler.rs`
**Pattern:** *Discrete-event simulation with a priority queue* keyed by the next ready
`Tick`. All actors ready at one tick pop as a single batch for gather/apply. Alternatives
considered: fixed-step ticking of every actor (unbounded idle work); ordering ties by id
(forbidden). `docs/design/03`, Decision 0004-2.
**Priority:** P0
**Commit type:** feat

`Scheduler` holds `(Tick, EntityId)` entries, keyed by tick only. `next_batch()` returns
every entity ready at the earliest tick, as an unordered set, and the current tick jumps
there. `schedule(entity, Ticks)` re-queues. Removing a despawned entity is lazy (skipped on
pop).

Scenarios:
- Given actors ready at ticks 5, 5 and 9, when `next_batch` is called, then it returns the
  two at tick 5 together and the clock reads 5.
- Given an empty gap of 10⁹ ticks, when advancing, then the work is one pop (no per-tick
  loop).
- Given the same entries inserted in reversed order, then the batches are equal as sets.
- Given a despawned entity still queued, then it never appears in a batch.

Done when: `crates/abhelm-sim/tests/scheduler.rs` goes red to green.

### Step 5: Event log
**Needs:** steps 1, 2
**Touches:** `crates/abhelm-sim/src/event_log/`, `crates/abhelm-sim/tests/event_log.rs`
**Pattern:** *Append-only event log* written by the apply phase. The same records drive
"work follows change" queues. Alternatives considered: untyped key-value records (no
compiler help); a log per system (no single history). Decision 0004-8.
**Priority:** P0
**Commit type:** feat

`EventLog` holds `LoggedEvent { tick, event: WorldEvent }`. `WorldEvent` starts with
`Spawned`, `Despawned` and `ActionResolved`. It has append and read (by tick range), and no
mutation or removal.

Scenarios:
- Given events appended at ticks 3 and 7, when read from tick 4, then only the tick-7 event
  is returned.
- Given an apply phase that resolves a batch of two intents, then both events are logged at
  the batch's tick, in apply order.
- Given the log type, then no public method removes or edits an entry (compile-time:
  `trybuild` fails on such a call).

Done when: `crates/abhelm-sim/tests/event_log.rs` goes red to green.

### Step 6: The sim entry contract
**Needs:** steps 3, 4, 5
**Touches:** `crates/abhelm-sim/src/sim.rs`, `crates/abhelm-sim/src/action/`, `crates/abhelm-api/src/`, `crates/abhelm-sim/tests/advance.rs`
**Pattern:** *Expected command pattern plus a step function*
(`(state, commands) → state`, with the seed in the state). Frontends express clock modes
as stop conditions. Alternatives considered: pure clone-and-return (clones the world each
step); the seed passed on every call (a snapshot can't resume). Decision 0004-5.
**Priority:** P0
**Commit type:** feat

`Sim::new(seed, …)` stores the seed. `Sim::advance(&mut self, commands, until:
StopCondition)` runs scheduler batches through gather/apply until the condition holds, and
returns an `Advance` (the reason it stopped, plus perceived output, empty for now). Stop
conditions: `NeedsDecision`, `TicksElapsed(Ticks)` and `UntilTick(Tick)`. A minimal
`Action` with a duration (`Wait`) gives actors something to schedule. Placeholder: until
speed derivation (`docs/design/03`) lands, an actor's repeat action has a fixed duration.
`Command` and `StopCondition` live in `abhelm-api`. A `CommandScript` is a list of
`(Tick, Command)`.

Settled while building (owner, Decision 0039-1): the sim cannot depend on `abhelm-api`,
so the layering is hexagonal. `abhelm-api` is the port (a `Port` trait plus its types,
depending only on quantities); `abhelm-perception` implements it over the sim (`SimPort`);
the sim keeps twin truth-side types in `abhelm_sim::sim` (`sim/contract.rs`, beside `Sim`
in `sim/mod.rs`, not one `sim.rs`). This step also touches
`crates/abhelm-sim/src/scheduler/` (a tick-limited pop), `crates/abhelm-perception/`,
`xtask/src/arch_check.rs` and its tests.

Scenarios:
- Given a seed and a command script, when the run is replayed from the same initial state,
  then the event logs are equal.
- Given the controlled character's action finishes at tick 1200, when advanced with
  `NeedsDecision`, then it stops at tick 1200 with reason `NeedsDecision`.
- Given `TicksElapsed(Ticks(500))` from tick 0, then the sim stops at tick 500 even if no
  actor is ready then.
- Given `abhelm-api`, then no `World` or truth type is reachable from `Advance` (arch-check
  plus api-units pass).

Done when: `crates/abhelm-sim/tests/advance.rs` goes red to green.

### Step 7: Snapshot and digest
**Needs:** step 6
**Touches:** `crates/abhelm-sim/src/snapshot/`, `crates/abhelm-storage/src/` (component export and import), `crates/abhelm-sim/tests/snapshot.rs`
**Pattern:** *Memento* with an explicit version, through our own serde types
(storage-independent). The digest is a pinned stable hash of the canonical JSON.
Alternatives considered: the library's serializer (ties saves to hecs); binary postcard
(unreadable golden diffs). Decision 0004-8.
**Priority:** P0
**Commit type:** feat

`Snapshot { save_version, seed, tick, controlled, awaiting_decision, entities, components,
scheduler_queue, event_log }` is serialised to JSON. It covers components by kind, through a
registry in `abhelm-storage`, and the scheduler queue. `Sim::from_snapshot` refuses a
different `save_version`. `digest(&Snapshot) -> Result<u64, SnapshotError>` hashes canonical
bytes (serialising can't be unwrapped, Decision 0009-3).

Scenarios:
- Given a sim advanced 1000 ticks, when snapshotted, restored and advanced 1000 more, then
  its digest equals that of a sim advanced 2000 ticks straight.
- Given a snapshot with `save_version` + 1, when loaded, then it is refused with an error
  naming both versions.
- Given the same state, when digested twice, then the digests are equal. Given a one-field
  change, then they differ.
- Given a known small state, then its digest equals the pinned constant.

Done when: `crates/abhelm-sim/tests/snapshot.rs` goes red to green.

### Step 8: Staged content loading
**Needs:** step 2
**Touches:** `crates/abhelm-content/src/`, `crates/abhelm-content/tests/staged_loading.rs`, `content/`
**Pattern:** *Parse, don't validate:* raw → checked types, with errors collected per stage.
Entries *compose by reference*; there are no templates (Decision 0078-1, which supersedes
0004-7's templates). Alternatives considered: serde-only validation (references unchecked);
single-parent templates (built in PR #65, closed: they hide sources and can't express
diamonds); mixins (conflict rules). Decisions 0004-7, 0078-1.
**Priority:** P1
**Commit type:** feat

Content types derive serde with `deny_unknown_fields`. An entry has no `parent`; every field
it needs is its own. Checks:
- references resolve
- `Seconds` convert to `Ticks` (step 2's error is reported with the entry's path)
- every required field is present

All errors are collected, each with its file and JSON path. The sim receives only
`Checked*` types. PR #65 (closed) has the raw and checked stages, the error collection and
the format reference. Reuse them without `flatten.rs`, `parent`, and the template glossary
rows.

Scenarios:
- Given `grey_wolf` with its description and timings, when loaded, then the checked
  creature has them, with seconds converted to ticks.
- Given an entry with a `parent` key, then the load reports an unknown field at
  `$.creatures.<id>.parent`.
- Given an unknown field and a missing required field in two files, when loaded, then both
  errors are reported, each with its file and JSON path.
- Given the same files listed in reversed order, then the checked content is equal.

Done when: `crates/abhelm-content/tests/staged_loading.rs` goes red to green.

### Step 9: Trait registry and expansion
**Needs:** step 8
**Touches:** `crates/abhelm-content/src/traits/`, `crates/abhelm-content/tests/trait_expansion.rs`, `content/traits/`
**Pattern:** *Data-driven rules (a registry)* with fixed-point expansion of conferred
traits. Traits are data, so new ones need no code. Alternatives considered: traits as Rust
types or components (code per trait); flat trait lists without conferral (repetition).
Decision 0004-7.
**Priority:** P1
**Commit type:** feat
**Land again:** PR #70 built this, but merged into PR #65's branch, which closed.
Cherry-pick `4ba629a3ffe176a2d7d09ebe367556d235f61af7` (on branch
`feature/staged-content-loading`) onto step 8. Decision 0078-2 adds that a trait may both confer and carry modifiers, and that any trait
may be gained or lost.

A `Trait` has an id, a description, and `confers` (trait ids with levels, plus modifiers).
Modifiers wait for #67 (Decision 0078-2); this step builds conferral only.
Expansion takes a set of `(TraitId, level)` and returns the closure. Where the same trait
arrives twice, the higher level wins, which is order-independent. Cycles are a load error.
Entities can gain or lose traits at runtime by re-expanding.

Scenarios:
- Given `fiendish` confers `fire_affinity 2` and `fire_natural_attacks`, when a wolf with
  `fiendish` is expanded, then it holds all three.
- Given `fire_affinity 1` listed and `fire_affinity 2` conferred, then the result has
  `fire_affinity 2`, in either listing order.
- Given `a` confers `b` and `b` confers `a`, then the registry load fails naming the cycle.
- Given `fiendish` removed at runtime, when re-expanded, then the conferred traits go with it
  unless listed directly.

Done when: `crates/abhelm-content/tests/trait_expansion.rs` goes red to green.

### Step 10: Generated content schema
**Needs:** step 8
**Touches:** `crates/abhelm-content/src/raw.rs`, `crates/abhelm-content/src/schema.rs`, `xtask/src/schema.rs`, `xtask/tests/schema.rs`, `xtask/tests/fixtures/schema/`, `xtask/Cargo.toml`, `schema/`, `.vscode/settings.json`, `content/`, `.github/workflows/ci.yml`, `docs/reference/content-format.md`
**Pattern:** *Single source of truth with generated artefacts, held by an agreement test:*
the JSON Schema is generated from the annotated raw content types (`schemars`), CI fails
when the committed copy is stale, and a test asserts the schema and the loader give the
same verdict on every fixture. Alternatives considered: a hand-written schema (drifts);
separate authored-shape types (a second definition); post-processing the generated JSON (a
hidden second source); no schema (no editor or designer support). Decisions 0004-7,
0105-1 to 0105-4.
**Priority:** P1
**Commit type:** feat
**Land again:** PR #69 built this, but merged into PR #65's branch, which closed.
Cherry-pick `01e94621383b191a1fc23b61aea8a13b0d059969` (on branch
`feature/staged-content-loading`) onto step 8.
**Amended by #105:** PR #101 builds this step; it takes on the valid shape, the names and
the location below before it merges.

`cargo xtask schema` writes `schema/content-file.schema.json` at the repository root.
`cargo xtask schema --check` fails on a difference. The schema describes the valid authored
shape (Decisions 0105-1, 0105-4): `#[schemars(with = "<type>")]` drops `null` from each `Option`,
`#[schemars(required)]` marks each field the checked stage requires, `extend` adds
`exclusiveMinimum: 0` to durations, and one transform removes non-standard `format`
values. Raw types are renamed to glossary terms (`Creature`, Decision 0105-2). A committed
`.vscode/settings.json` maps the schema to `content/**/*.json` (Decision 0105-3); content
files drop `$schema`, which stays allowed and ignored.

**Owner's answer on #101:** option 1, recorded as Decision 0105-4. schemars 1.x has no
`option_add_null_type`, so `null` is dropped per field. Durations are read as
`RawSeconds`, so no field needs `#[serde(default)]`, which would make schemars ignore
`required`.

Scenarios:
- Given a new field on a content type and no regenerated schema, when `schema --check`
  runs, then it fails and names the file.
- Given the committed content files, when validated against the generated schema, then all
  pass.
- Given each fixture in `fixtures/schema/valid/` and `invalid/`, then the schema and the
  loader give the same verdict; given each fixture in `loader-only/`, then the schema
  accepts it and the loader rejects it, and the fixture names why the schema can't.
- Given every field of every entry in the valid fixtures, when it is removed, and when it is
  set to `null`, then the schema and the loader give the same verdict (`{"creatures":
  {"x": {}}}` and `"wind_up": null` are rejected by both).
- Given a `wind_up` of `0`, then both reject it; given one that rounds to zero ticks, then
  only the loader does (a `loader-only` fixture).
- Given the generated schema, then no `$defs` name or `title` starts with `Raw`, each is a
  glossary term, and no `format` is `double`.
- Given a content file with an unknown field, then schema validation rejects it, as the
  loader does.

Done when: `xtask/tests/schema.rs` goes red to green.

### Step 11a: Spawning from content
**Needs:** steps 6, 7, 9; spec 0003 step 6; spec 0078 step 1
**Touches:** `crates/abhelm-scenario/`, the sim's spawning code (`crates/abhelm-sim/src/sim/`), the `Spawned` event (`crates/abhelm-sim/src/event_log/`), the snapshot record (`crates/abhelm-sim/src/snapshot/`) and `docs/reference/snapshot-format.md`, `scenarios/`
**Pattern:** *Composition root loading content by reference:* the launcher
(`abhelm-scenario`, Decision 0026-1) loads checked content, resolves each scenario actor's
creature reference, and spawns it with its traits expanded through the trait registry at
spawn (Decision 0078-2). Alternatives considered: keeping the interim `actors: [{ wait }]`
format (no content in the run); expanding traits at load (Decision 0078-2 rejects storing
the expanded set at load); a `parent` or template on the scenario actor (Decision 0078-1).
Decisions 0026-1, 0039-1, 0044-1, 0078-1, 0078-2, 0106-1.
**Priority:** P1
**Commit type:** feat

Scenario actors become content references, replacing the interim `actors: [{ wait }]`
format of spec 0003 step 6. `abhelm-scenario` loads content and spawns each creature into
the sim with its traits expanded at spawn, replacing the placeholder
`Sim::spawn_actor(Action)`. The `Spawned` event carries the expanded traits, and the
snapshot format records them. Frontends still see only `abhelm-api` (Decision 0039-1).
Arithmetic stays checked (Decision 0106-1).

**Settled by the owner on #132 (Decision 0044-1):**
1. **Where the sim gets traits:** a shared crate, `abhelm-traits`, holds `TraitId`,
   `TraitLevel`, `CheckedTrait` and `TraitRegistry` (types and expansion, no loading).
   Content and the sim depend on it; arch-check allows it.
2. **Storage on an entity:** one `Traits` component with the listed set and a cached
   expanded set, re-expanded only on gain or loss.
3. **What a spawned creature does:** content is the truth. It repeats
   `Wait(wind_up + recovery)`: `grey_wolf` 1.0 s, `fiendish_wolf` 0.8 s.
4. **`Spawned` at setup:** every spawn logs `Spawned`, with the expanded traits, at the
   current tick (tick 0 at setup).

Building it also touched `crates/abhelm-traits/` (new), `crates/abhelm-content/` (the
types moved out), `crates/abhelm-sim/tests/`, `crates/abhelm-perception/tests/sim_port.rs`,
`frontends/abhelm-headless/` (loads `content/`), `xtask/src/arch_check.rs`,
`docs/reference/{scenario-format,glossary}.md` and `docs/decisions/`.

Scenarios:
- Given a scenario actor referencing `fiendish_wolf`, when the scenario runs, then the log's
  `Spawned` for it, at tick 0, carries `fiendish 1`, `fire_affinity 2` and
  `fire_natural_attacks 1`.
- Given a creature spawned with listed traits, then it holds the listed set and the
  expanded set.
- Given a scenario actor referencing an unknown creature, then the run fails naming it and
  spawns nothing; given an unregistered listed trait, then the sim spawns nothing.
- Given `fiendish_wolf` (wind-up 0.3 s, recovery 0.5 s), then its first action resolves at
  tick 800.
- Given a snapshot of a run with a spawned creature, when restored, then the restored
  entity holds the same traits, and the digests agree.
- Given the interim `{ "wait": … }` actor format, then the scenario load rejects it as an
  unknown field.

Done when: `crates/abhelm-sim/tests/spawning.rs` and `crates/abhelm-scenario/tests/spawning.rs`
go red to green, and `scenarios/` holds only content-reference actors.

### Step 11b: Showcase: two wolves on one clock
**Needs:** step 11a
**Touches:** `scenarios/core-tech-two-wolves.json`, `content/creatures/`, `crates/abhelm-scenario/tests/core_tech_showcase.rs`
**Pattern:** *Golden-run scenario* (a seed plus a command script, with a snapshot of the
end state). It shows the slice end to end. Alternatives considered: unit tests only (no
showcase for Gate 2).
**Priority:** P1
**Commit type:** feat

**Showcase scenario:**
- `grey_wolf` and `fiendish_wolf` load from content. Neither names a parent
  (Decision 0078-1). `fiendish_wolf` lists `fiendish` (spec 0078 step 1) and has a shorter
  action: wind-up plus recovery, 0.8 s against `grey_wolf`'s 1.0 s (Decision 0044-1).
- The controlled character waits 6 s. The event log shows `Spawned` with the expanded traits,
  then the two wolves' `ActionResolved` events interleaved on one clock, including the
  simultaneous batch at 4.0 s.

Scenarios:
- Given the scenario, when it runs twice, then the digests are equal.
- Given the scenario with creation order reversed, and on 1 against 4 threads, then the
  end states agree.
- Given the golden snapshot, when an action duration in content changes, then the snapshot
  test fails and shows the diff.

Done when: `crates/abhelm-scenario/tests/core_tech_showcase.rs` goes red to green, and the showcase capture shows
the scenario.

## Built
- Step 1: storage facade (`abhelm-storage`: `World`, `EntityId`, `Component`) and gather/apply resolution (`abhelm-sim::resolution`); arch-check confines `hecs` to `abhelm-storage`.
- Step 2: `abhelm-quantities` with `Tick`, `Ticks`, `Seconds`, `TICK_LENGTH` and `Ticks::try_from_seconds`; on the `arch-check` allow-list for sim, content and api.
- Step 3: keyed random draws: `abhelm_sim::random` (`RngStream`, `draw`, `draw_unit`, `draw_range`), SplitMix64 mixing pinned by a known-answer test.
- Step 4: `abhelm_sim::scheduler`: `Scheduler` (`schedule`, `next_batch`, `now`) pops every actor ready at the earliest tick as one `Batch`, skips despawned actors lazily (`World::contains`); `schedule` refuses a span past the last tick with `TickOverflow` (`Tick::checked_add`).
- Step 8: `abhelm-content` loads `content/` in raw → checked stages (`load`, `ContentFile`, `CheckedContent`, `CheckedCreature`), composed by reference with no `parent` (Decision 0078-1), every error collected with its file and JSON path; format in `docs/reference/content-format.md`.
- Step 5: event log: `abhelm_sim::event_log` (`EventLog`, `LoggedEvent`, `WorldEvent`), append-only with `append` (refuses a tick before the last as `TickBeforeLast`) and `read` by tick range in O(log n); `trybuild` checks no public method edits or removes an entry.
- Step 6: the entry contract: `abhelm_sim::sim` (`Sim::new(seed)`, `Sim::advance` to a `StopCondition`, `Advance`, `StopReason`), `abhelm_sim::action` (`Action::Wait`, `RepeatAction`), `Scheduler::next_batch_until`; the port in `abhelm-api` (`Port`, `Command`, `CommandScript`, `PerceivedView`) and its adapter `abhelm_perception::sim_port::SimPort`; arch-check layering made hexagonal (Decision 0039-1).
- Step 7: snapshot and digest: `abhelm_sim::snapshot` (`Snapshot`, `SAVE_VERSION`, `digest`, `SnapshotError`), `Sim::snapshot` and `Sim::from_snapshot` (refuses another `save_version`); `ComponentRegistry` and `World::with_entities` in `abhelm-storage` restore entities under their own ids; the digest is FNV-1a over the canonical JSON, pinned by a test.
- Step 9: trait registry (`TraitRegistry`, `CheckedTrait`, `TraitId`, `TraitLevel`) loaded from a `traits` section into `CheckedContent::traits`; `confers` is a set, dangling conferrals and conferral cycles are load errors; `TraitRegistry::expand` gives the closure (higher level wins) for spawn and runtime gain or loss; no templates or `parent` (Decisions 0078-1, 0078-2); modifiers wait for #67.
- Step 10: `cargo xtask schema` writes `schema/content-file.schema.json` from the annotated raw content types (`schemars`, `abhelm_content::schema`): the valid shape (required fields, no `null`, durations above zero), definitions named by glossary terms (`Creature`), non-standard formats removed; `--check` also fails on extra files. `.vscode/settings.json` maps it to `content/**/*.json`. `xtask/tests/schema.rs` holds schema and loader to one verdict on `xtask/tests/fixtures/schema/` and a field sweep. The loader rejects a zero duration (`ZeroDuration`).
- Step 11a: `abhelm-traits` holds the trait types and expansion, shared by content and the sim (Decision 0044-1); `Sim::spawn` replaces `spawn_actor`, keeping a `Traits` component (listed plus cached expanded set) and logging `Spawned` with the expanded traits; scenario actors are `{ "creature": <id> }`, resolved by the launcher (`load_content`) before any spawn, each repeating wind-up plus recovery; snapshot `save_version` 2.
- Step 11b: the showcase `scenarios/core-tech-two-wolves.json` (renamed from `two-waiting-actors.json`, golden run included) and `crates/abhelm-scenario/tests/core_tech_showcase.rs` (the workspace has no root package for `tests/`): the two wolves interleave on one clock and meet at 4.0 s; equal digests run twice and on 1 against 4 threads; the reversed creation order agrees per actor; a changed duration in content fails the golden snapshot.
