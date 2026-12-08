---
spec_type: code
issue: 88
status: ready
---

# Spec 0088: Content identity and packages

## Pre-mortem
- **Regret in a month:** all four the owner named.
  - Unreadable UUID references: hand edits, agent edits and diffs get hard to read, and
    UUIDs get copy-pasted wrong.
  - Late migration: leaving readable keys as ids until mods arrive, then rewriting every
    reference and save.
  - Over-built overrides: designing load order and overrides in full before a second
    package exists, and guessing wrong.
  - Errors still unclear: duplicate and override errors that name only one definition (the
    doubt raised on PR #87).
- **Riskiest assumption:** that people and agents can write and review UUID references
  correctly with only small tools (`content new`, `content id`, and errors that name keys).
  The owner chose UUIDs in the files over keys resolved at load, because the alternatives
  need a large amount of scaffolding.
- **Cheapest test:** step 1. `cargo xtask content new` mints an entry. A fixture renames an
  entry's key and checks that every reference still resolves, and a mistyped UUID is
  reported with the key it nearly matches.

## Context
Today an entry's id is its readable key (`grey_wolf`). The same id in two files is a load
error, and only the later file is reported. This spec settles #88: entries get a minted
UUID, keys are namespaced per package, and packages may override a dependency's entries
explicitly. It builds on spec 0004 step 8 (staged loading, PR #87) and step 9 (traits), and
on spec 0078 (composition by reference and `explain`). It keeps Decision 0078-1 (no field
inheritance) and the order independence of Decision 0004-7.

The deferred open points have their own issues: override reasons and a player-facing list
(#89), the authoring tool (#90), and local keys for parts nested in a body plan (a comment
on #81).

## Decisions
Decisions 0088-1 to 0088-3 (`docs/decisions/INDEX.md`):
- 0088-1: an entry id is a minted UUID, and every reference is written as one. The entry
  key is unique per namespace, and the namespaced key is derived. Errors and `explain` print
  `ns:key (uuid)`. Duplicates report every definition.
- 0088-2: a package is `content/<ns>/` with `package.json` (`namespace`, `version`,
  `depends_on`). Load order is derived from dependencies. An `overrides` section replaces a
  dependency's entry whole. Unrelated packages overriding one entry is a load error.
- 0088-3: display names live in `content/<ns>/locale/<lang>.json`, keyed by namespaced
  key, and are truth-side.

## Qualitative answers
- **General rule:** every entry of every kind has an entry id and an entry key. Every
  reference is an entry id. Every package follows one dependency rule, and `base` is not a
  special case: it is a package with no dependencies.
- **Order independence:**
  - Entry ids and keys are looked up, never matched by position.
  - Load order between packages comes from the dependency graph, and an override conflict
    between packages that don't depend on each other is an error, never a tie-break.
  - Files inside a package stay unordered.
  - Reversed file order and reversed package discovery order give equal checked content,
    equal errors and equal `explain` output.
- **Bounded work:** all of it runs at load and is linear in content size plus the
  dependency graph. The near-match check for an unknown id compares it against the known
  ids once per error. Nothing runs per tick.
- **Truth/belief:** entry ids, keys, packages and display names are truth-side and stay in
  `abhelm-content` and `xtask`. No display name reaches a frontend until #79 settles how
  perception names things. What a character perceives a creature as is belief, and never a
  display name.
- **Pillars:** display names off the belief side keep knowledge earned (Pillar 1).

## Steps

### Step 1: Entry ids and minted entries
**Needs:** spec 0004 steps 8, 9
**Touches:** `crates/abhelm-content/src/`, `crates/abhelm-content/tests/entry_ids.rs`, `crates/abhelm-content/Cargo.toml`, `xtask/src/content_new.rs`, `xtask/tests/content_new.rs`, `content/`, `schema/`, `xtask/tests/fixtures/schema/`, `docs/reference/content-format.md`
**Pattern:** *Surrogate key:* a stable, meaningless id is minted once and stored, and the
readable key is kept for people. References use the surrogate. Alternatives considered:
natural keys only (renames break references); keys resolved to UUIDs at load (alias
scaffolding); key+UUID pairs (noisy, needs an agreement check). Decision 0088-1.
**Priority:** P1
**Commit type:** feat

Every entry gains a required `"id"`, a UUID. The `*Id` types wrap a UUID. Every reference
(traits today) is written as an entry id. `cargo xtask content new <kind> <key> [--file
<path>]` writes a new entry with a fresh v4 UUID and every required field as a stub that
fails the checked stage until filled in. Existing content is migrated in this step.
`DuplicateId` becomes `DuplicateEntryId` and `DuplicateEntryKey`. Each is reported once per
definition, naming every other definition's file and path. Until step 2, the namespace is
`base`. The content schema marks `id` required with `format: uuid` (Decision 0105-1), and
the schema agreement fixtures gain entries with and without valid ids.

Scenarios:
- Given `content new creatures pack_wolf`, when run twice into fixtures, then each entry has
  a valid v4 UUID and the two differ, and loading fails only for the stubbed fields.
- Given `fiendish_wolf` references `fiendish` by entry id, when `fiendish`'s key is renamed
  to `infernal` in the fixture, then the load succeeds and the reference resolves to the
  same entry.
- Given a reference whose id differs from `fiendish`'s by one character, then the load
  reports an unknown entry id at the reference's path, nearly matching
  `base:fiendish (<id>)`.
- Given one entry id defined in `a.json` and `b.json`, then two errors are reported, one at
  each definition, each naming the other. Reversing the file order gives the same errors.
- Given the key `grey_wolf` used twice in `base` with different ids, then a duplicate entry
  key error names both definitions.
- Given an entry with no `id`, or an id that isn't a UUID, then the load reports it at
  `$.<kind>.<key>.id`, and the content schema rejects it too.

Done when: `crates/abhelm-content/tests/entry_ids.rs` and `xtask/tests/content_new.rs` go
red to green.

### Step 2: Packages and namespaced keys
**Needs:** step 1; spec 0078 step 2
**Touches:** `crates/abhelm-content/src/package.rs`, `crates/abhelm-content/src/lib.rs`, `crates/abhelm-content/tests/packages.rs`, `content/base/`, `xtask/src/explain.rs`, `xtask/src/content_id.rs`, `xtask/tests/content_id.rs`, `xtask/tests/golden/`, `crates/abhelm-content/src/schema.rs`, `xtask/src/schema.rs`, `xtask/tests/schema.rs`, `schema/`, `.vscode/settings.json`, `docs/reference/content-format.md`
**Pattern:** *Dependency graph with a topological order:* packages are nodes, `depends_on`
are edges, and the order is a deterministic topological sort (ties broken by namespace,
for output only; no outcome depends on it). Alternatives considered: a declared load-order
list (silent wins between unrelated packages; a list to maintain); dependencies plus a
player's list (mod UI before any mod). Decision 0088-2.
**Priority:** P1
**Commit type:** feat

`content/` moves to `content/base/` with `package.json`. The loader takes package roots,
reads each manifest (`deny_unknown_fields`), and derives the namespaced key of each entry.
Entry keys are unique per namespace. A reference may name an entry of its own package or of
a dependency, direct or transitive. Errors and `explain` print `ns:key (8-char id)`.
`cargo xtask content id <ns:key>` prints the full entry id, or fails with the nearest keys.
`cargo xtask schema` also writes `schema/package.schema.json` from the manifest type, and
`.vscode/settings.json` maps it to `content/*/package.json` and excludes manifests from the
content-file mapping (Decision 0105-3). If the loader enforces a key grammar, entry keys
get the same `pattern` in the content schema (Decision 0105-1).

Scenarios:
- Given packages `base` and `wolves_mod` (depends on `base`) that both define the key
  `grey_wolf`, then both load, as `base:grey_wolf` and `wolves_mod:grey_wolf`.
- Given `wolves_mod` references a `base` trait by entry id, then it resolves. Given `base`
  references an entry of `wolves_mod`, then the load reports a reference to a package it
  doesn't depend on.
- Given packages `a` and `b` that depend on each other, then the load reports the cycle,
  naming both manifests. Given `depends_on: ["missing"]`, then the load reports a missing
  dependency.
- Given two manifests with the namespace `base`, then the load reports both.
- Given `content id base:grey_wolf`, then it prints the entry's id. Given `base:grey_wolff`,
  then it fails, naming `base:grey_wolf`.
- Given the package roots in reversed order, then checked content, errors and `explain`
  output are byte-identical.
- Given a manifest with an unknown field or no `namespace`, then the package schema and the
  loader both reject it (schema agreement fixtures).

Done when: `crates/abhelm-content/tests/packages.rs` and `xtask/tests/content_id.rs` go red
to green.

### Step 3: Whole-entry overrides
**Needs:** step 2
**Touches:** `crates/abhelm-content/src/overrides.rs`, `crates/abhelm-content/tests/overrides.rs`, `crates/abhelm-content/src/provenance.rs`, `xtask/src/explain.rs`, `xtask/tests/golden/`, `schema/`, `xtask/tests/fixtures/schema/`, `docs/reference/content-format.md`
**Pattern:** *Explicit replacement resolved over the dependency order:* an override is a
separate section keyed by target entry id, applied after the target's package. The winner
is the override whose package depends on the others. Alternatives considered: an
`"override": true` flag on a normal entry (looks like a definition); field patches
(templates, rejected by Decision 0078-1); last-loaded wins (order decides outcomes).
Decision 0088-2.
**Priority:** P2
**Commit type:** feat

A file may hold a top-level `overrides` section: `{ "<kind>": { "<entry id>": <full entry
body without id> } }`. The replacement is checked like any entry, and it keeps the target's
entry id and namespaced key. Provenance records the overriding file and path, and the
shadowed definitions. `explain` prints `overridden by <ns> (<file>)` and lists each shadowed
definition. The content schema gains the `overrides` section, keyed by UUID, whose bodies
have the entry's required fields and no `id`.

Scenarios:
- Given `wolves_mod` overrides `base:grey_wolf` with `wind_up` 0.3, then the checked
  `base:grey_wolf` has `wind_up` 0.3, and `explain` shows the `wolves_mod` path and the
  shadowed `base` definition.
- Given `wolves_mod` and `big_wolves` (depends on `wolves_mod`) both override `grey_wolf`,
  then `big_wolves` wins, and `explain` lists both shadowed definitions.
- Given `wolves_mod` and `fire_mod` both override `grey_wolf` and neither depends on the
  other, then the load reports a conflicting override naming both.
- Given an override of an entry in a package not depended on, or of an unknown entry id,
  then the load reports it at `$.overrides.<kind>.<id>`.
- Given an override body with a field missing, then the checked stage reports it; nothing
  is filled in from the target. The content schema rejects it too.

Done when: `crates/abhelm-content/tests/overrides.rs` goes red to green.

### Step 4: Display names in locale files
**Needs:** step 2
**Touches:** `crates/abhelm-content/src/locale.rs`, `crates/abhelm-content/tests/locale.rs`, `content/base/locale/en.json`, `crates/abhelm-content/src/schema.rs`, `xtask/src/schema.rs`, `xtask/tests/schema.rs`, `schema/`, `.vscode/settings.json`, `docs/reference/content-format.md`
**Pattern:** *Externalised strings table:* a per-language map from namespaced key and field
to text, checked against the entries and kept beside checked content. Alternatives
considered: a `name` field on entries (translation edits content); keying by entry id
(unreadable to translators). Decision 0088-3.
**Priority:** P2
**Commit type:** feat

Each package may hold `locale/<lang>.json`: `{ "<ns:key>.<field>": "text" }`. Checked
content gains a `DisplayNames` table that the sim never reads. Every entry needs an `en`
`name`. A key may name an entry of the package or of a dependency, and the dependent
package's text wins. `cargo xtask schema` also writes `schema/locale.schema.json`, mapped to
`content/*/locale/*.json` and excluded from the content-file mapping (Decision 0105-3).

Scenarios:
- Given `base:grey_wolf.name = "Grey Wolf"` in `en.json`, then the table gives "Grey Wolf"
  for `grey_wolf`'s entry id.
- Given an entry with no `en` name, then the load reports it, naming the entry and the
  locale file expected.
- Given `base:gray_wolf.name`, which names no entry, then the load reports it with the
  nearest key.
- Given `wolves_mod` depends on `base` and renames `base:grey_wolf` in `en`, then its text
  wins. Given an unrelated package also renames it, then the load reports a conflict.
- Given a locale file whose value is not a string, then the locale schema and the loader
  both reject it.

Done when: `crates/abhelm-content/tests/locale.rs` goes red to green.

### Step 5: Showcase: a mod overrides a wolf
**Needs:** steps 3, 4; spec 0004 step 11
**Touches:** `scenarios/content-mod-overrides-wolf.json`, `tests/fixtures/packages/wolves_mod/`, `tests/content_packages_showcase.rs`, `tests/golden/content-packages/`
**Pattern:** *Golden-run scenario:* a seed plus a command script, with a snapshot of the end
state. Alternatives considered: unit tests only (no showcase for Gate 2).
**Priority:** P2
**Commit type:** feat

**Showcase scenario:**
- `base` and the fixture package `wolves_mod` (depends on `base`) load. `wolves_mod`
  overrides `base:grey_wolf` with a shorter wind-up and adds `wolves_mod:pack_wolf`, which
  references `base`'s `canine` trait by entry id.
- Both wolves spawn and act. The event log shows the shorter wind-up, and the entry ids are
  the same as without the mod.
- `explain` output for both wolves is committed beside the scenario and attached to the
  showcase capture, showing `base:grey_wolf (…) overridden by wolves_mod`.

Scenarios:
- Given the scenario, when it runs twice, then the digests are equal.
- Given package roots and creation order reversed, then the end states agree.
- Given `wolves_mod` removed, when the scenario runs, then `grey_wolf` has its `base`
  timings and the golden diff shows only that change and the missing `pack_wolf`.

Done when: `tests/content_packages_showcase.rs` goes red to green, and the showcase
capture shows the scenario.

## Built
