# Decision 0004-6: Random numbers are keyed draws, not stateful streams

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
A random value is a pure function of its key: `draw(seed, stream, tick, salt)`, a stable non-cryptographic hash (e.g. SplitMix64 mixing) mapped to the needed range. `stream` is a named system label (`RngStream`). `salt` identifies the purpose and the things involved (an entity id may salt a draw, never order one). No RNG state is stored or advanced; snapshots hold only the seed.

## Rationale
Keyed draws don't depend on how many draws came before or which thread made them, so they suit parallel gather (Decision 0004-2) and order independence. Adding a system adds a stream label and reshuffles nothing (`docs/design/08` §3).

## Alternatives

| Option | Reason rejected |
|---|---|
| A stateful ChaCha8 generator per system | Draw order within a system decides results; breaks under parallel gather |
| One global generator | Any new draw reshuffles everything after it |

## Consequences
The hash is pinned: changing it changes every outcome and every golden run, so it needs a Decision. The swapped-order trial gives different ids and so different salts; outcomes must agree within noise, not exactly.
