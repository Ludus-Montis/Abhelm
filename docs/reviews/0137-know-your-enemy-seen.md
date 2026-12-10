# Slice review: spec 0137, Know your enemy, seen

- **Date:** 2026-12-10
- **Reviewed with:** the owner, in the design round on #278 and #275 (the first slice
  review, made by hand to test whether a slice's behaviours can be declared as checks)
- **Capture:** PR #272, commit `d9b5e6c`, scenario `know-your-enemy-seen` (stills `first`,
  `key`, `midpoint`, `last`, `inspect00`–`02`)
- **Against:** spec 0137's target view and steps 9–12, Decision 0137-5, and truth read
  from `content/creatures/`, `content/traits/` and the scenario

## What reads well
- The three tiers come through in the list: exact kind ("a grey wolf"), likeness ("like a
  rat, about the size of a dog") and category ("a reptile, about the size of a human").
- The wolf's held trait shows (`fears fire`, step 12), and no truth key (`giant_rat`,
  `giant_snake`) appears anywhere.
- The rat's panel says how it differs (`differs size`) and carries the rat's heard traits
  over.

## What doesn't

| # | Finding | Evidence | Outcome |
|---|---|---|---|
| 1 | What the character can see now isn't on the panel. The giant rat is `furred` and the snake `scaled`, both revealed by sight, but the panel shows `?` for the fur and `traits ?` for the snake, although its scales are why it reads as a reptile | `inspect01`, `inspect02`; `content/creatures/know_your_enemy.json`, `content/traits/coverings.json` | Decision 0275-5 (a visible mark); spec 0275 step 7 |
| 2 | The rat's wrong belief can't be seen: in truth the giant rat doesn't flee, but nothing beside the panel says so | `inspect02` against `giant_rat`'s traits | Decision 0275-3 (truth sidecar); spec 0275 step 4 |
| 3 | The trust marks don't read: confirmed, heard and assumed look alike, and the owner hadn't noticed they exist | all inspect stills | Decision 0275-5; spec 0275 step 8 |
| 4 | A lone `?` among parts (`head ? leg tail torso`) is the heart, which sight can't reveal; it sits where "heart" sorts, hinting at the hidden key, and says nothing of what is unknown | `inspect00`, `inspect02` | Decision 0275-5 (`?` only for seen but not understood); #282 |
| 5 | Nothing marks the selected creature on the map | all inspect stills | #274; spec 0275 step 8 |
| 6 | Creatures are the same grey as the ground dots; only `@` has colour | `first` | #279 (colour now in spec 0275 step 8; a look as data later) |
| 7 | Nothing changes over time: `first`, `key`, `midpoint` and `last` are one frame, and the behaviour is in stills named `inspect00`–`02` | all clock stills | #275; Decisions 0275-1, 0275-2; spec 0275 steps 2–3 |
| 8 | The list is in map-column order (`w`, `R`, `r`), not the target's; the map fills a sixth of its panel and the list wraps short lines | `first` | #280; spec 0275 step 8 |
| 9 | The two-wolves capture shows nothing a reviewer needs | PR #272's comment | #276; Decision 0275-2 |

**About the review itself:** the walk needed truth from content files to find findings 1
and 2, and the stills from release assets through the REST API. The clip and the pitch
weren't needed.

## What the owner decided
- Behaviours are declared in the spec as a JSON block, named by scenarios, and checked by
  the capture, advisory (Decision 0275-1). The vocabulary isn't only for perception:
  combat, travel and crafting will add to it.
- Duplicate clock stills are dropped; only scenarios that show behaviours are captured
  (Decision 0275-2).
- Truth goes beside the showcase as a sidecar, never in gameplay (Decision 0275-3).
- Milestones: the first and the latest capture to show each behaviour, plus the owner's
  list (Decision 0275-4).
- Knowing stays with learning (#140); seen-but-not-known elements get their own style, and
  `?` is only for what is seen but not understood (Decision 0275-5).
- Raised for later: where knowledge came from and trust in sources (#281); unexplained
  anatomy and an anatomy pane, perhaps shared with combat targeting (#282); a frontend's
  look, such as tilesets and colours, as data (#279).

## Proposed milestone captures
`5eeaf9b` (the first capture), `f910973` (the extra views), `d3cf8f0` (the surroundings in
the view panel), `21e4676` (the inspect screens): seeded in `ci/showcase/milestones.json`
by spec 0275 step 5.

## Triage (same session)
#274 build (spec 0275), #280 build (spec 0275), #279 split (colour in spec 0275; the rest
design, H2), #281 design (with #140 or #142), #282 design (with #81).
