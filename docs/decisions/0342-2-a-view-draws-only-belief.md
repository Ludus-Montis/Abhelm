# Decision 0342-2: A view draws only what the perceived view carries

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342; merging this PR authorises it
- **Supersedes:** Decision 0137-3, its "tiles in sight, each with its position and ground
  kind" (a tile now carries a perceived ground, Decision 0341-4; the rest of 0137-3 stands)

## Decision
1. **The no-leak rule.** Everything a frontend draws has a belief source in
   `PerceivedView`. A frontend may phrase or style what the view carries, but it never
   adds detail the view doesn't: no distinct sprite or glyph for a kind the percept didn't
   name, no exact place the view didn't give, no ground kind the character doesn't
   recognise.
2. **The check.** Two worlds whose truths differ but whose beliefs are the same (a creature
   of another kind with the same perceived elements and size; a ground with the same
   traits under another key) produce an **identical view and an identical screen**. A test
   holds every frontend to it.
3. **Ground falls under the rule.** Ground is perceived and recognised like creatures, as
   Decision 0341-4 decides: a tile in sight carries a perceived ground, never the ground's
   truth key. This Decision adds only that the check in point 2 covers ground, and that a
   frontend draws a ground from its perceived ground alone.

## Rationale
The audit on #342 found the view handing over truth: every tile's true `GroundId`, so a
tree is always a tree. The owner chose a general rule with a check over a list of fixes,
and holding ground to the same rule as creatures (Decision 0341-4) over a special case for ground.

## Alternatives
| Option | Reason rejected |
|---|---|
| The rule covers percepts only | Ground keeps reading as truth |
| Fix the leaks found, no rule | The next frontend leaks again, with nothing to catch it |

## Consequences
- The perceived ground, ground traits in content and memoised recognition are built by
  spec 0341 step 5 (Decision 0341-4); this spec builds on it. The theme keys a ground by
  its identification, with an entry for an unidentified ground.
