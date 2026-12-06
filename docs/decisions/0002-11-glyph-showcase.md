# Decision 0002-11: Before an engine, the showcase is glyph replays

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Each scenario (seed plus command script) runs headless; the ratatui frontend renders its frames to video and stills for the PR comment and the site's Showcase tab.

## Rationale
It needs no engine, runs on any CI runner, and shows exactly what the player would see: the character's beliefs.

## Alternatives

| Option | Reason rejected |
|---|---|
| Truth-vs-belief panel | Valuable later; not needed for the first review loop |
| WASM replay viewer | More work; can follow |
| Metrics and narrative only | No visual review |

## Consequences
Infrastructure step 7, which needs the headless runner (step 6).
