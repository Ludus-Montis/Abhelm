# Decision 0344-2: PR builds go beside the showcase; each slice gets a lasting build

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #344
- **Authorised by:** owner (@SSidey), design round on #344; merging this PR authorises it
- **Supersedes:** Decision 0076-1

## Decision
1. **PR builds.** Wherever showcase capture runs (a same-repository PR that changes the
   game, `ci/showcase/is_game_change.py`), it also packages the PR's head for every
   target (Decision 0344-1). The packages and their `SHA256SUMS` go to the same
   `showcase-YYYY-MM` pre-release as the PR's captures, under the same retention: an open
   PR keeps its last two, a closed one its last. The PR's record (`pr-<N>.json`) lists
   them, and the PR's one showcase comment links them. Packaging is advisory, like
   capture: a failure says so in the comment and fails no check.
2. **Slice builds.** When a spec's milestone closes and the spec has a showcase scenario,
   the `milestones` workflow packages `main`'s head into a lasting pre-release
   `build-spec-NNNN`, which is never pruned. A spec without a showcase scenario gets none.
3. **Links, not hosting.** The site's Showcase tab links each PR entry to its packages'
   GitHub release page and each milestone entry to its `build-spec-NNNN` release. The
   site hosts no binaries.
4. **Playtests.** This restates Decision 0076-1 with one change, the run line. A spec's
   milestone (`Spec NNNN: <title>`, made by `github-sync`) is closed by the `milestones`
   workflow when its last issue closes, and reopened when an issue in it reopens or joins
   it. When a spec's milestone closes and the spec has a `**Showcase scenario:**`, one
   issue labelled `playtest` opens. It carries:
   - the showcase scenario;
   - the link to the slice's `build-spec-NNNN` release;
   - the package's run line for each `scenarios/*.json` the spec touches (the change:
     there is no longer a `cargo run` line);
   - the playtest prompts.

   Notes go in the issue or in `docs/playtests/`, naming the package and scenario played.
   A spec without a showcase scenario gets no playtest issue. A milestone the owner
   closes early stays closed. Milestones not titled `Spec NNNN: ...` are left alone. The
   issue is found by its marker, `<!-- playtest: spec NNNN -->`, so it opens once.

## Rationale
The owner wants to play a PR while reviewing it, play a slice at its review long after,
and reach either from the site's showcase. Actions artifacts need a GitHub sign-in and
expire within 90 days, so the site can't link them; release assets on this public
repository are public. The showcase pipeline already decides which PRs change the game,
keeps one comment and one record per PR, and prunes by a retention rule. Builds join it
rather than needing a second pipeline. A `cargo run` line assumes a checkout, which a
playtest no longer needs.

## Alternatives

| Option | Reason rejected |
|---|---|
| PR builds as Actions artifacts | Need sign-in, expire, can't be linked reliably from the site |
| Slice builds only | A reviewer can't play a PR |
| Builds on version releases too | Versions aren't slices (Decision 0076-2); can be added when a release needs one |
| One `builds` pre-release for every slice | A pre-release per slice gives each playtest one page to link, and is simpler to keep forever |
| A separate build workflow per PR | Duplicates the showcase's game-change test, comment, record and retention |

## Consequences
- Decision 0076-1 is superseded; everything in it stands except the run line.
- `ci/showcase/` (record, retention, comment), `tools/site/showcase_tab.py`,
  `ci/github/milestones.py` and their workflows change (spec 0344).
- Release storage grows by about two packages per captured PR, bounded by the showcase
  retention, plus one pair per slice, kept forever.
