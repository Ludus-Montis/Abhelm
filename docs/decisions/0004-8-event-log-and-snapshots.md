# Decision 0004-8: A typed event log and versioned JSON snapshots

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
**Event log:** an append-only list of `LoggedEvent { tick, event: WorldEvent }`, where `WorldEvent` is a typed enum. The apply phase writes it, in apply order. The same records queue the checks that follow change. **Snapshot:** `{ save_version, seed, tick, components, event_log }`, serialised as JSON through our own serde types (not the storage library's format). The **digest** is a stable 64-bit hash of the snapshot's canonical bytes. Until the first public save there are no migrations: a snapshot whose `save_version` differs is refused, and golden runs catch accidental format changes.

## Rationale
A typed log is checked by the compiler and feeds history, journals, replays, the showcase and the devlog (`docs/design/08` §7). JSON snapshots give readable golden diffs. Owning the snapshot types keeps the format independent of `hecs` (Decision 0004-1). Migrations written while the format churns daily would be wasted.

## Alternatives

| Option | Reason rejected |
|---|---|
| Binary (postcard) snapshots | Golden diffs unreadable |
| Untyped key-value event records | No compiler help; consumers guess shapes |
| Migrations from day one | Costly while the format churns |

## Consequences
The first public save needs a Decision on migrations. The digest hash is pinned like the draw hash (Decision 0004-6).
