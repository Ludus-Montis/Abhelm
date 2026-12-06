# Decision 0004-3: A tick is 1 ms; content durations are authored in seconds

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
A tick is 1 ms of game time. `Tick` (an instant) and `Ticks` (a span) are `u64` newtypes, and the length is one constant. Content authors durations and rates in seconds (`Seconds`); the content loader converts them to `Ticks`. A non-zero duration that rounds to zero ticks is a load error, never a silent cap. Continuous effects (bleeding, decay, burning) are evaluated lazily from rate × elapsed when read or at scheduled checkpoints, never by visiting every tick.

## Rationale
A tick caps actions per second, not movement speed. The owner wants headroom for superhuman, legendary and divine creatures. With a scheduler that skips idle time and lazy effects, a fine tick costs nothing. 1 ms gives 1000 actions a second and lasts about 580 million years in a `u64`. Authoring in seconds keeps content valid if the constant shrinks again, and the load error makes the limit loud.

## Alternatives

| Option | Reason rejected |
|---|---|
| 0.1 s (`docs/design/03`'s first proposal) | Caps reactions at 10 per second |
| 10 ms | Less headroom for no saving |
| Continuous `f64` time | Float ordering ties and drift threaten determinism |
| Content authored in ticks | Changing the tick would mean re-tuning all content |

## Consequences
The glossary's Tick entry is fixed at 1 ms. `docs/design/03`'s tick open question is settled.
