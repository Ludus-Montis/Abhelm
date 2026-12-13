# Decision 0364-1: One recognition shape for everything inspectable

- **Status:** accepted
- **Date:** 2026-12-13
- **Issue:** #364
- **Authorised by:** owner (@SSidey), on PR #412; merging this PR authorises it
- **Supersedes:** Decision 0341-4, point 2's "a description" as the whole of a perceived
  ground (the rest of 0341-4 stands)

## Decision
1. Everything the character can inspect crosses the port in **one shape**, `Recognised`:
   its identification tier, the held subject it is taken to be, the likeness when a kind
   match is not exact, its description (Decision 0297-2) and its facts with their trust
   marks (Decisions 0137-5, 0275-5).
2. A percept carries it, and a perceived ground carries it (Decision 0341-4). Any thing
   made inspectable later (an object, a plant, an item) carries the same shape, never one
   of its own.
3. Each thing is recognised by the one rule (Decision 0137-2) against the held subjects of
   its own sort: a body against held kinds and classifications, a ground against held
   grounds. So an unheld ground sharing traits with a held one reads as a likeness of it
   ("like grass", differing in `low`, `dense`, `short`), never as it outright.
4. What differs by thing is only its descriptors (a body's size comparison, a ground's
   visible traits), in class order.

## Rationale
The owner, on PR #412: "consolidate the two (and any future things that can be inspected
should follow the same)". A ground with only a description could not say it was like
grass and differed: it read as grass. One shape means one Inspect panel, one phrasing and
one set of trust marks for every target, and a new inspectable thing needs no new port
type.

## Alternatives

| Option | Reason rejected |
|---|---|
| A ground keeps a description only | It can't carry a likeness, so an unheld ground is taken for a held one |
| A ground becomes a percept, with a percept id | Supersedes Decision 0341-3's targets (a percept or a tile's ground); a ground has no identity apart from its tile |
| Every thing matched against every held subject | A green snake could be likened to grass; each sort keeps its own candidates |

## Consequences
- `abhelm_api::Recognised` holds `tier`, `subject`, `likeness`, `description`, `facts`;
  `Percept::recognised` and `PerceivedGround::recognised` carry it.
- Perception's ground recognition returns a full recognition with facts marked, through
  the same present-stage mapping as a percept.
- Steps 6 and 7 of spec 0341 (targets and Inspect) read one shape for both targets.
