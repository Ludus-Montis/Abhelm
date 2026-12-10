# Decision 0275-2: The showcase captures scenarios that show behaviours, with named stills

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #275
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** none

## Decision
1. The showcase captures a scenario only when its `shows` list is not empty. Golden runs
   still play every scenario. `core-tech-two-wolves` names none, so it leaves the
   showcase and keeps its golden run (#276).
2. A clock still whose screen equals the one before it, apart from the status line's tick,
   is left out.
3. A still that shows a behaviour is named after it (`likened`) and captioned with its
   `shows` sentence and its result. A behaviour whose check selects a percept is shown on
   that percept's inspect screen.

## Rationale
`know-your-enemy-seen`'s `first`, `key`, `midpoint` and `last` were one frame, and its
behaviour was only in stills named `inspect00`–`02`. The two-wolves clip no longer shows
anything a reviewer needs. One rule (show what is declared) covers both, with no
special-case flag.

## Alternatives

| Option | Reason rejected |
|---|---|
| A `showcase: false` field | A second switch beside `shows` |
| Give 0137 movement now | Needs movement in the H1 api, which the slice left out; next slices must change over time instead |

## Consequences
- A slice's design round must give its showcase something to show over time where the
  behaviour unfolds; the design-round skill says so.
- A spec bringing back a fight scenario declares combat behaviours.
