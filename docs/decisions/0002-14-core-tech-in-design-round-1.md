# Decision 0002-14: Core tech is decided in design round 1

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
ECS or plain structs, the content format (RON or TOML), tick length, the sim entry contract, RNG streams, event-log shape and snapshot versioning are decided in design round 1 (issue #4). Infrastructure scaffolds empty crates only.

## Rationale
These are design decisions with a pre-mortem's worth of risk; deciding them inside an infrastructure plan skips that.

## Alternatives

| Option | Reason rejected |
|---|---|
| Decide now: arenas + RON + 0.1 s | Skips the pre-mortem |
| Decide now: ECS + RON | Same |

## Consequences
Infrastructure step 6 (headless runner) needs design round 1.
