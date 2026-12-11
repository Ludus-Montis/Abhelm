# Decision 0341-1: The play loop lives in a belief-side crate, driven step by step

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #341
- **Authorised by:** owner (@SSidey), design round on #341; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A new crate, **`abhelm-play`**, holds the player's side of a run: the last perceived
   view, the look cursor and the target, and a **play session** that turns a player
   **intent** (step in a direction, wait, move the look cursor, cycle the tile stack, slay
   the target, quit) into a `Command` and advances the port. It depends only on
   `abhelm-api`.
2. The dependency rule becomes: **a frontend depends only on `abhelm-api` and on
   belief-side crates**, a belief-side crate being one that itself depends only on
   `abhelm-api` (and other belief-side crates). `xtask arch-check` enforces both halves.
   `abhelm-play` is the first.
3. A frontend maps its own input (keys, a mouse, a scroll wheel) to intents and draws the
   session's state. It keeps no play state of its own.
4. This slice has one clock driver, **step**: after each command the session advances
   until the controlled character needs a decision (`StopCondition::NeedsDecision`). The
   continuous driver (real time, auto-pausing) comes later on the same session.
5. A player action reaches the sim only as a `Command` through the port.

## Rationale
The owner's pre-mortem named the regret: a loop written inside the glyph frontend, rewritten
for the engine (Decision 0002-1). A crate that sees only belief can be shared by every
frontend without weakening the truth/belief split, because it can see nothing a frontend
couldn't. Step-only tests the riskiest assumption, that the step driver feels playable,
with the least to build.

## Alternatives

| Option | Reason rejected |
|---|---|
| A `play` module in `abhelm-api` | The port crate would carry player-side state the sim never uses |
| A `play.rs` inside `abhelm-glyph`, moved out later | The regret the pre-mortem named |
| Step and continuous drivers now | More to build before the step driver's feel is known |

## Consequences
- `xtask arch-check` learns belief-side crates; CLAUDE.md's "frontends depend only on
  `abhelm-api`" reads "on `abhelm-api` and belief-side crates".
- The engine frontend reuses `abhelm-play` as is.
- The continuous driver and its interrupt rules (design 03's open question) are a later
  round.
