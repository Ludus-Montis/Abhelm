---
spec_type: hybrid
issue: 344
status: draft
---

# Spec 0344: Playable builds

CI packages every frontend from the binary store into a zip the owner downloads and runs
on Windows or Linux, with no toolchain or checkout (Decision 0344-1). Each PR that changes
the game links its packages beside its showcase. Each slice gets a lasting build that its
playtest issue and the site link (Decision 0344-2). The sim always runs in the player's
client; a web build waits for #342 (Decision 0344-3, #355). Every package and release
carries a semantic version (Decision 0344-4).

## Pre-mortem
- **Regret in a month:** any of four, all named by the owner:
  - packaging tied to the glyph frontend, redone when #342 picks a view;
  - a build that passes CI but fails on the owner's machine (content not found,
    SmartScreen, the terminal);
  - a runner-minute bill for builds nobody plays;
  - playtest notes that can't say what was played.
- **Versioned from the start (owner):** every package carries a semantic version, so a
  playtest note names what was played. Versioning is step 1, before the first package.
- **Riskiest assumption:** a binary downloaded from GitHub runs as-is on the owner's
  Windows machine: no toolchain, no checkout, and nothing worse than SmartScreen's
  "unknown publisher" prompt.
- **Cheapest test:** steps 2 and 3. Step 2 is the Windows key in the store, a small
  change. Step 3 makes a package on demand. The owner downloads it, runs a scenario
  through `abhelm-headless` on Windows, and records the result on the step's PR. Steps 5
  to 8 need step 3, so nothing links a build before the owner has run one.

## Context
**The player can now:** download a zip from a PR's showcase comment, a playtest issue or
the site, unzip it, and run any scenario on Windows or Linux without building from source.

- #344 raised it: slices are now meant to be playable (#341, #343), and a playable slice
  the owner can't easily run is not much use.
- The binary store (Decision 0075-1, `ci/binaries/`) already builds release
  `abhelm-headless` and `abhelm-glyph` for Linux, keyed by every build input and target.
  Both binaries read `content/` from the working directory today.
- Showcase capture (`showcase-capture.yml`, `ci/showcase/`) already runs on each
  same-repository PR that changes the game. It keeps one comment and one record
  (`pr-<N>.json`) per PR, and prunes the `showcase-YYYY-MM` pre-releases by a retention
  rule. The site's Showcase tab (`tools/site/showcase_tab.py`) reads its manifest.
- This spec is infrastructure, not a slice: it ends in no showcase scenario and declares
  no behaviours. What it delivers is checked by the owner running a package (step 3) and
  by the tests named in each step.
- No interactive frontend exists until #341's loop. Until then a package runs scenarios
  headless and records captures. Showing the build stamp on screen is #356, for the #341
  round. Drawing in the Windows terminal is #341's concern too.

## Decisions
- [0344-1](../docs/decisions/0344-1-playable-package.md): a playable package is built from the binary store for Windows and Linux
- [0344-2](../docs/decisions/0344-2-where-playable-builds-are-published.md): PR builds go beside the showcase; each slice gets a lasting build (supersedes 0076-1)
- [0344-3](../docs/decisions/0344-3-sim-runs-in-the-client.md): the sim runs in the player's client, never on a game server
- [0344-4](../docs/decisions/0344-4-semantic-versions.md): builds carry a semantic version; a release tags it and carries its builds (supersedes 0076-2)

## Qualitative questions
- **General rule:** every frontend binary is packaged, for every target in one list.
  Every scenario gets a run line. No frontend or scenario is named.
- **Order independence:** a package's bytes depend only on the store zip, the commit's
  `content/` and `scenarios/`, and the stamp. Files are added in sorted order with fixed
  timestamps, so the order of inputs never changes the zip or its checksum.
- **Bounded work:** packaging runs once per showcase capture (one per push to a
  game-changing PR) and once per closing spec milestone. Each run packages a fixed list of
  targets. Storage is bounded by the showcase retention, plus one pair per slice.
- **Truth/belief:** a package holds the same binaries and content as a source build. The
  build stamp is build facts, not world truth. No frontend gains access to the sim.

## Steps

### Step 1: The next version, from the commits
**Needs:** none
**Touches:** `cliff.toml`, `ci/test_cliff_config.py`, `ci/release/version.py`, `ci/release/test_version.py`, `ci/release/README.md`, `.github/workflows/release.yml`
**Pattern:** *Derived value* from one source: the next version is computed from the
Conventional Commits since the last `v*` tag by git-cliff's bump rules (`[bump]` in
`cliff.toml`), never typed into two places. `version.py` wraps it: `next_version()` and
`build_version(kind, short_sha)`. `release.yml` uses `next_version()` when no version is
given, and its changelog PR also sets the workspace version in `Cargo.toml` (and
`Cargo.lock`). Alternatives: a version typed by hand each time (the old way; drifts from
the commits); `cargo-release` or `release-please` (third-party, outside the Actions policy,
and a second changelog tool beside git-cliff, Decision 0002-8).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the last tag `v0.2.0` and only `fix:` commits since, then the next version is
  `0.2.1`.
- Given a `feat:` commit since `v0.2.0`, then the next version is `0.3.0`; given a breaking
  change (`!` or `BREAKING CHANGE`) before 1.0, then also `0.3.0`, never `1.0.0`.
- Given no `v*` tag yet, then the next version is the workspace version, `0.1.0`.
- Given a build between releases at commit `abc1234` with next version `0.3.0`, then its
  version is `0.3.0-dev+abc1234`; for a release it is `0.3.0`.
- Given `release.yml` run with no version, then its PR's `CHANGELOG.md` heading and the
  workspace version in `Cargo.toml` are both the next version.

Done when: `ci/release/test_version.py` and `ci/test_cliff_config.py` are green.

### Step 2: The Windows target in the binary store
**Needs:** none
**Touches:** `ci/binaries/store.sh`, `ci/binaries/test_store.py`, `ci/binaries/README.md`, `.github/workflows/binary-store.yml`, `rust-toolchain.toml`
**Pattern:** *Strategy per target* inside the existing *content-addressed store*. A host
target builds natively; a known cross target (`x86_64-pc-windows-gnu`) builds with
`--target` and the mingw-w64 linker. The store key already names the target, so no
key changes. Alternatives: a `windows-latest` runner (about twice the minutes and a cold
build); `cargo-xwin` for MSVC (downloads Microsoft's SDK and needs a licence accepted);
a second store (duplicates fetch, upload and prune).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the target `x86_64-pc-windows-gnu` on a Linux host, when `store.sh fetch` misses,
  then it builds with that target and stores `abhelm-headless.exe` and `abhelm-glyph.exe`
  under that target's key.
- Given a target that is neither the host's nor a known cross target, then `store.sh`
  refuses it, naming the targets it accepts.
- Given a push to `main` that changes a build input, when `binary-store.yml` runs, then it
  fills the key for both the Linux and the Windows target.
- Given `rust-toolchain.toml`, then it lists `x86_64-pc-windows-gnu` among its targets,
  so the pinned toolchain installs it (the file is a build input, so the key changes).

Done when: `ci/binaries/test_store.py` is green and the Windows key appears in the
`binary-store` pre-release after the merge.

### Step 3: A playable package, built on demand
**Needs:** step 1, step 2
**Touches:** `ci/builds/package.py`, `ci/builds/test_package.py`, `ci/builds/README.md`, `.github/workflows/playable-build.yml`
**Pattern:** *Assembler* as a pure function: `package(store_zip, tree, stamp) -> zip`,
deterministic (sorted entries, fixed timestamps). A thin workflow shell fetches inputs,
calls it, and uploads. A dispatch (`workflow_dispatch` with a commit) is the owner's
first way to get one. Alternatives: packaging inline in each workflow (three copies of
one rule); `cargo-dist` or similar (a third-party action outside the Actions policy,
and it rebuilds instead of using the store).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a store zip with any set of binaries, when packaged, then the package holds every
  one of them: the package assumes no particular frontend.
- Given a commit, then the package holds its `content/` and `scenarios/`, a `build.json`
  (version, commit, store key, target, and the PR or spec, or `dispatch`) and a `README.txt` with
  one run line per scenario for the target's shell (`.\abhelm-headless.exe
  scenarios\<name>.json` on Windows), plus a note on SmartScreen's "Run anyway".
- Given the same inputs listed in a different order, when packaged twice, then the two
  zips are byte-identical.
- Given packages for both targets, then `SHA256SUMS` lists each, and the name is
  `abhelm-<version>-<target>.zip`, the version's `+` written as `_` in the file name
  (`abhelm-0.3.0-dev_abc1234-x86_64-pc-windows-gnu.zip`).
- Given a dispatch with a commit, when `playable-build.yml` runs, then it fetches both
  targets from the store, packages them, attests each with
  `actions/attest-build-provenance` (pinned by SHA), and uploads them with `SHA256SUMS`
  to a pre-release `build-dispatch-<short-sha>`.

Note (step 4): `running_content_root` uses the executable's path as given, not canonicalised,
so a symlinked executable looks beside the link, then in the working directory. The package
README states this; canonicalise later if it matters.

Done when: `ci/builds/test_package.py` is green, and the owner has dispatched a build,
run a scenario from the Windows package (from the unzipped folder), and said so on the
PR. That is the pre-mortem's cheapest test. If it fails, steps 5 to 8 wait for the fix.

### Step 4: Frontends find content beside their executable
**Needs:** none
**Touches:** `crates/abhelm-scenario/src/content_root.rs`, `crates/abhelm-scenario/src/lib.rs`, `crates/abhelm-scenario/tests/content_root.rs`, `frontends/abhelm-headless/src/main.rs`, `frontends/abhelm-glyph/src/main.rs`
**Pattern:** *Ordered search path*: `content_root(exe_dir, working_dir)` returns the
first folder with a `content/` in it, the executable's own folder before the working
directory, and an error naming both when neither has one. It is one function in the
launcher crate that every frontend calls, so the rule isn't repeated. Alternatives: an
environment variable (one more thing a player must set); embedding content (makes it a
build input, against Decision 0344-1).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given `content/` beside the executable and none in the working directory, then the
  content root is the executable's folder.
- Given `content/` in both, then the executable's folder wins.
- Given `content/` only in the working directory (a source checkout run through
  `cargo run`), then the working directory is used.
- Given neither, then the error names both folders it looked in.

Done when: `crates/abhelm-scenario/tests/content_root.rs` is green and both frontends
call `content_root`.

### Step 5: PR builds beside the showcase
**Needs:** step 3
**Touches:** `.github/workflows/showcase-capture.yml`, `ci/showcase/entry.py`, `ci/showcase/test_entry.py`, `ci/showcase/index.sh`, `ci/showcase/README.md`
**Pattern:** *Pipeline stage*: packaging joins the showcase job after its binaries are
fetched. It reuses the job's game-change test, its release and its retention, which now
covers the PR's packages as it covers its captures. The record (`pr-<N>.json`) gains a
`builds` list (target, name, URL, sha256). Alternatives: a separate per-PR workflow
(duplicates the game-change test, comment and retention); Actions artifacts (need sign-in
and expire, so the site can't link them, Decision 0344-2).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given a PR capture that packaged both targets, then the PR's record lists both, with
  their release asset URLs and sha256.
- Given an open PR with three captures, when retention runs, then its packages from the
  oldest capture are removed with that capture's stills and clip; a closed PR keeps only
  its last.
- Given packaging fails, then the capture still completes, the record has no `builds` for
  that run, and the job fails no check.
- Given a PR from a fork, then nothing is packaged (as with capture).

Done when: `ci/showcase/test_entry.py` is green.

### Step 6: The showcase comment links the PR's builds
**Needs:** step 5
**Touches:** `ci/showcase/comment.py`, `ci/showcase/test_comment.py`
**Pattern:** *Presenter* over the record: the comment renders a "Play this PR" line per
target from the record's `builds`, linking the release page and the asset. It is the same
comment, edited in place. Alternatives: a second comment (two places to look, and two to
keep current).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given a record with builds, then the comment shows one download link per target and
  links `SHA256SUMS`.
- Given a record without builds (packaging failed), then the comment says no build was
  made for this push and why it is advisory.

Done when: `ci/showcase/test_comment.py` is green.

### Step 7: A slice build when a spec's milestone closes
**Needs:** step 3
**Touches:** `ci/github/milestones.py`, `ci/github/test_milestones.py`, `.github/workflows/milestones.yml`
**Pattern:** *Event-driven job* on the milestone's close. It runs the step 3 assembler on
`main`'s head and creates the lasting pre-release `build-spec-NNNN`. The playtest issue's
body (Decision 0344-2, superseding 0076-1) links that release and gives the package's run
line per scenario instead of a `cargo run` line. The release holds its own zips, so it
doesn't depend on the store's prune. Alternatives: packaging when the showcase step merges
(a slice isn't done until every step is, Decision 0076-1); one shared `builds` pre-release
(rejected in Decision 0344-2).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given a spec's milestone closes and the spec has a showcase scenario, then
  `build-spec-NNNN` is created with both packages and `SHA256SUMS`, and the playtest issue
  links it.
- Given the playtest issue body, then each run line is the package's
  (`.\abhelm-headless.exe scenarios\<name>.json`), and no line says `cargo run`.
- Given a spec without a showcase scenario, then no slice build and no playtest issue.
- Given the milestone reopens and closes again, then the slice build is replaced from the
  new head and the playtest issue is not duplicated (its marker).

Done when: `ci/github/test_milestones.py` is green.

### Step 8: The site links each showcase to its build
**Needs:** step 5, step 7
**Touches:** `tools/site/showcase_tab.py`, `tools/site/test_showcase.py`, `.github/workflows/site-pages.yml`
**Pattern:** *Presenter* over the existing manifest. Each PR entry with `builds` gets a
"Download" link to its GitHub release page, and each spec milestone group with a
`build-spec-NNNN` release gets "Download the slice". The site links and hosts nothing
(Decision 0344-2). Alternatives: a separate Builds tab (the owner wants the link where the
showcase is); copying the zips to Pages (storage, and a second copy to trust).
**Priority:** P3
**Commit type:** feat

Scenarios:
- Given a manifest entry with builds, then its showcase card links the release page.
- Given a milestone whose slice build exists, then its group header links
  `build-spec-NNNN`.
- Given an entry without builds, then no link and no empty placeholder.

Done when: `tools/site/test_showcase.py` is green.

### Step 9: A release tags its version and carries its builds
**Needs:** step 1, step 3
**Touches:** `.github/workflows/release-tag.yml`, `ci/release/tag.py`, `ci/release/test_tag.py`, `ci/release/README.md`
**Pattern:** *Event-driven job* on the release PR's merge: it reads the version from the
merged `Cargo.toml`, tags the merge commit `v<version>`, creates the GitHub Release with
that version's changelog section, and attaches a package per target from the step 3
assembler with `SHA256SUMS`. A release is never pruned. Alternatives: tagging when the
release is dispatched (before the owner has reviewed the changelog PR); tagging by hand
(a step the owner would have to remember).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given the release PR for `0.3.0` merges, then tag `v0.3.0` points at its merge commit
  and Release `v0.3.0` holds a package per target named `abhelm-0.3.0-<target>.zip`, whose
  `build.json` version is `0.3.0`.
- Given a merged PR that isn't a release PR, then no tag and no Release.
- Given tag `v0.3.0` already exists, then the job fails, naming it, and moves nothing.

Done when: `ci/release/test_tag.py` is green.

## Built
- Step 2 (#377): `store.sh` cross-builds `x86_64-pc-windows-gnu` on Linux; `binary-store.yml` fills Linux and Windows keys.
- Step 3 (#378): `ci/builds/package.py` assembles a deterministic playable package per target; `playable-build.yml` (dispatch) packages, attests and uploads to `build-dispatch-<short-sha>`.
- Step 4: `content_root` and `running_content_root` in `abhelm-scenario`; both frontends find `content/` beside the executable, else in the working directory (#379).
