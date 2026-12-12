# Decision 0342-6: Distinctness limits what is made out, not how clearly it is drawn

- **Status:** accepted
- **Date:** 2026-12-12
- **Issue:** #342
- **Authorised by:** owner (@SSidey), judging spec 0342's mock stills on PR #395; merging this PR authorises it
- **Supersedes:** Decision 0342-3

## Decision
1. **Distinctness** (kept from 0342-3). A percept and a tile in sight carry how distinctly
   the character senses them now, from 0 to 1. In this slice it is set from range alone:
   **1 − distance ÷ sight range**, one rule over everything in sight. Fog, light and acuity
   change it later (#79).
2. **Spread** (kept from 0342-3). A percept carries a spread: a `Length` around its
   believed tile within which the character places it. It is zero for what is seen. A
   frontend draws a non-zero spread as an area.
3. **Distinctness limits detail.** This replaces 0342-3's "distinctness as clarity". How
   distinctly a thing is sensed limits how much of it the character makes out. What is
   made out at a distance is less, never fainter.
   - **A percept** is shown at the lower of two tiers: the tier its held knowledge reaches,
     and the tier its detail allows. Far off it is just something (`?`). Closer, it fits a
     category (`c` for a creature). Close, it is its kind (a wolf).
   - **Inspect** shows only what is made out at that distinctness.
   - **A tile**, the same way: near tiles show their ground's detail, and distant ones only
     its colour.
4. **Knowledge sets how a thing is relayed; distinctness sets how much there is to relay.**
   A snake the character knows only as a reptile shows as `r`, not `s`, however close it
   comes. A wolf they know shows as `c` until it is close enough to make out.
5. **Tier as form** (kept from 0342-3). Unknown is a size-class silhouette, a category its
   generic form, a kind its own form.
6. **Neither distinctness nor knowledge is drawn as opacity, blur or noise** (Decision
   0342-5).

## Rationale
The owner found fading and blur painful to look at. They also tied the picture to the wrong
cause: a far wolf isn't harder to see, it's harder to make out. Limiting detail keeps one
rule for percepts, tiles and Inspect. Uncertainty then reads as what the character can say
about a thing, which is the game's premise.

## Alternatives
| Option | Reason rejected |
|---|---|
| Distinctness as clarity (0342-3: ghosted, faint, noisy) | Painful to look at, and it reads as a sight problem, not a knowledge one |
| Distinctness only in Inspect, the map at full tier | The map would claim more than the character can make out |
| A fixed draw distance per tier | Not a rule over the thing and the character. Fog, light and acuity (#79) could not change it |

## Consequences
- What remains of 0342-3: distinctness, spread, tier as form, and judging the look before
  an engine. Its clarity clause is gone.
- **The detail rule is open.** The mock stills use hand-set bands (a kind made out from
  0.4, a category from 0.3) as placeholders. The real rule should come from what is
  perceptible at a distance: which traits, parts and size can be made out, with recognition
  running on those. It belongs with #79 (senses and acuity, detail per sense).
- **A fallback category.** Showing a creature as `c` needs a broadest classification every
  creature fits, even one the character holds nothing more specific about.
- Spec 0342 steps 5 and 6 drew distinctness as clarity. They need a design round before they
  are built. Step 2 (carrying distinctness and spread) stands.
