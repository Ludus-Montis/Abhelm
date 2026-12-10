# Decision 0137-5: The scenario seeds the character's knowledge; the slice shows four trusts

> Superseded in part (point 3's open mark) by Decision 0275-5 on 2026-12-10.

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #137
- **Authorised by:** owner (@SSidey), design round on #137; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A scenario may list the controlled character's **held facts**. Each names a subject (a
   creature kind or a classification, by namespaced key), what the fact is about
   (Recognition, a trait, a body part), and its evidence: `seen` or `heard`.
2. The character's held facts are a component of its entity in the sim (its **mind**).
   They are truth about the character, and they are what its beliefs are built from.
3. A fact on screen carries one of four **trust marks**:
   - **confirmed:** held from seeing;
   - **heard:** held but untested ("rats carry sickness");
   - **assumed:** carried over by a likeness or a classification (Decision 0137-2),
     derived and never stored;
   - **open:** an aspect the subject has that the character holds nothing about, shown as
     `?`.
4. Clarity is fixed at full: nothing fades until #139.

## Rationale
Nothing is learned in this slice, so all knowledge is authored. A scenario is where a run's
starting state already lives. The owner wants reusable knowledge packs as character
backgrounds, in their own design session (#142). The four marks are the colours
`docs/design/02` ("UI: the view just changes") names: confirmed solid, untested neutral,
with `?` slots from `01` §6. Assumed is kept apart from heard because it is the rat case.

## Alternatives

| Option | Reason rejected |
|---|---|
| Knowledge packs in content now | A new content kind and schema before the slice needs one; it is #142 |
| Two trusts (known and `?`) | Assumed carry-over would look known, hiding the rat case |

## Consequences
- The scenario format gains a `knowledge` section for the controlled character
  (`docs/reference/scenario-format.md`).
- The open mark never says "nothing more": a `?` slot appears only for an aspect the
  subject has. Whole panels never say that nothing else is known (owner's note).
- Trust here is a mark, not the numeric `Trust` of `02`. The learning slice decides how
  marks map to numbers.
