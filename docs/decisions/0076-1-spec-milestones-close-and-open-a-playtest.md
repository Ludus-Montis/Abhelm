# Decision 0076-1: A spec's milestone closes with its last issue and opens its playtest

> Superseded by Decision 0344-2 on 2026-12-11.

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #76
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
A spec's milestone (`Spec NNNN: <title>`, made by `github-sync`) is closed by the
`milestones` workflow when its last issue closes, and reopened when an issue in it reopens
or joins it. When a spec's milestone closes and the spec has a `**Showcase scenario:**`, one
issue labelled `playtest` opens. It carries the showcase scenario, the
`cargo run -p abhelm-headless -- <scenario>` line for each `scenarios/*.json` the spec
touches, and the playtest prompts. Notes go in the issue or in `docs/playtests/`. A spec
without a showcase scenario, such as infrastructure, gets no playtest issue. A milestone the
owner closes early stays closed. Milestones not titled `Spec NNNN: ...` are left alone.

## Rationale
`docs/process/workflow.md` (Reflection) already promises that a slice's playtest opens when
its milestone closes, but nothing closed a milestone or opened the issue. Tying both to the
step issues makes "the spec is done" mechanical, and the milestone's progress on GitHub
then means what it shows.

## Alternatives

| Option | Reason rejected |
|---|---|
| The owner closes milestones by hand | The playtest then depends on remembering, and the progress shown drifts |
| Open the playtest when the showcase step's issue closes | A slice isn't done until every step is; the showcase step can land before the last one |
| One playtest issue per step | Steps aren't playable on their own; the slice is the unit (Decision 0002-10) |

## Consequences
- `.github/workflows/milestones.yml`, `ci/github/milestones.py`, and the `playtest` label.
- The playtest issue is found by its marker, `<!-- playtest: spec NNNN -->`, so it opens once
  even if the milestone reopens and closes again.
- An issue the sync opens in a closed milestone (a new step) reopens it.
