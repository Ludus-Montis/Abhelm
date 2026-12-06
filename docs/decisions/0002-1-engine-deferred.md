# Decision 0002-1: Engine choice deferred; glyph frontend first

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
The renderer is not chosen yet. The simulation core and a ratatui glyph frontend come first. A time-boxed engine spike (issue #5) compares Godot via gdext, Bevy and others (e.g. Fyrox, macroquad) against the real `abhelm-api` once a `PerceivedView` exists, and ends in a Decision.

## Rationale
The core is engine-agnostic by design (`docs/design/08`). Choosing against a real API, rather than in the abstract, tests the things that matter: UI tooling, FFI cost, CI capture.

## Alternatives

| Option | Reason rejected |
|---|---|
| Commit to Godot now | Decides before the API it binds to exists; adds Godot to CI from day one |
| Commit to Bevy now | Same, and its UI and API churn count against a UI-heavy game |
| Spike immediately | Nothing real to spike against yet |

## Consequences
Frontends depend only on `abhelm-api`. The showcase uses glyph replays until an engine is chosen.
