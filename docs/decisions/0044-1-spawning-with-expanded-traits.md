# Decision 0044-1: Trait types live in a shared crate; a spawn caches the expanded set and logs it

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #44 (spec 0004 step 11, split into 11a and 11b; raised on PR #132)
- **Authorised by:** owner (@SSidey), answering step 11a's open questions on #132 (relayed by the cascade #58 coordinator, 2026-12-09); merging this PR authorises it
- **Supersedes:** none (extends Decision 0078-2 and the arch-check allow-lists of Decisions 0039-1 and 0026-1)

## Decision
1. **A shared trait crate.** `TraitId`, `TraitLevel`, `CheckedTrait` and `TraitRegistry`
   (the types plus expansion, no loading) live in `abhelm-traits`, which depends on no
   workspace crate. `abhelm-content` builds the registry from content files, and
   `abhelm-sim` expands with it. `xtask arch-check` allows `abhelm-content` and `abhelm-sim`
   to depend on `abhelm-traits`, and the launcher (`abhelm-scenario`) to depend on
   `abhelm-content` and `abhelm-traits`.
2. **Held traits on an entity.** An entity's traits are one component, `Traits`. It holds
   the listed set and a cached expanded set, which are re-expanded only when a trait is
   gained or lost, never per query or per tick. A snapshot saves both sets, and a restore
   doesn't re-expand them.
3. **Content is the truth for timing.** A creature spawned from content repeats
   `Wait(wind_up + recovery)`, computed with checked arithmetic (Decision 0106-1).
4. **Setup spawns are logged.** Every `Sim::spawn` logs `Spawned` at the current tick
   (tick 0 at setup), and `Spawned` carries the expanded traits.

## Rationale
Decision 0078-2 has the sim expand traits through the registry, but the sim could depend
only on storage and quantities. A small shared crate gives the sim the types and expansion
without the loader, and keeps content's raw and checked stages out of the sim. Caching the
expanded set keeps a trait query free of expansion work. Keeping the listed set beside it
is what lets a removal know what to drop (Decision 0078-2). Logging setup spawns puts every
creature's traits in the event log, which the showcases read.

## Alternatives
| Option | Reason rejected |
|---|---|
| The sim depends on `abhelm-content` | Brings the loader, raw types and schema into the sim |
| Twin trait types in the sim, filled by the launcher | A second definition of the same data, mapped by hand |
| Store only the listed set, expanding on each query | Repeats expansion work on every query |
| Store only the expanded set | A removal can't tell what to drop (Decision 0078-2) |
| Change content to give `grey_wolf` a 1.2 s action | Content is the truth; spec 0004 step 11b's numbers follow it |
| Log nothing at setup | The showcase needs each creature's traits in the log |

## Consequences
- `Sim::spawn(listed, repeat, &registry)` replaces the placeholder `Sim::spawn_actor`.
  `abhelm_sim::traits` re-exports the trait types, so the sim's callers need no other crate.
- The snapshot format goes to `save_version` 2: it adds a `traits` component kind, and
  `spawned` events carry `traits`.
- Scenario actors are `{ "creature": <id> }`. The launcher loads `content/` and resolves
  every reference before anything spawns.
- Spec 0004 step 11b's numbers follow content: `grey_wolf` repeats every 1.0 s and
  `fiendish_wolf` every 0.8 s, so they meet at 4.0 s.
- Runtime gain and loss of traits re-expand the same component. No step builds that yet.
