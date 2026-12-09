# Decision 0137-2: Recognition matches what is perceived against held subjects, by best overlap

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #137
- **Authorised by:** owner (@SSidey), design round on #137; merging this PR authorises it
- **Supersedes:** none

## Decision
A character recognises a perceived creature by one rule over every creature and every
subject it holds. There is no authored taxonomy and no special case.

1. **Perceived elements** of a creature are what its senses reveal: its traits and body
   parts whose content says a sense the character is using reveals them, and its **size**
   (a `Length`). In the first slice only sight is used (Decision 0137-4).
2. **Candidates** are the subjects the character holds Recognition for: creature kinds
   (content entries) and classifications (derived forms, Decision 0078-3).
3. **Exact:** a held kind whose visible elements all equal the perceived ones gives tier
   `Kind`. Its held facts show with their own trust.
4. **Likeness:** otherwise the held kind sharing the most visible elements (at least one)
   gives tier `Kind` as a likeness ("like a rat"), plus the elements that differ. Its facts
   show as **assumed**, which is derived each time and never stored.
5. **Category:** failing that, a held classification whose requirements the perceived
   elements all meet gives tier `Category`, with its facts assumed.
6. **Unknown:** failing that, tier `Unknown`: only the perceived elements and size.
7. **Ties** are broken by subject key, never by spawn or load order.
8. **Size** is shown by comparison: the held kind whose typical size is nearest gives
   "about the size of a small dog". A creature's size never names a kind it isn't.

## Rationale
Decision 0078-3 makes classifications derived from body and traits, never authored
identity, and has the belief side recognise them through knowledge. A match over perceived
elements is the belief-side twin of that: it places a winged wolf, a giant rat or an
unseen kind without anyone authoring where it belongs. The owner chose best overlap to try
first, over exact matches only (no "like a rat", the case the slice exists to show) and a
weighted score (tuning before playing, a named regret). The owner asked that size be shown
as a comparison to known things before any "giant" name is given.

## Alternatives

| Option | Reason rejected |
|---|---|
| Authored taxonomy tree (a parent per kind) | Authors identity, which 0078-1 and 0078-3 moved away from; can't place a mutated creature |
| Explicit links only | Every resemblance written by hand; nothing unseen is ever placed |
| Exact matches only | No likeness, so no carried-over assumptions: the rat case vanishes |
| Weighted similarity score | Weights and a threshold to tune before anyone has played it |

## Consequences
- Classifications need a minimal content shape now: required traits and part kinds. This
  is a first cut of #81 question 3; #81 still owns near misses and part-scoped traits.
- Identification tiers `Variant` and `Individual` (`docs/design/01` §1) are not produced
  yet; `Individual` needs names and identity links.
- Assumed facts can be wrong in truth (the giant rat may not flee). That is the point: a
  later slice (#140) confirms or breaks them.
