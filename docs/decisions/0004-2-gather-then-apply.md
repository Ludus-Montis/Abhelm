# Decision 0004-2: Simultaneous resolution: parallel gather, ordered apply

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
Every rule that touches more than one actor runs in two phases. **Gather:** pure functions read a read-only `World` and produce `Intent`s. They may run in parallel (rayon), and the results are collected in a fixed, index-preserving order. **Apply:** intents are resolved by rule (what things are and where they stand, then a keyed draw; Decision 0004-6) and applied serially. All actors ready at the same tick are gathered from the same state, then applied together. The thread count never changes an outcome.

## Rationale
The owner wants parallelism planned now. Pure gather plus ordered collect plus serial apply is deterministic on any thread count and needs no framework scheduler. It is also the "resolve simultaneous things from the same snapshot, then apply" rule in `docs/process/sim-rules.md`.

## Alternatives

| Option | Reason rejected |
|---|---|
| A framework's parallel system scheduler (bevy) | Ties rules to the framework (see Decision 0004-1) |
| Single-threaded sequential mutation | Order of visiting would decide outcomes, and parallelism would later need a rewrite |
| Parallel apply with locks | Nondeterministic interleaving |

## Consequences
- The determinism harness runs scenarios at 1 thread and at N threads and compares digests.
- Parallel reductions (sums over many values) are forbidden in outcomes. Reduce serially, in the collected order.
