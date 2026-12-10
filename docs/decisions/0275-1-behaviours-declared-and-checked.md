# Decision 0275-1: A spec declares the behaviours it adds; the capture checks and names them

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #275
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A spec that adds behaviour declares it in one fenced ```json behaviours block:
   a list of `{ "id", "shows", "check" }`. `id` is short and kebab-case and is
   namespaced by the spec when named elsewhere (`0137/likened`); `shows` is one sentence
   a viewer reads as the still's caption.
2. A scenario lists the behaviours it should show: `"shows": ["0137/likened", …]`. The
   spec's block is the one source; scenarios never copy it.
3. A **behaviour check** is data: at a capture moment, select records from what the run
   recorded, and expect fields of them to match (a subset match). Today the record is the
   perceived view; combat, travel or crafting add what they record (events, results) and
   their checks select from it the same way, with no new checker code for each feature.
4. Checks are **advisory**: the capture marks each behaviour as shown or not shown on the PR
   comment and the site, and a not-shown behaviour never fails CI. Golden tests remain the
   gate. The owner also checks by eye that each behaviour is really exercised.
5. Checks read belief only (the perceived view and what the character could know), never
   truth.

## Rationale
The owner wants a capture's key points named by what they show, the way a tactics game
shows rout or cornering, and an automatic sign that each is there. The riskiest
assumption of the round was that behaviour can be declared up front; spec 0137's own
block, written in this round, is its first test. The owner asked that the vocabulary not be
perception-only.

## Alternatives

| Option | Reason rejected |
|---|---|
| Names derived from the view (tiers) | Fits perception only; the owner wants the spec to say what is new |
| The block copied into each scenario | The copies drift from the spec |
| A file beside the spec | One more file per spec; the block is short |
| Checks as a CI gate | Duplicates golden tests and makes the showcase a required check |

## Consequences
- `specs/README.md`'s shape gains the block; `docs/reference/scenario-format.md` gains
  `shows`.
- Spec 0137 gains its block (this round) for `know-your-enemy-seen` to name.
