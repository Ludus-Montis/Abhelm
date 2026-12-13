# Workflow

How work moves from an idea to a merged change, and who does what. Adapted from the
AI-First Development Kit and Breach's working copy of it (Decision 0002-2). CLAUDE.md
points here.

## Session types
Each session is one type, set by the skill that starts it. A session that is asked to mix
types asks which one it is.

| Session | Started by | Does | Never |
|---|---|---|---|
| Triage | `/triage` | Labels and prioritises `needs-triage` issues, routes them | Write code or Decisions |
| Design | `/design-round #N` | Pre-mortem, options, Decision drafts, a spec | Write code |
| Implementation | `/implement-step #N` | Builds one spec step, opens one PR, stops | Re-plan what the spec settles |
| Cascade coordinator | `/cascade #spec` or `/cascade auto` | Starts step sessions, keeps the cascade record; a session woken by GitHub on the step PRs | Build steps itself, merge |
| Slice review | `/review-slice #spec` | Walks a finished slice with the owner, records it in `docs/reviews/`, captures and triages its findings | Write code, settle a design question that needs a round |

A session lives for one topic or step. A session whose context has been summarised more
than once hands over (`/handoff`) and ends.

## The lifecycle

### 1. Intake: anyone, at any time
Ideas, bugs, questions and "remind me when…" items become GitHub issues (`/capture`, or the
issue forms). A new issue gets `needs-triage`. An agent that notices something out of scope
captures it as an issue; it doesn't fix it in passing.

### 2. Triage: weekly or on demand
`/triage` groups the `needs-triage` issues and sets horizon (`H1`…), area, and **Priority
(P0–P3) on the Project**. It routes each issue to the next design round, to build (a defect
against a spec as written), or to close (the owner closes it). It also brings back
`question` issues whose **Raise when** trigger now matches.

**Priority lives on the Project.** `priority-sync` (infrastructure step 11) copies it into
`priority:pN` labels and each spec step's `**Priority:**` line. Ties go to spec step order,
then the lower issue number.

### 3. Design round: started by the owner
Each round covers one **H1 vertical slice** (e.g. "see a creature and misjudge it"). It
settles just enough across `docs/design/01`–`07` for that slice.
1. **Pre-mortem first:** what will we regret in a month, what is the riskiest assumption,
   and what is its cheapest test? The answers open the spec.
2. Options, then Decision drafts (`docs/decisions/`), then a spec (`specs/`). The spec's
   steps carry Needs, Touches, Pattern, Priority and Given/When/Then (`specs/README.md`).
   Each slice ends in a **showcase scenario** that demonstrates it.
3. A `docs:` PR on a `chore/` branch. Its body has `Closes #N` for each question it
   settles. On merge, `github-sync` makes the milestone and the step issues.
4. The last message names the next command.

### 4. Build
- **By command:** `/implement-step #N`. One step per session, one PR per step.
- **Cascade:** `/cascade #spec`. A coordinator starts every ready step at once (its Needs
  met and its Touches not overlapping a running step's), with **no cap**. The coordinator is
  a session (Decisions 0410-1, 0410-2): `/cascade` writes its link on the record
  (**Coordinator session:**), opens a never-merged inbox PR and subscribes to it (**Wake:**).
  When a step PR is marked ready or closed, the `cascade-report` workflow comments on the
  inbox PR, which wakes the coordinator; no step session wakes it. The record issue holds the
  state, and each wake reconciles from the record and the PR facts, so a repeated or
  reordered wake changes nothing. The run reads the record and the comments since **Last
  run:**, starts whatever has become ready and ends without waiting. A start is claimed by
  the earliest `Starting step` comment, so runs woken together start each step once. A
  coordinator summarised more than once hands off to a new session. The coordinator writes a
  **Plan:** (every step in run order, with its base and waits) once at the start, and
  executes by exception (Decision 0313-2): each step session comments `Step <id>: ready —
  <PR link> — touched outside: … — Deviation: …` on the record before marking its PR ready;
  with `Deviation: none`, or on a merge report, the coordinator takes a fast path and reads
  only the record; a deviation makes it check the later steps and replan or pause; blocked
  or failed always pauses. The
  `cascade-inbox` workflow closes the inbox PR and deletes its branch when the record's State
  is `done`. It paces on the usage limit instead of a cap
  (Decision 0221-2): when `create_session` is refused for it, the refused steps stay
  **Ready**, State becomes `paused on usage limit until <time>`, and one `send_later` into
  the coordinator session resumes it at the reset time the refusal names (or five hours
  later); any other refusal sets State `blocked` and tells the owner, with no retry loop. The
  coordinator and the step sessions run on Sonnet; a step whose spec says `**Model:** opus`
  runs on Opus, and design rounds stay on Opus.
- **Fully auto:** only when the owner says so (`/cascade auto`). The same coordinator, but
  it pulls from **every** ready step issue in Priority order. It keeps going on unblocked
  work while PRs wait for review, and stacks on an unmerged PR (at any depth) only when
  exactly one need is unmerged. It stops and notifies the owner when what remains needs a merge, a design
  round or the owner's answer. It never runs a design round.

### 5. Review
CI runs the required gates (`docs/process/quality-gates.md`), posts the Gate 1 metrics
comment, runs the Claude review, and captures the **showcase**: replays of each scenario as
a PR comment and on the site's Showcase tab. The owner reviews the diff and the showcase,
then merges. **The merge is Gate 2.**

### 6. Rework, routed by kind
- A defect, or a small change the owner asks for: the session that opened the PR fixes it
  on the same branch. It is woken by PR activity; it never polls. Once CI is green and
  every finding has a reply, it unsubscribes and ends; later rework comes from a session
  the owner starts on the PR. No session schedules fallback or backup check-ins.
- Feel or design feedback ("this should behave differently") becomes a `question` or
  `design` issue for the next round. The PR merges as specified, or the owner closes it.

### 7. Reflection
- **Slice review:** once a spec's steps are built, the owner starts `/review-slice #spec`
  (Decision 0278-1). It walks the slice's showcase against the spec, its declared
  behaviours (Decision 0275-1) and the truth beside them (Decision 0275-3), records
  `docs/reviews/NNNN-slug.md`, captures each finding the owner keeps, and triages those
  issues in the same session. It comes before the next design round, which reads it.
- **End of each slice:** when its last step issue closes, its milestone closes and a
  `playtest` issue opens with the showcase scenario, a link to its slice build (a playable
  package for Windows and Linux), the run lines and prompts (Decisions 0076-1, 0344-2).
  Every PR that changes the game also links its own playable packages in its showcase
  comment (Decision 0344-1). The owner's notes name the package and scenario played, go
  to `docs/playtests/` and feed the next round.
- **Agent playtester** (once H1 has a loop): plays the slice's scenarios headless through
  the command/perception API. Its runs appear as replay videos on the site's Playtests
  tab, with a report of what it learned and where it got stuck.
- **Devlog:** a fortnightly draft PR (`/devlog`) with a "what we learned" section.

## Branches, commits, PRs
- **Nothing lands on `main` directly.** Every change goes on a
  [Conventional Branch](https://conventionalbranch.org/) (`feature/`, `fix/`, `bugfix/`,
  `hotfix/`, `release/`, `chore/` + kebab-case). The prefix follows the diff: new
  capability → `feature/`; broken behaviour → `fix/`; tooling, process, docs → `chore/`.
  A cloud session's assigned `claude/…` branch is not one: branch from `main` and push
  that. `guard_git_branch.py` enforces this.
- **Stacked branches** (Decision 0221-3) are updated only by merging the base in, never by
  rebase or force-push, so the PRs above don't change or wake. One restack session per
  stack merges each base up from the bottom. The owner merges a stack bottom-up, each into
  `main`, never a PR into its base: `delete_branch_on_merge` then retargets the next PR to
  `main` and its `Closes #N` fires.
- Commits and PR titles follow [Conventional Commits](https://www.conventionalcommits.org/),
  and the type matches the diff (no `fix:` that adds an API). The changelog is generated
  from them.
- PRs use `.github/pull_request_template.md`: Summary, Spec, **Architecture** (the pattern
  adopted and why), Documentation, Rubric verdict.

## Human-only
Only the owner:
- merges a PR, or enables auto-merge
- authorises or supersedes a Decision
- closes an issue directly (a PR closes one with `Closes #N` when the owner merges it)
- changes repository settings, rulesets, secrets, labels or milestones (labels and
  milestones are `github-sync`'s job; a PR's own are `pr-filing`'s, Decision 0071-1)
- starts fully auto mode, and changes a cascade's standing rules

`.claude/hooks/guard_gh_api.py` and the deny list in `.claude/settings.json` enforce the
GitHub side of this.

## Numbering
A Decision or spec takes the number of the **GitHub issue that raised it**:
`docs/decisions/0042-tick-length.md`, `specs/0042-first-sighting.md`. When one issue gives
several Decisions, they are numbered `0042-1`, `0042-2`, and so on. Issue numbers are
unique, so there is no claiming race. Gaps in the sequence are normal.

## Hand-overs
The remote is the only shared memory. A hand-over exists once it is pushed: commits, a PR
(a draft if unfinished), and a hand-over comment saying what's done, what's next and what's
open (`/handoff`). Say another agent has taken the work only when you can give that
session's link.

Anything that should change how the next agent works goes in the repository, not in a
session's own memory: a standing rule goes in CLAUDE.md or a skill, a choice in a
Decision, an open question in an issue.

## Path to auto-merge
The CI Claude review leaves a verdict label. Once AI verdicts have matched the owner's
merges for a while, a Decision enables auto-merge by class (`docs:` and `chore:` first, then
steps) when every required check and both AI verdicts pass. Until then, the owner merges
everything.

## Related repositories
`Ludus-Montis/world-building` (the lore vault; Erden) and `Ludus-Montis/Abbrew` (the TTRPG
stats) are read-only references. A design session may attach them read-only. Anything
adopted is copied into Abhelm through a Decision and is never a build dependency
(Decision 0002-18).
