# Decision 0297-2: A percept carries a description as data; a frontend only phrases it

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #297
- **Authorised by:** owner (@SSidey), design round on #297; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A percept carries a **description**: what the character takes it to be, then the
   perceived descriptors in a fixed order. The identification is the matched subject (a
   kind or a classification) or, with nothing held that matches, none. A descriptor is a
   perceived element (a size comparison, a trait or a part) with its class.
2. Perception puts the descriptors in a **class order** (size, then others as their classes
   arrive, such as colour) so the order is decided once, by a rule, for every frontend. The
   order is data. The words are not.
3. A frontend phrases the description in its own words from that data: "A rat the size of
   a dog", "A reptile the size of a man, with scales". Phrasing and language are the
   frontend's; perception and the api carry no prose. The giant rat's official name is
   never shown until the character holds it (Decision 0137-2, point 8).
4. The api's description is the whole of what a frontend needs from perception to say what
   something looks like. There is no layer between them beyond that data type.

## Rationale
Frontends must be swappable (`docs/pitch.md`), so they are presentation of data. But
English adjective order is a fact about what is perceived, not a taste of one frontend, and
deciding it per frontend would drift. A small ordered data type settles the order once and
keeps text out of the port.

## Alternatives

| Option | Reason rejected |
|---|---|
| Perception builds the phrase | Puts prose and one language in the port |
| Each frontend orders and phrases | Order drifts between frontends |
| A separate translation crate | A layer with one data type to move; the type lives in the api |

## Consequences
- `abhelm-api` gains a description type; perception fills it; the glyph frontend phrases it
  in the Inspect panel's header (spec 0297 steps 2 and 3).
- Only size describes today. Colour, other senses ("it hisses") and recognition by body
  form ("worm-like") arrive with their own issues and add descriptor classes and a match
  axis; nothing here is reworked for them.
