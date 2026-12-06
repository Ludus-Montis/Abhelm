# Decision 0002-19: The workflow: triage, slices, cascade and auto mode

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Intake as issues; a periodic triage session that sets Priority on the Project; design rounds as H1 vertical slices, each ending in a showcase scenario; rework routed by kind (defects fixed on the PR, feel/design feedback to the next round); sessions started by the owner by command or by a cascade coordinator with no parallelism cap; fully auto mode only on the owner's word, pulling the highest-priority ready step and stopping when only merges, design or the owner's answers remain; slice-end playtests, an agent playtester with replays on the site, and a devlog reflection. Detail: `docs/process/workflow.md`.

## Rationale
Keeps design and implementation in separate, short sessions, and lets the owner choose how hands-on to be.

## Alternatives

| Option | Reason rejected |
|---|---|
| Owner-only triage | Agents could not route what they capture |
| One design round per design doc | Delays the first playable |
| A cap on parallel sessions | The owner prefers none; overlap is prevented by Touches |

## Consequences
Skills: `/triage`, `/design-round`, `/implement-step`, `/cascade`.
