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
Decisions 0002-1 to 0002-20 and 0009-1 to 0009-5 (`docs/decisions/INDEX.md`).

## Steps

### Step 1: Workspace skeleton and base CI
**Needs:** none
**Touches:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.typos.toml`, `taplo.toml`, `.pre-commit-config.yaml`, `ruff.toml`, `.gitignore`, `crates/`, `frontends/`, `xtask/`, `.github/workflows/ci.yml`, `.github/dependabot.yml`
**Pattern:** Cargo workspace with layered crates (ports and adapters: `abhelm-api` is the port, frontends are adapters). Alternatives: a single crate with modules (can't enforce the truth/belief split at compile time).
**Priority:** P0
**Commit type:** chore

Empty library crates `abhelm-sim`, `abhelm-perception`, `abhelm-api` and `abhelm-content`;
binary crates `abhelm-glyph` and `abhelm-headless` under `frontends/`; an `xtask` binary.
Pinned stable toolchain with rustfmt and clippy. No ECS, content format or engine
dependency (Decision 0002-14).

Quality baseline (Decisions 0009-1, 0009-3, 0009-4, 0009-5):
- Workspace `[lints]`, inherited by every crate (`[lints] workspace = true`):
  `unsafe_code = "forbid"`, and `clippy::pedantic` at warn with a commented allow-list.
- `clippy.toml`: `disallowed-names` (the glossary's banned list) and the test allowances
  (`allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`,
  `allow-indexing-slicing-in-tests`).
- `[profile.release] overflow-checks = true`.
- `ci.yml`, every cargo call `--locked`, with caching:
  - fmt
  - clippy `-D warnings`
  - `cargo nextest run`
  - `cargo test --doc`
  - `RUSTDOCFLAGS=-D warnings cargo doc --no-deps`
  - `cargo deny check`, `cargo machete`
  - `typos`, `taplo fmt --check`
  - a `tooling` job: `ruff check` plus the unittests for `.claude/hooks/` (and `ci/` once
    it exists), and `actionlint`
- `.pre-commit-config.yaml`:
  - on pre-commit: fmt, clippy, typos, taplo, ruff, and the hook unittests when
    `.claude/hooks/` changes
  - on commit-msg: `committed` and a branch-name check
  - the environment setup script already runs `pre-commit install` once this file exists

Scenarios:
- Given the workspace, when CI runs on a PR, then fmt, clippy, nextest and deny all run and
  pass.
- Given a file with a formatting error, when CI runs, then the fmt job fails. (Shown on a
  throwaway commit, then reverted.)
- Given `abhelm-glyph`, when its dependencies are listed, then it depends on `abhelm-api`
  and not on `abhelm-sim`.
- Given a function named `helper` or an `unsafe` block in any crate, when clippy runs, then
  it fails. (Throwaway commits, then reverted.)
  (Built: clippy's `disallowed-names` checks bindings only, so item and file names are
  checked by `cargo xtask banned-names`, run in the clippy job and pre-commit; #15.)
- Given a misspelt word in a doc comment, when typos runs, then it fails.
- Given a broken intra-doc link, when the doc job runs, then it fails.
- Given an unused dependency, when machete runs, then it fails.
- Given a staged `.rs` file with bad formatting, when committing locally, then pre-commit
  stops the commit.

Done when: CI green; one smoke test per crate. Then propose a cloud environment setup
script for the toolchain (environment tools).

### Step 2: Architecture gates
**Needs:** step 1
**Touches:** `xtask/src/arch_check.rs`, `xtask/src/size_check.rs`, `xtask/src/api_units.rs`, `xtask/tests/`, `clippy.toml`, `crates/*/Cargo.toml` (lint tables), `.github/workflows/ci.yml`
**Pattern:** Fitness functions (architecture rules as executable checks), with the dependency allow-list as a data table in the xtask. Alternatives: cargo-deny bans (can't express per-crate allow-lists); review only.
**Priority:** P0
**Commit type:** chore

`xtask arch-check` reads `cargo metadata` and fails when a crate depends on one outside its
allow-list (frontends → `abhelm-api` only; `abhelm-api` → perception, not sim internals,
per the design in 08; since Decision 0039-1, `abhelm-api` → quantities only and
perception → sim and api). `clippy.toml` sets `disallowed-types` (std HashMap and HashSet) and
`too-many-lines-threshold = 40`, applied as deny in the sim, perception and api crates.
`xtask size-check` fails on a file over 300 lines in those crates.

The panic policy (Decision 0009-3) applies to the same three crates, in their lint
tables:
- deny `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented`,
  `dbg_macro`, `print_stdout`, `print_stderr` and `float_cmp`
- warn `allow_attributes`, so exemptions use `#[expect(…, reason)]`
- `missing_docs` denied in `abhelm-api`

`xtask api-units` (Decision 0009-2) fails on a public field of type `f32`/`f64` in
`abhelm-api`. It parses the crate with `syn`.

Scenarios:
- Given a fixture workspace where a frontend depends on `abhelm-sim`, when arch-check runs,
  then it fails and names the edge.
- Given a `HashMap` in `abhelm-sim`, when clippy runs, then it fails.
- Given a 301-line file in `abhelm-sim`, when size-check runs, then it fails; in a frontend,
  it only reports.

- Given `.unwrap()` in non-test code in `abhelm-sim`, when clippy runs, then it fails; in a
  `#[test]`, it passes.
- Given `pub depth: f32` on an `abhelm-api` struct, when api-units runs, then it fails;
  `pub depth: Metres` passes.

Done when: `xtask/tests/` holds the fixtures, red then green.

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

A reason is a PR body line `Metrics drop: <reason>`; it lets any regression against the
baseline pass (named in the comment), but never coverage under the 90% threshold, which
changes only by a Decision. Coverage is enforced per crate, so the three crates together
are too. *(Settled while building step 3, which the spec left open; the owner may revise.)*

### Step 4: PR lint, Decisions and docs checks
**Needs:** step 1
**Touches:** `xtask/src/decisions.rs`, `xtask/src/docs_check.rs`, `xtask/src/glossary.rs`, `xtask/tests/`, `.github/workflows/pr-lint.yml`, `.github/workflows/docs.yml`, `docs/decisions/INDEX.md`, `committed.toml`
**Pattern:** Fitness functions again, with the PR body parsed as a document of required sections. Alternatives: a commitlint Node toolchain (adds Node for one check).
**Priority:** P1
**Commit type:** chore

`pr-lint` checks: the PR title is a Conventional Commit; the head branch is a Conventional
Branch; commits pass `committed`; the PR body's `## Architecture` and `### Documentation`
sections are filled (the template's placeholder text counts as empty). `xtask decisions`
fails when a diff edits an existing Decision beyond rule 4 of `docs/decisions/README.md`,
or deletes one, and regenerates `INDEX.md`, failing when it differs. `xtask docs` checks that
`docs/index.md` links resolve and that no page under `docs/` is orphaned.
`xtask glossary` (Decision 0009-1, advisory) lists the public items of `abhelm-api` and
`abhelm-perception` whose name words don't appear in `docs/reference/glossary.md`'s terms
or "In code" column. It reports them in the job summary and a PR comment, and doesn't fail
the build.

Scenarios:
- Given a PR titled "Update stuff", when pr-lint runs, then it fails.
- Given a PR body whose Architecture section is the template placeholder, then it fails.
- Given a diff that changes the Rationale of Decision 0002-3, when decisions runs, then it
  fails; given one that adds only a `> Superseded by` line, it passes.
- Given a new Decision not in INDEX.md, then it fails and prints the expected line.
- Given a new public type `CreatureManager` in `abhelm-api`, when glossary runs, then it
  reports `Manager` as not in the glossary (and clippy's disallowed names don't catch
  compound names, which is why this check exists).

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
**Needs:** step 1, spec 0004 steps 6 and 7 (design round 1, issue #4)
**Touches:** `frontends/abhelm-headless/`, `crates/abhelm-api/src/`, `scenarios/`, `tests/`
**Pattern:** Expected command pattern plus a step function `(state, commands) → state` with the seed in the state, as built by spec 0004 steps 6–7 (Decisions 0004-5, 0004-8). Alternatives: in Decision 0004-5.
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

Settled while building (owner, Decision 0026-1): the launcher is its own crate,
`crates/abhelm-scenario` (the composition root); `xtask arch-check` lets only a frontend
binary's root file name it. The scenario format is interim JSON
`{ seed, actors: [{ wait }], script: [{ tick, command }], last_tick }`. The harness tests
live in `crates/abhelm-scenario/tests/` (the workspace root has no package for a
top-level `tests/`). This step also touches `xtask/src/arch_check.rs`, `xtask/src/main.rs`
and their tests, and `Cargo.toml`; it leaves `crates/abhelm-api/src/` untouched, since
`CommandScript::run` already drives the port.

### Step 7a: Glyph capture
**Split at build:** step 7 was over the size limit (a renderer plus the ported CI), so it
was split: 7a is the glyph frontend's capture, 7b the showcase in CI. 7a was built under
step 7's issue (#27).
**Needs:** step 6
**Touches:** `frontends/abhelm-glyph/`, `crates/abhelm-scenario/src/` (a `start` entry), `crates/abhelm-api/src/lib.rs` (re-exports `Tick`, `Ticks`)
**Pattern:** The render step of Breach's showcase capture, with ratatui's test backend as the renderer: a pure view (`screen::draw`, advance → cells) and a rasteriser (cells → PPM through an 8×8 bitmap font), driven by the command script on `dyn Port`. Alternatives: asciinema recording (needs a terminal; less control over screens); an image crate and a TTF font (more dependencies, for no sharper text at this size).
**Priority:** P1
**Commit type:** feat

`abhelm-glyph capture <scenario> <out>` plays the scenario's command script on the port,
advancing to every 33rd tick (about 30 screens a second of play) and to each command's
tick. It draws a screen at each 33rd tick and the last, and writes it as
`screen<NNNNNNNN>.ppm` (1280×720). `capture.json` names the scenario, seed, last tick,
screen count, the last screen's text and the four capture moments, as screen indices:
`first`, `key` (the first screen on or after the script's last command, `null` without
one), `midpoint` and `last`.

Scenarios:
- Given the two-wolves scenario, when captured, then there is a screen per 33 ticks plus
  the first, and `capture.json` names the four moments.
- Given its last screen, then it shows the clock and why the advance stopped.
- Given a missing scenario file, then capture fails, naming it.

Settled while building (no owner question, flagged in the PR): the key moment is the
script's last command, the one general rule that needs no perceived view; the screen
step is 33 ticks; a frontend names `Tick` and `Ticks` through `abhelm-api`'s re-export,
since arch-check lets it depend only on the port and the launcher.

### Step 7b: Showcase capture in CI
**Split at build:** the second half of step 7 (see 7a).
**Note from 7a:** the `key` capture moment is the script's last command, a stand-in until
spec 0137 fills the perceived view (for two-wolves it equals `first`). Revisit it then.
**Needs:** step 7a; spec 0075 step 2
**Touches:** `ci/showcase/`, `.github/workflows/showcase-capture.yml`
**Pattern:** Ported from Breach's showcase capture (render → encode → publish to a release → manifest); the render is 7a's `abhelm-glyph capture`, encoded by `ffmpeg` from its PPM screens. Alternatives: asciinema recording (needs a terminal; less control over frames).
**Priority:** P1
**Commit type:** feat

On a PR that changes the game, every scenario in `scenarios/` is played headless through
the glyph frontend's renderer. Frames go to a WebM clip and four stills (first, key moment,
midpoint, last). Assets go to a monthly pre-release, and the PR's record and `manifest.json`
to a `showcase-index` pre-release. One PR comment (`<!-- showcase-capture -->`) shows the
stills and links the clips. The capture is advisory: a failure edits the comment and
leaves checks alone. Retention as in Breach.

Amended by design round #75: capture fetches `abhelm-headless` and `abhelm-glyph` from
the binary store (spec 0075, Decision 0075-1) instead of building them. Each PR's manifest
record carries its `milestone`, `areas` (its `area:*` labels) and `type` (from the title),
refreshed when the PR closes (Decision 0075-2). Until spec 0137 fills the perceived view,
frames show only the clock and why each advance stopped: the owner chose to build capture
now, sparse.

Scenarios:
- Given a PR touching `crates/`, when capture runs, then the comment shows a row per
  scenario.
- Given a PR touching only `docs/`, then capture is skipped.
- Given a capture failure, then the comment says so and the PR's checks are unchanged.

### Step 8: Pages site
**Needs:** steps 3, 7b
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
- Given a published capture, then its clip and stills appear under its PR, grouped under
  the PR's milestone (Decision 0075-2); a PR with no milestone is under "Unfiled".
- Given an area or type filter, then only PRs with that `area:*` label or type are shown.

### Step 9: Devlog and changelog generation
**Needs:** none
**Touches:** `cliff.toml`, `devlog/README.md`, `.github/workflows/release.yml`, `.claude/skills/devlog/`
**Pattern:** Template method (one drafting procedure; sources plug in: merged PRs, Decisions, showcase, event-log stories). Alternatives: free-form drafting (inconsistent entries).
**Priority:** P2
**Commit type:** chore

git-cliff config grouping Conventional Commits into Keep a Changelog sections. A `release`
workflow (manual or on milestone close) regenerates `CHANGELOG.md` through a PR.
`devlog/README.md` describes the entry format. The scheduled task (daily since Decision 0135-1; first every fortnight) runs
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
**Needs:** steps 7b, 8
**Touches:** `ci/showcase/`, `tools/site/`, `.github/workflows/playtest-capture.yml`
**Pattern:** Reuses the showcase pipeline with a different scenario source (the playtester's recorded command scripts).
**Priority:** P3 (activates once H1 has a playable loop)
**Commit type:** feat

The agent playtester's runs are saved as command scripts and replayed through the capture
pipeline into a Playtests tab, each with its report (what it learned, where it got stuck).

Scenarios:
- Given a recorded playtest script, when capture runs, then its clip and report appear on
  the Playtests tab.

Settled while building (the step was silent; a cascade session, so the owner can change it
in review): a playtest script is `playtests/<name>.json` (the scenario format) and its report
`playtests/<name>.md` beside it; `playtest-capture.yml` runs on a push to `main` touching
`playtests/` and by hand, replays every script and replaces the playtest record
(`playtests.json` on the pre-release `playtests`) whole, keeping only the last replay of each.
The assets let go are those the last record names and the new one doesn't, so retention
relies on that record; a run is never cancelled mid-publish. If a record is ever lost, the
release's stray assets are cleared by hand (or by listing the release, if that becomes
needed).

### Step 13: Mutation testing
**Needs:** step 1
**Touches:** `.github/workflows/mutants.yml`, `.cargo/mutants.toml`
**Pattern:** Scheduled advisory job with a sticky PR comment (same shape as Gate 1). Alternatives: per-PR blocking (too slow), local only (forgotten).
**Priority:** P2
**Commit type:** chore

`cargo-mutants` runs on the sim, perception and api crates (Decision 0009-4):
- **nightly** on `main`: the whole of those crates, with results kept for the Metrics tab
- **on a PR labelled `mutants`**: only changed code (`--in-diff`), with one sticky comment
  (`<!-- mutants -->`) listing missed mutants by file and line

It is advisory: it never fails a PR. A missed mutant is a test that runs code without
asserting on its result. The comment says so, and links the line.

Scenarios:
- Given a function whose result no test asserts, when mutants runs on its PR, then the
  comment lists the surviving mutant.
- Given the label is absent, then the PR job doesn't run.

## Built
- Step 1: workspace skeleton and base CI (#16).
- Step 2: architecture gates: `xtask arch-check`, `size-check`, `api-units`; strict lint tables in sim, perception and api (#46).
- Step 3: Gate 1 metrics: `xtask metrics`, `metrics-comment` and `metrics.yml` (coverage, sticky comment, `main` baseline artifact).
- Step 4: PR lint, Decisions and docs checks: `xtask pr-lint`, `decisions`, `docs`, `glossary` (advisory); `pr-lint.yml`, `docs.yml`; generated `INDEX.md`.
- Step 6: headless runner and run harness: the launcher `abhelm-scenario` (`Scenario`, `run`, `RunRecord`), `abhelm-headless <scenario> [out]` writing `snapshot.json`, `event-log.json`, `digest.txt`; golden runs (`insta`), the determinism digest and the swapped-order trial in `crates/abhelm-scenario/tests/`; arch-check's launcher role (Decision 0026-1).
- Step 7a: glyph capture: `abhelm-glyph capture <scenario> <out>` (screens as PPM, `capture.json` with the capture moments); the launcher's `start`; `abhelm-api` re-exports `Tick`, `Ticks`.
- Step 7b: showcase capture in CI: `.github/workflows/showcase-capture.yml` and `ci/showcase/` (`is_game_change.py`, `capture.sh`, `entry.py`, `manifest.py` with the showcase category, `index.sh`, `comment.py`, `post_comment.sh`); binaries from the binary store.
- Step 8: Pages site: `tools/site/` (`build.py`, `page.py`, `showcase_tab.py` with a page per filter, `metrics_tab.py`, `devlog_tab.py`, `fetch_metrics.sh`) and `.github/workflows/site-pages.yml`; showcase capture dispatches it.
- Step 5: GitHub sync and Project status (`ci/github/`, `github-sync`, `project-status`)
- Step 9: `cliff.toml`, `.github/workflows/release.yml`, `devlog/README.md`, `.claude/skills/devlog/devlog_entry.py` (#12)
- Step 10: Claude review in CI (`claude-review` workflow, `.github/claude-review-prompt.md`, `ci/review/`; verdict labels `ai-review:approve` / `ai-review:changes`).
- Step 11: Priority sync (`ci/github/priority_sync.py`, `priority-sync`)
- Step 12: Playtests tab and playtester replays: `playtests/`, `.github/workflows/playtest-capture.yml`, `ci/showcase/playtest_record.py` (the playtest record), `capture.sh` and `entry.py prefix` take another scenario source and label, `tools/site/playtests_tab.py`.
- Step 13: mutation testing (`.cargo/mutants.toml`, `mutants` workflow, `ci/mutants/`).
