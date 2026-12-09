# Decision 0137-3: The perceived view holds percepts named by percept ids, never entity ids

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #137
- **Authorised by:** owner (@SSidey), design round on #137; merging this PR authorises it
- **Supersedes:** none

## Decision
`PerceivedView` (in `abhelm-api`) holds:
- the **tiles in sight**, each with its position and ground kind;
- one **percept** per thing the controlled character perceives. A percept has a
  **percept id**, its believed tile, its identification tier, the matched subject's key (or
  none), the perceived size comparison, the elements that differ from the matched subject,
  and its **facts**: each trait and body part known, assumed or open, with its trust.

A percept id is minted by perception, opaque, and stable while the thing stays
continuously perceived as the same thing. It is never the sim's `EntityId` and carries
nothing derived from it. Ids are minted in order of believed tile, then matched subject
key. Two things the character cannot tell apart may swap ids, and the view is identical
either way.

The view says what is believed, not how to draw it. A glyph, a sprite or a silhouette is
each frontend's own reading of the subject key, tier and facts.

## Rationale
The frontend needs a stable way to select one percept to inspect. An `EntityId` would leak
truth: the frontend could tell identical-looking creatures apart, or follow one the
character lost track of, which is what Decision 0039-1 exists to prevent. The owner
confirmed that the glyph is only the glyph frontend's interpretation, so an engine frontend
can render the same belief entirely differently.

## Alternatives

| Option | Reason rejected |
|---|---|
| A list position per frame | Selection jumps whenever the list changes |
| The sim's `EntityId` | Leaks truth (0039-1) |

## Consequences
- `abhelm-perception` keeps a table from percept id to what it last matched, as part of
  the port adapter's state. It is belief-side and is not in the snapshot yet. Once the
  character's beliefs are snapshotted, it moves into the character's mind.
- `handle` is a banned name (Decision 0009-1), so the term is **percept**.
- A truth key that the character doesn't hold (`giant_rat`) must never appear in the view.
  The showcase test asserts it.
