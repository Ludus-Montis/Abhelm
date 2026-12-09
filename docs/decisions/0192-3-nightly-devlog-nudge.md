# Decision 0192-3: A nightly nudge when material progress has landed, not a nightly draft

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #192
- **Authorised by:** owner (@SSidey), design round on #192; merging this PR authorises it
- **Supersedes:** none

## Decision
A scheduled task on the owner's account checks each night at 23:00 UK time whether **material progress** has landed since the newest entry. If it has, the task sends the owner a push notification saying so and naming what landed. It opens no PR and drafts nothing: the owner runs `/devlog` when they have a few minutes.

Material progress, as a rule over everything merged: since the newest entry's date, at least one of
- a merged PR changed the game (the showcase's rule: it touches `crates/`, `frontends/`, `content/`, `scenarios/`, `Cargo.toml` or `Cargo.lock`, `.md` files excepted),
- a Decision was added, or
- a spec milestone closed.

Nothing else (CI, tooling, docs, dependency bumps) triggers a nudge. A nudge repeats each night until an entry is written.

## Rationale
The interview needs the owner (Decision 0192-2), so a draft can't run unattended; nightly drafts would pile up. A nudge only on material nights keeps it worth reading.

## Alternatives

| Option | Reason rejected |
|---|---|
| A nightly draft, interview by PR comment | Open drafts pile up |
| Any merge since the last entry | Nudges for CI and dependency churn |
| On demand only, or a weekly reminder | Easy to fall behind; the owner wanted nightly, when material |
| Material judged by commit type | A `feat` can be CI; the files changed decide, as for the showcase |

## Consequences
Spec 0192 step 3 adds the check the task runs. The paused "Abhelm daily devlog draft" task is re-pointed to the nudge once that step merges.
