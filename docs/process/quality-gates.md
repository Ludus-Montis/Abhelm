# Quality gates

What "done" means for a change, and what checks it. **The rule:** if a machine can check
it, CI, a hook or a GitHub setting does. AI review covers only what needs judgement
(Decision 0002-2).

Status column: **live** = enforced today; **step N** = built by that step of
`specs/0003-infrastructure.md`.

## Mechanical (CI, hooks, settings)
| Check | Tool | Status |
|---|---|---|
| Format | `cargo fmt --check` (+ rustfmt after each agent edit) | step 1 (hook live) |
| Lint | `cargo clippy --all-targets --locked -- -D warnings`, with workspace `[lints]`: `unsafe_code` forbidden, `clippy::pedantic`, generic names disallowed (Decision 0009-3) | step 1 |
| No panics in sim/perception/api | clippy deny `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented`, `dbg_macro`, `print_*`, `float_cmp` (tests exempt); `missing_docs` in `abhelm-api` | live |
| Tests | `cargo nextest run --locked` in CI; locally only the test being written | step 1 (hook live) |
| Doc tests and rustdoc | `cargo test --doc`; `RUSTDOCFLAGS=-D warnings cargo doc --no-deps` | step 1 |
| Dependency hygiene | `cargo-deny` (licences, advisories, bans), `cargo machete` (unused deps), Dependabot | step 1 |
| Security advisories on `main` | Daily `cargo deny check advisories`; keeps one `security` issue (`ci/security/`) | live |
| Spelling, TOML | `typos`; `taplo fmt --check` | step 1 |
| Python and workflows | `ruff` + unittest for `.claude/hooks/` and `ci/`; `actionlint` | step 1 (tests live locally) |
| Overflow | `overflow-checks = true` in the release profile | step 1 |
| Units in the API | `xtask api-units`: no bare float public fields in `abhelm-api` (Decision 0009-2) | live |
| Names in the glossary | `xtask glossary` (advisory): public item name words in the api and perception sources (not their tests) not in the glossary's Term or In code column, in the job summary and one PR comment (`docs.yml`, Decision 0009-1) | live |
| Mutation testing | `cargo-mutants` on the sim, perception and api crates (`.cargo/mutants.toml`): nightly on `main`, and on the changed code of a PR labelled `mutants`, as an advisory sticky comment (`ci/mutants/`) | step 13 |
| Local pre-commit | `.pre-commit-config.yaml`: fmt, clippy, typos, taplo, ruff, hook tests, commit message, branch name (Decision 0009-5) | step 1 |
| Agent stops green | Claude `Stop` hook: fmt and clippy on crates with changed `.rs` files | live (inactive until the workspace exists) |
| Truth/belief split | `xtask arch-check`: crate dependency allow-list (frontends → `abhelm-api` only; a new crate needs an `ALLOW_LIST` entry in `xtask/src/arch_check.rs`) | live |
| Truth sidecar kept out | `xtask truth-feature`: no frontend and not the api enable `showcase-truth` (`cargo tree -e features`; Decision 0275-3) | live |
| No unordered iteration in sim | clippy `disallowed_types` (HashMap/HashSet) in sim crates | live |
| Size | `clippy::too_many_lines` (40) + `xtask size-check` (300-line files), sim/perception/api crates | live |
| Coverage | `cargo llvm-cov` ≥ 90% per crate and on changed lines, sim/perception/api crates (`xtask metrics`) | live |
| Gate 1 trend | `xtask metrics` (`metrics.yml`): tests, coverage, warnings, size vs `main`; sticky PR comment; fails on regression unless the PR body has a `Metrics drop: <reason>` line | live |
| Conventional commits, branch, PR title | `pr-lint.yml`: `xtask pr-lint` (title, branch) and `committed` (each commit) | live |
| Architecture and Documentation filled | `xtask pr-lint` fails when the PR body's `## Architecture` or `### Documentation` is empty or the template placeholder; a PR Dependabot opened on its `dependabot/` branch is exempt (Decision 0002-20) | live |
| PR filed: labels and milestone | `pr-filing.yml`: `ci/github/pr_filing.py` inherits the closing issues' labels and milestone, adds a type from the title and areas from the paths, and fails an unfileable PR (Decision 0071-1) | live |
| Decisions append-only, index current | `xtask decisions` (`docs.yml`): against the PR base, no Decision edited beyond its superseded line or deleted; `INDEX.md` is generated (it prints the expected index) | live |
| Docs index, no orphans | `xtask docs` (`docs.yml`): `docs/index.md` links resolve; every page under `docs/` is reachable from it | live |
| Golden runs | `insta` snapshots: scenario (seed + commands) → end state | step 6 |
| Determinism digest | same scenario twice → same hash | step 6 |
| Order independence | swapped-order scenario trial | step 6 |
| Content valid | `xtask content-check` | with the first content |
| Bounded scaling | benchmark on label/schedule (issue #6) | later |
| Agent guardrails | `.claude/hooks/`: GitHub owner actions, full-suite runs, commits/pushes to main | live |
| `main` protected | ruleset: PR, required checks, squash, linear history (issue #7) | owner |

Thresholds apply to the sim, storage, perception and api crates. Frontends, tools and
spikes are reported but don't fail (Decision 0093-1, superseding 0002-12). Changing a threshold needs a Decision.

Property tests (`proptest`) are the standard for rules (`docs/process/sim-rules.md`).

## Judgement (AI review)
- **`step-reviewer`** agent (in session, before the PR is marked ready): the diff against
  its step. It checks scope, spec fidelity, that each Given/When/Then has a test, and the
  Documentation block.
- **`rubric-judge`** agent (in session, after the reviewer approves): architecture-pattern
  fit, general rule over special case, order independence, bounded work, and Decision
  fidelity. Its JSON goes in the PR body.
- **Claude review in CI** (`claude-review` workflow): an independent review when a PR is
  marked ready, against `.github/claude-review-prompt.md` (these gates and the rubric-judge
  criteria). It leaves one sticky comment and one verdict label, `ai-review:approve` or
  `ai-review:changes`, the record a future auto-merge Decision will weigh. `@claude` on
  issues and PRs answers the mention. Without the owner's secret, both pass with a notice.

## Architecture pattern: required
Every spec step has a `**Pattern:**` line, and every PR has an `## Architecture` section.
Both name the pattern the change adopts (e.g. command, event sourcing, state machine,
strategy, observer, data-driven table, arena/ECS), why it fits, and the alternatives
considered. "None: a plain function" is a valid answer when it is true. `pr-lint` checks
the section is filled; `rubric-judge` judges whether the pattern fits (Decision 0002-17).

## Test-first
For a change with behaviour, the Given/When/Then scenario is written first as a test.
Watch it fail for the right reason, then implement to green, then refactor. A test that
passes before the implementation exists tests nothing. Coverage is a floor: a test that
asserts nothing is a smell, not a pass.

Policy and docs changes have no behaviour and need no test. Tooling that enforces a policy
does.

## Gate 1 and Gate 2
- **Gate 1** (mechanical trend) is computed by CI on every PR and posted as one sticky
  comment. No committed log file. History is kept on merge for the site and the devlog
  (Decision 0002-9).
- **Gate 2** (qualitative) is the owner's review and merge, made with the PR's showcase
  (Decision 0002-10). An agent never judges whether its own change was an improvement.
