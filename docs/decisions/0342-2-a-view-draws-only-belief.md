# Decision 0342-2: A view draws only what the perceived view carries; ground is perceived too

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342; merging this PR authorises it
- **Supersedes:** Decision 0137-3, its "tiles in sight, each with its position and ground
  kind" (a tile now carries a perceived ground; the rest of 0137-3 stands)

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
3. **Ground is perceived.** A tile in sight carries a **perceived ground**: an
   identification tier and the held subject it is recognised as, or none, by the same
   best-overlap recognition as creatures (Decision 0137-2). The ground's truth key never
   passes through. Grounds carry traits in content (Decision 0078-2) so there is something
   to recognise.

## Rationale
The audit on #342 found the view handing over truth: every tile's true `GroundId`, so a
tree is always a tree. The owner chose a general rule with a check over a list of fixes,
and the same recognition for ground as for creatures over a special case for ground.

## Alternatives
| Option | Reason rejected |
|---|---|
| The rule covers percepts only | Ground keeps reading as truth |
| Fix the leaks found, no rule | The next frontend leaks again, with nothing to catch it |
| Ground by appearance only (colour, density), no kind | Recognising ground then needs a second mechanism later |

## Consequences
- `TileInSight.ground` becomes a perceived ground. The glyph table keys it by the
  recognised subject, with a theme entry for an unrecognised ground.
- `content/grounds` entries gain traits. The camp scenarios seed what the character holds
  about them.
- Recognising ground per tile is bounded by the tiles in sight; it is worked out once per
  distinct ground per view, since it depends only on the ground and what the character holds.
