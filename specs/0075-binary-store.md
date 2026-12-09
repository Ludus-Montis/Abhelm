---
spec_type: hybrid
issue: 75
status: draft
---

# Spec 0075: Binary store

Built `abhelm-headless` and `abhelm-glyph` binaries are reused across PRs from a release
store, keyed by every build input (Decision 0075-1). Showcase capture (spec 0003 step 7)
fetches from it, and so will the playtest capture and benches later. This round also
settles how showcases are grouped on the site (Decision 0075-2), which changes spec 0003
steps 7 and 8.

## Pre-mortem
- **Regret in a month:** a stale binary shown: a stored binary reused for code it wasn't
  built from, so the owner reviews a showcase that isn't the PR.
- **Riskiest assumption:** a key can cover every build input. Abhelm's builds span the
  whole workspace (`crates/`, `frontends/`, `xtask/`, `Cargo.toml`, `Cargo.lock`, `.cargo/`,
  `rust-toolchain.toml`), not one folder as in Breach.
- **Cheapest test:** step 1. The store key and the build-input check, with tests: change
  any build input and the key changes; change a doc, content or a scenario and it doesn't;
  a workflow that sets `RUSTFLAGS` fails the check.

## Context
- Ported from `Ludus-Montis/Breach`: `ci/native/store_key.sh`, `store.sh`,
  `check_build_inputs.py`, `prune.py`, and the `native-store.yml` and
  `native-store-prune.yml` workflows (its spec 49, Decision 179). Read it from a read-only
  clone (Decision 0002-18 covers related repositories).
- #75 raised it, while scoping spec 0003 steps 7 and 8.
- The owner chose to build capture now, sparse: until spec 0137 gives the perceived view
  something to show, the two-wolves replay shows the clock and stop reasons only.

## Decisions
- [0075-1](../docs/decisions/0075-1-binary-store.md): built binaries reused from a release store, keyed by every build input
- [0075-2](../docs/decisions/0075-2-showcase-by-spec-milestone.md): showcases grouped by spec milestone, filtered by area and type

## Steps

### Step 1: Store key and build-input check
**Needs:** none
**Touches:** `ci/binaries/store_key.sh`, `ci/binaries/check_build_inputs.py`, `ci/binaries/test_store_key.py`, `ci/binaries/test_check_build_inputs.py`, `.github/workflows/ci.yml`
**Pattern:** *Content-addressed key* (a hash of the git trees of every build input, plus
toolchain, profile and target), guarded by a *fitness function* (the check that no build
flag is set outside the inputs). Ported from Breach. Alternatives: hashing the files
(slower, and ignores git's own content addressing); one folder's tree (no such folder
here).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given two commits that differ only in `docs/`, `content/`, `scenarios/` or `schema/`,
  when keyed, then their keys are equal.
- Given two commits that differ in any of `crates/`, `frontends/`, `xtask/`, `Cargo.toml`,
  `Cargo.lock`, `.cargo/` or `rust-toolchain.toml`, then their keys differ.
- Given a workspace member outside the key's paths, then the key test fails, naming it.
- Given a workflow outside `ci/binaries/` that sets `RUSTFLAGS` or `--features`, when the
  check runs, then it fails, naming the file and line; prose (`.md`) is not scanned.

Done when: `ci/binaries/test_store_key.py` and `test_check_build_inputs.py` are green and
the check runs in CI.

### Step 2: Fetch or build, and fill from main
**Needs:** step 1
**Touches:** `ci/binaries/store.sh`, `ci/binaries/test_store.py`, `.github/workflows/binary-store.yml`
**Pattern:** *Cache-aside* over a GitHub release: fetch by key, and on a miss build from
the commit's own tree (a worktree) and upload when the run may write. Ported from
Breach's `store.sh`. Alternatives: `actions/cache` (branch-scoped, evicted; rejected in
0075-1).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a stored key, when `store.sh fetch <commit> release <target> <dir>` runs, then the
  binaries are unzipped into `<dir>` and nothing is built.
- Given a missing key on a same-repository PR, then it builds from the commit's tree,
  puts the binaries in `<dir>` and uploads them labelled `pr <n> <sha>`.
- Given a missing key on a fork's PR or outside GitHub Actions, then it builds and does
  not upload.
- Given a push to `main` that changes a build input, then `binary-store.yml` fills its key
  labelled `main <sha>`.

Note from step 1: `store_key.sh` keys with the toolchain pin of the checkout that runs it,
not of the keyed commit. Build a miss with that same pin (`RUSTUP_TOOLCHAIN` from the
head, as Breach does), so the key's toolchain is the one the binary was built with.

Done when: `ci/binaries/test_store.py` is green (with `gh` stubbed).

Note from step 2: `binary-store.yml` also runs when `ci/binaries/` or the workflow itself
changes (not build inputs), so a fix to the store's helper refills `main`'s key at once;
an already stored key is downloaded, not rebuilt. A miss builds in a cold worktree: a PR
that changes no build input shares `main`'s key, so only a PR that changes one pays a
full release build.

### Step 3: Prune
**Needs:** step 2
**Touches:** `ci/binaries/prune.py`, `ci/binaries/test_prune.py`, `.github/workflows/binary-store-prune.yml`
**Pattern:** *Retention policy* as a pure function (assets and history in, deletions out),
run daily with a dry-run mode. Ported from Breach's `prune.py`. Alternatives: manual
cleanup; a fixed asset count (drops `main`'s recent keys under PR churn).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given keys of the last 20 distinct input trees on `main`, then none is deleted.
- Given a release's key, then it is kept forever.
- Given a PR's key older than 14 days and not one of `main`'s, then it is deleted.
- Given a store over 1 GB after that, then the oldest keys not kept forever go until it
  isn't.
- Given `--dry-run`, then it lists what would go and deletes nothing.

Uploads are labelled `main <sha>`, `pr <n> <sha>`, `release <sha>` or `dispatch <sha>`
(step 2). `release` is kept forever; a `dispatch` key is pruned like a PR's unless it is
one of `main`'s.

Done when: `ci/binaries/test_prune.py` is green.

## Built
- Step 1: `ci/binaries/store_key.sh` (the store key) and `check_build_inputs.py` (the build-input check, run in CI's `tooling` job).
- Step 2: `ci/binaries/store.sh` (fetch, or build from the commit's tree and upload when the run may write) and `.github/workflows/binary-store.yml` (fills `main`'s key).
- Step 3: `ci/binaries/prune.py` (the store prune: a pure `plan` over the assets, release inputs and `main`'s history) and `.github/workflows/binary-store-prune.yml` (daily, `dry_run` by hand).
