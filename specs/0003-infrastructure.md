---
spec_type: hybrid
issue: 3
status: ready
---

# Spec 0003: Project infrastructure

## Pre-mortem
- **Regret in a month:** gates that were never seen to fail, so they pass while checking
  nothing; or a pile of CI machinery before any game code exists to exercise it.
- **Riskiest assumption:** that the truth/belief split and determinism can be enforced
  mechanically (crate graph, lint, digest) rather than by review.
- **Cheapest test:** step 2's arch-check and lint, each run against a deliberately broken
  fixture before they are trusted. Step 1 and 2 come first; showcase and site come only
  after the headless runner has something to show.

## Context
Planned in the infrastructure session (Decisions 0002-1 to 0002-20). Architecture source:
`docs/design/08-architecture-implications.md`. Process: `docs/process/`. Reference
implementation for the ports: `Ludus-Montis/Breach` (`ci/github/`, `ci/showcase/`,
`tools/site/`, `.github/workflows/`), read-only.

Each step's PR follows `/implement-step`. A gate is trusted only after it has been seen to
fail: every check step includes a test or fixture that makes it fail for the right reason.

## Decisions
Decisions 0002-1 to 0002-20 (`docs/decisions/INDEX.md`).

## Steps

### Step 1: Workspace skeleton and base CI
**Needs:** none
**Touches:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`, `.gitignore`, `crates/`, `frontends/`, `xtask/`, `.github/workflows/ci.yml`, `.github/dependabot.yml`
**Pattern:** Cargo workspace with layered crates (ports and adapters: `abhelm-api` is the port, frontends are adapters). Alternatives: a single crate with modules (can't enforce the truth/belief split at compile time).
**Priority:** P0
**Commit type:** chore

Empty library crates `abhelm-sim`, `abhelm-perception`, `abhelm-api` and `abhelm-content`;
binary crates `abhelm-glyph` and `abhelm-headless` under `frontends/`; an `xtask` binary.
Pinned stable toolchain with rustfmt and clippy. `ci.yml` runs fmt, clippy `-D warnings`,
`cargo nextest run` and `cargo deny check`, with caching. No ECS, content format or engine
dependency (Decision 0002-14).

Scenarios:
- Given the workspace, when CI runs on a PR, then fmt, clippy, nextest and deny all run and
  pass.
- Given a file with a formatting error, when CI runs, then the fmt job fails. (Shown on a
  throwaway commit, then reverted.)
- Given `abhelm-glyph`, when its dependencies are listed, then it depends on `abhelm-api`
  and not on `abhelm-sim`.

Done when: CI green; one smoke test per crate. Then propose a cloud environment setup
script for the toolchain (environment tools).

### Step 2: Architecture gates
**Needs:** step 1
**Touches:** `xtask/src/arch_check.rs`, `xtask/src/size_check.rs`, `xtask/tests/`, `clippy.toml`, `crates/*/src/lib.rs` (lint attributes), `.github/workflows/ci.yml`
**Pattern:** Fitness functions (architecture rules as executable checks), with the dependency allow-list as a data table in the xtask. Alternatives: cargo-deny bans (can't express per-crate allow-lists); review only.
**Priority:** P0
**Commit type:** chore

`xtask arch-check` reads `cargo metadata` and fails when a crate depends on one outside its
allow-list (frontends → `abhelm-api` only; `abhelm-api` → perception, not sim internals,
per the design in 08). `clippy.toml` sets `disallowed-types` (std HashMap and HashSet) and
`too-many-lines-threshold = 40`, applied as deny in the sim, perception and api crates.
`xtask size-check` fails on a file over 300 lines in those crates.

Scenarios:
- Given a fixture workspace where a frontend depends on `abhelm-sim`, when arch-check runs,
  then it fails and names the edge.
- Given a `HashMap` in `abhelm-sim`, when clippy runs, then it fails.
- Given a 301-line file in `abhelm-sim`, when size-check runs, then it fails; in a frontend,
  it only reports.

Done when: `xtask/tests/` holds the three fixtures, red then green.

### Step 3: Coverage and Gate 1 metrics
**Needs:** step 1
**Touches:** `xtask/src/metrics.rs`, `xtask/tests/`, `.github/workflows/metrics.yml`
**Pattern:** Pipeline (collect → compare against a baseline → report), with the baseline as an artifact from `main`. Alternatives: a committed log (Decision 0002-9 rejects it).
**Priority:** P1
**Commit type:** chore

`cargo llvm-cov` with ≥ 90% overall and on changed lines for the sim, perception and api
crates. `xtask metrics` computes test count, coverage, clippy warning count and size-budget
violations, compares them with the latest `main` baseline, and fails on regression. One
sticky PR comment (marker `<!-- gate1-metrics -->`) is edited in place. On push to `main`,
the baseline and a history record are stored (artifact, or a `metrics` branch via a
data-only PR under Decision 0002-20) for the site.

Scenarios:
- Given a PR that removes a test without a reason, when metrics runs, then it fails and the
  comment names the drop.
- Given coverage in `abhelm-sim` below 90%, when metrics runs, then it fails.
- Given no change in metrics, when it runs twice, then the same comment is edited, not
  duplicated.

### Step 4: PR lint, Decisions and docs checks
**Needs:** step 1
**Touches:** `xtask/src/decisions.rs`, `xtask/src/docs_check.rs`, `xtask/tests/`, `.github/workflows/pr-lint.yml`, `.github/workflows/docs.yml`, `docs/decisions/INDEX.md`, `committed.toml`
**Pattern:** Fitness functions again, with the PR body parsed as a document of required sections. Alternatives: a commitlint Node toolchain (adds Node for one check).
**Priority:** P1
**Commit type:** chore

`pr-lint` checks: the PR title is a Conventional Commit; the head branch is a Conventional
Branch; commits pass `committed`; the PR body's `## Architecture` and `### Documentation`
sections are filled (the template's placeholder text counts as empty). `xtask decisions`
fails when a diff edits an existing Decision beyond rule 4 of `docs/decisions/README.md`,
or deletes one, and regenerates `INDEX.md`, failing when it differs. `xtask docs` checks that
`docs/index.md` links resolve and that no page under `docs/` is orphaned.

Scenarios:
- Given a PR titled "Update stuff", when pr-lint runs, then it fails.
- Given a PR body whose Architecture section is the template placeholder, then it fails.
- Given a diff that changes the Rationale of Decision 0002-3, when decisions runs, then it
  fails; given one that adds only a `> Superseded by` line, it passes.
- Given a new Decision not in INDEX.md, then it fails and prints the expected line.

### Step 5: GitHub sync and Project status
**Needs:** none
**Touches:** `ci/github/`, `.github/workflows/github-sync.yml`, `.github/workflows/project-status.yml`
**Pattern:** Idempotent reconciler (desired state from `specs/` and a label table, applied by creating only what is missing). Ported from Breach's `ci/github/`. Alternatives: manual labels and milestones (agents can't create them).
**Priority:** P1
**Commit type:** chore

On a push to `main` that changes `specs/`: the fixed labels (type, area, horizon,
`needs-triage`, `question`, `priority:p0`–`p3`, `raise-when:*`); a milestone per spec; a
sub-issue per `### Step` under the spec's parent issue (whose number names the spec, so
there is no separate parent to create); and closing step issues whose heading is gone.
project-status sets each PR's Status on the owner's Project through a GitHub App token, and
passes with a notice until the App is set up. Breach's fake-client tests are ported.

Scenarios:
- Given spec 0003 with 12 steps, when sync runs twice, then 12 sub-issues exist once each.
- Given a step heading removed, when sync runs, then its issue closes as not planned.
- Given no App secret, when project-status runs, then it passes with a notice.

### Step 6: Headless scenario runner and run harness
**Needs:** step 1, design round 1 (issue #4)
**Touches:** `frontends/abhelm-headless/`, `crates/abhelm-api/src/`, `scenarios/`, `tests/`
**Pattern:** Decided with design round 1: expected command pattern for inputs, plus a pure step function `(state, commands, seed) → state`.
**Priority:** P0 once design round 1 is done
**Commit type:** feat

`abhelm-headless <scenario>` loads a scenario file (seed, initial content, command script),
runs it to the end, and writes the end state, the event log and a digest. The harness gives
golden runs (`insta` snapshots of end states), a determinism digest (the same scenario
twice gives the same hash) and a swapped-order trial (creation order reversed agrees within
noise). The scenario format and entry contract follow design round 1's Decisions.

Scenarios:
- Given a scenario, when it runs twice, then the digests are equal.
- Given a golden snapshot and a change to an outcome, when tests run, then the snapshot
  test fails and shows the diff.
- Given a symmetric scenario with creation order swapped, then outcomes agree.

### Step 7: Glyph capture and showcase
**Needs:** step 6
**Touches:** `frontends/abhelm-glyph/`, `ci/showcase/`, `.github/workflows/showcase-capture.yml`
**Pattern:** Ported from Breach's showcase capture (render → encode → publish to a release → manifest), with ratatui's test backend as the renderer. Alternatives: asciinema recording (needs a terminal; less control over frames).
**Priority:** P1
**Commit type:** feat

On a PR that changes the game, every scenario in `scenarios/` is played headless through
the glyph frontend's renderer. Frames go to a WebM clip and four stills (first, key moment,
midpoint, last). Assets go to a monthly pre-release, and the PR's record and `manifest.json`
to a `showcase-index` pre-release. One PR comment (`<!-- showcase-capture -->`) shows the
stills and links the clips. The capture is advisory: a failure edits the comment and
leaves checks alone. Retention as in Breach.

Scenarios:
- Given a PR touching `crates/`, when capture runs, then the comment shows a row per
  scenario.
- Given a PR touching only `docs/`, then capture is skipped.
- Given a capture failure, then the comment says so and the PR's checks are unchanged.

### Step 8: Pages site
**Needs:** steps 3, 7
**Touches:** `tools/site/`, `.github/workflows/site-pages.yml`
**Pattern:** Static shell with tabs as folders (ported from Breach's `tools/site/`); data built in CI, never committed. Alternatives: a static-site generator (more tooling for little gain).
**Priority:** P1
**Commit type:** feat

GitHub Pages site with Showcase (from the manifest), Metrics (from step 3's history) and
Devlog (from `devlog/`) tabs. Deployed on push to `main` and dispatched by showcase
capture. The owner sets Pages source to GitHub Actions (issue #7).

Scenarios:
- Given an empty manifest, when the site builds, then the Showcase tab says there are no
  captures yet.
- Given a published capture, then its clip and stills appear under its PR.

### Step 9: Devlog and changelog generation
**Needs:** none
**Touches:** `cliff.toml`, `devlog/README.md`, `.github/workflows/release.yml`, `.claude/skills/devlog/`
**Pattern:** Template method (one drafting procedure; sources plug in: merged PRs, Decisions, showcase, event-log stories). Alternatives: free-form drafting (inconsistent entries).
**Priority:** P2
**Commit type:** chore

git-cliff config grouping Conventional Commits into Keep a Changelog sections. A `release`
workflow (manual or on milestone close) regenerates `CHANGELOG.md` through a PR.
`devlog/README.md` describes the entry format. The scheduled task (every fortnight) runs
`/devlog` and opens a draft PR. The task is created with the owner, since scheduled tasks
live on their account.

Scenarios:
- Given commits `feat: a` and `fix: b`, when git-cliff runs, then Added and Fixed entries
  appear.
- Given merged PRs since the last entry, when `/devlog` runs, then a draft cites each with a
  link.

### Step 10: Claude review in CI
**Needs:** step 4
**Touches:** `.github/workflows/claude-review.yml`, `.github/claude-review-prompt.md`
**Pattern:** Adapter around `anthropics/claude-code-action`, with the prompt pointing at `docs/process/quality-gates.md` and the rubric-judge criteria. Alternatives: in-session review only (Decision 0002-16 wants both).
**Priority:** P2
**Commit type:** chore

Review on `ready_for_review` and on `@claude` mentions. The review posts one comment and a
verdict label (`ai-review:approve` or `ai-review:changes`), the record that a future
auto-merge Decision will weigh. It needs the owner's App and secret (issue #7) and passes
with a notice without them.

Scenarios:
- Given a ready PR, when the workflow runs, then a single review comment and one verdict
  label are present.
- Given no secret, then the job passes with a notice.

### Step 11: Priority sync
**Needs:** step 5
**Touches:** `ci/github/priority_sync.py`, `ci/github/test_priority_sync.py`, `.github/workflows/priority-sync.yml`
**Pattern:** Idempotent reconciler from the Project (source of truth) to labels and spec lines, with a self-merging data-only PR (Decision 0002-20).
**Priority:** P2
**Commit type:** chore

On a schedule and on dispatch: read each issue's Priority from the Project, set the
matching `priority:pN` label, and rewrite `**Priority:**` lines in `specs/` through a PR
touching only those lines. The PR merges itself when its check confirms that nothing else
changed.

Scenarios:
- Given a step issue set to P1 on the Project, when sync runs, then it has `priority:p1` and
  the spec line says P1.
- Given a PR from the sync that touches anything but Priority lines, then its check fails
  and it doesn't merge.

### Step 12: Playtests tab and playtester replays
**Needs:** steps 7, 8
**Touches:** `ci/showcase/`, `tools/site/`, `.github/workflows/playtest-capture.yml`
**Pattern:** Reuses the showcase pipeline with a different scenario source (the playtester's recorded command scripts).
**Priority:** P3 (activates once H1 has a playable loop)
**Commit type:** feat

The agent playtester's runs are saved as command scripts and replayed through the capture
pipeline into a Playtests tab, each with its report (what it learned, where it got stuck).

Scenarios:
- Given a recorded playtest script, when capture runs, then its clip and report appear on
  the Playtests tab.

## Built
<none yet>
