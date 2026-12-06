# Simulation and code rules

Rules for code in the simulation (`crates/abhelm-sim`, `abhelm-perception`, `abhelm-api`)
and, where noted, everywhere. `.claude/rules/sim.md` loads a summary of this file whenever
an agent edits sim code. Source: `docs/design/08-architecture-implications.md` and the
AI-First Development Kit.

## Truth and belief
- The frontend renders **beliefs, never truth** (`docs/design/01`). Frontends depend only on
  `abhelm-api`, which exposes commands in and a `PerceivedView` out. `xtask arch-check`
  enforces the crate graph.
- No API type may carry a truth value "for convenience". If a frontend needs it, it is a
  belief the character holds, and it comes through perception.

## Determinism
- The sim is `(state, commands, seed) → state`. Same inputs, same outputs, in the same
  binary.
- Random numbers are keyed draws, a pure hash of seed, stream, tick and salt (Decision
  0004-6). Each system has its own stream label, so adding a system doesn't reshuffle the
  others' draws, and draw order and threads never matter.
- Rules over many actors gather intents from one state (in parallel if wanted), then apply
  serially by rule (Decision 0004-2). Only `abhelm-storage` touches the storage library
  (Decision 0004-1).
- No unordered iteration in sim logic: no `HashMap`/`HashSet` iteration (use `BTreeMap`,
  or sorted or indexed collections); no wall-clock time, threads or float nondeterminism in
  outcomes.
- The clock driver (step, or continuous with auto-pause) is outside the sim.

## A general rule over special cases
When behaviour needs to change, change or add the general rule that covers the case, not an
exception for it. Express rules as priorities, quantities and conditions over everything
of a kind. A special case is allowed only for a reason the owner gives, recorded with its
Decision. An agent proposes the general rule and asks if it thinks a special case is
needed.

## Identity and order never decide outcomes
An entity id names a thing; it never ranks it. No comparison, sort or tie-break on ids or on
creation-order list position. Resolve simultaneous things from the same snapshot, then
apply. Break ties by what things are and where they stand, then by a seeded draw (an id may
salt the draw, never order it). Checked by the swapped-order trial: the same scenario with
creation order reversed must agree within noise.

## Bounded work
- Every per-tick query is local and bounded by a radius or a count, never by the size of
  the world. Use a spatial index. Every search has a tuned edge. Comparing all pairs is
  allowed only where the count is bounded by design, with the bound written beside it.
- Work follows change: what changes queues the checks it affects, and each tick handles
  only its work list, in a deterministic order. The same records feed the event log.
- Hidden scans count: `contains`, `retain`, `position` on a `Vec` inside a loop over the
  same things is quadratic.

## Data-driven content
Body plans, tissues, materials, creatures and knowledge subjects live in data files,
validated at load: strict JSON with a generated schema, templates and data-defined
traits (Decision 0004-7). Code holds rules,
not content tables.

## Event log and saves
Meaningful world events go to an append-only log. It feeds history, journals, debugging,
replays, the showcase and the devlog. Snapshots are serde, with a save-format version from
the first save.

## Names and units (all code)
- **Name from the glossary** (`docs/reference/glossary.md`, Decision 0009-1). Before
  naming a type, module, field, function, content key or data file, look the concept up
  and use its term and identifier form. If it isn't there, add it in the same PR. Rust's
  casing conventions (snake_case, UpperCamelCase, SCREAMING_SNAKE_CASE) are enforced by
  the compiler's lints.
- **Units are types** (Decision 0009-2): physical quantities and time are newtypes, never
  bare floats with a unit suffix. `abhelm-api` has no bare float public fields.

## Errors, not panics (sim, perception, api)
No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, unchecked indexing or
`dbg!`/`print!` outside tests (Decision 0009-3). Return a `Result` with a specific error
type, or make the invalid state unrepresentable. A justified exception uses
`#[expect(lint, reason = "…")]`, never `allow`. `unsafe` is forbidden everywhere.

## Tests for rules
A rule (decay curves, wound resolution, scheduling order) gets `proptest` properties
alongside example tests: invariants such as "clarity never rises without contact" or
"swapping creation order changes no outcome" (Decision 0009-4). Mutation testing
(`cargo-mutants`) reports code that tests execute without asserting on.

## Code organisation (all code)
- **One concern per file:** its purpose is one noun phrase with no "and". At most 300
  lines per file and 40 per function in the sim crates (Decision 0002-12).
- **Context locality:** a routine change to one feature should mean opening at most about
  two files.
- **Grep-discoverable names:** no generic names (the banned list in the glossary;
  clippy `disallowed-names` checks them).
- **No cross-cutting helpers:** a helper lives beside its only caller. Once three modules
  need it, it moves to its own precisely named module, never `utils`.
- **SOLID, mechanically:** new behaviour plugs into an extension point rather than editing
  many shipped files. Traits stay small (about 7 methods at most), with no stub
  implementations. A trait with two or more implementations gets one shared contract test
  suite. Dependencies point from frontends to the api, never inwards.
- **Name the pattern:** each step and PR says which architectural pattern it adopts and why
  (`docs/process/quality-gates.md`).
