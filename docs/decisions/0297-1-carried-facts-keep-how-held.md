# Decision 0297-1: A fact keeps how it is held; the identification is shown apart

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #297
- **Authorised by:** owner (@SSidey), design round on #297; merging this PR authorises it
- **Supersedes:** Decision 0137-2, point 4's "facts show as assumed" and Decision 0137-5,
  point 3's assumed mark (the rest of both stands)

## Decision
1. A fact on a percept shows **how the character holds it**, by its source method: `seen`
   (confirmed) or `heard`. That holds when the subject was matched exactly, by a likeness
   or by a classification. A fact the character holds about `rat` as heard shows heard on
   a giant rat taken to be a rat.
2. **How the percept was identified** (exact, likeness, category) is not a mark on a fact.
   It is the percept's own data: its tier, its subject and what differs from it. The panel
   shows it in the description at the top (Decision 0297-2).
3. `TrustMark::Assumed` is removed. The marks are confirmed, heard, visible (Decision
   0275-5) and open.
4. A `seen` fact carried over keeps confirmed, by the same rule.
5. The mark stays one value. How new or fading a fact is, whether it is solidified, how far
   its source is trusted and where it came from are further axes the learning slice (#140)
   and sources (#281) design; they style the same line and aren't new marks.

## Rationale
Perception folded how a fact is held and how the kind was identified into one mark. The
character *heard* that rats carry sickness and only *assumes* this is a rat, so the sickness
stays heard and the doubt belongs to the identification. Spec 0275 step 1 had said `heard`;
its PR changed that to `assumed` to match the code, which was the wrong way round. Keeping
the axes apart also means learning can upgrade heard to seen without touching the
identification.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep `assumed` for carried facts | Hides how the fact is held; learning would have to recover it |
| A per-fact `carried` value beside the mark | Duplicates the percept's tier and likeness; a larger api and a second axis per line; a percept's facts all share one match, so nothing is gained today |

## Consequences
- Perception's trust rule, `abhelm_api::TrustMark`, the glyph styling and legend, the
  goldens and the tests that assert `Assumed` change (spec 0297 steps 1 and 3).
- A carried-over fact that is wrong for the real creature (the giant rat does not flee)
  shows no warning on the line. The character believes it; the header says what it was
  taken to be. If captures show the doubt gets missed, a per-fact derived value can be
  added later without changing the stored data.
- The glossary entries for trust mark, likeness and inspect panel change.
