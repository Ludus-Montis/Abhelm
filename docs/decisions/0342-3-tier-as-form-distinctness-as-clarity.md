# Decision 0342-3: Tier shows as form, distinctness as clarity; a percept carries a spread

> Superseded by Decision 0342-6 on 2026-12-12.

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342; merging this PR authorises it
- **Supersedes:** none

## Decision
1. **Distinctness.** A percept and a tile in sight carry how distinctly the character
   senses them now: a value from 0 to 1. In this slice perception sets it from range alone,
   **1 − distance ÷ sight range**, one rule over everything in sight. Fog, light and acuity
   change it later (#79).
2. **Spread.** A percept carries a **spread**: a `Length` around its believed tile within
   which the character places it. It is zero for everything seen in this slice. Heard
   things and #79's conditions will widen it. A frontend draws a non-zero spread as an
   area, never as one exact tile.
3. **The visual vocabulary** every frontend follows:
   - **Tier as form.** The drawing gets more specific as the character learns: unknown is a
     size-class silhouette; a category is one generic form per classification; a kind
     (exact or likened) is the kind's own form. More specific art is optional.
   - **Distinctness as clarity.** A distinct thing is drawn solid and crisp; an indistinct
     one ghosted, noisy or faint. Remembered tiles will fade the same way (#139).
4. **The look is judged before an engine.** Step 1 of spec 0342 renders mock stills from
   a real perceived view in two or three candidate looks. The owner's pick is recorded as a
   Decision, and the engine spike (#5) follows it.

## Rationale
The owner's riskiest assumption was that uncertainty can be shown on the map itself, not
only in the Inspect panel. Carrying distinctness and spread in the view first means no
frontend invents them (the "visuals before the API" regret). Mock stills test the look
before an engine choice is made on paper.

## Alternatives
| Option | Reason rejected |
|---|---|
| Uncertain sight from fog and light now | It is #79's perception work; the stills can fake the look |
| Exact sight, no new fields | The look of uncertainty could not be tried or built |
| A likeness marker on the map | The owner's concern is place and sight, not likeness |
| Fact clarity (design 02) reused for sensing | Clarity is how well a fact is *held*; distinctness is how well a thing is *sensed now* |

## Consequences
- `Percept` and `TileInSight` gain `distinctness`; `Percept` gains `spread`.
- Navigating at scale (days of travel, roads, getting lost) is its own round (#350).
