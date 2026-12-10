# Decision 0275-3: Truth is captured beside the showcase, never in a frontend

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #275
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A capture writes a **truth sidecar**, `truth.json`, beside `capture.json`: for each
   percept at each captured moment, what it is in truth (its kind, traits and parts, size,
   and which of them sight reveals).
2. It is written on the sim side, by the scenario runner, through a perception function
   behind a cargo feature (`showcase-truth`) that only the capture tool enables. No
   frontend and not the api port depend on that feature.
3. The PR comment, the site and a slice review show it as a belief-versus-truth table
   beside the inspect stills, for reviewing and debugging. It is never part of gameplay.

## Rationale
The first slice review found two gaps (the rat's fur and the snake's scales seen but shown
as `?`, and the rat's wrong `flees when cornered`) only by reading content files beside
the stills. The owner asked for truth beside belief, as long as gameplay never surfaces it.

## Alternatives

| Option | Reason rejected |
|---|---|
| The review reads truth from files | By hand each time, as good as the reader |
| Truth screens rendered by the glyph frontend | Puts truth into a frontend's render path |

## Consequences
- A test checks that `abhelm-glyph` and `abhelm-api` never enable `showcase-truth`.
- Mapping a percept to what it is in truth happens inside perception, which already holds
  the identity map; the view still carries no entity id (Decision 0137-3).
