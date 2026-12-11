# Decision 0344-4: Builds carry a semantic version; a release tags it and carries its builds

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #344
- **Authorised by:** owner (@SSidey), triage of #344 ("versioned builds", with versioning landing first); merging this PR authorises it
- **Supersedes:** Decision 0076-2

## Decision
1. **One version, from the commits.** Abhelm has one [semantic version](https://semver.org),
   the workspace `version` in `Cargo.toml`, which every crate inherits. The next version is
   computed from the Conventional Commits since the last `v*` tag by git-cliff's bump
   rules: `fix` and the rest bump the patch, `feat` bumps the minor. Before 1.0 a breaking
   change bumps the minor too; the owner cuts 1.0 by hand. With no tag yet, the next
   version is the workspace version (`0.1.0`).
2. **Cutting a release** (restating Decision 0076-2, with its changes marked):
   - `release.yml` is run by hand, with or without a version, or when a milestone titled as
     a version (`v0.1.0` or `0.1.0`) closes. A spec's milestone never cuts a release; any
     other title is skipped with a notice.
   - *Changed:* with no version given, it uses the next version from point 1, not
     "Unreleased".
   - It proposes one PR for the owner to merge: `CHANGELOG.md` from git-cliff (Decision
     0002-8) and, *new*, the workspace version set to the release's.
   - *New:* when that PR merges, CI tags its merge commit `v<version>` and creates the
     GitHub Release `v<version>` with that version's changelog section and a playable
     package per target (Decision 0344-1). A release is never pruned.
   - The workflow uses GitHub-owned actions only, pinned to a full commit SHA, and installs
     git-cliff from PyPI at a pinned version.
3. **Builds between releases** are versioned `<next>-dev+<short sha>` (e.g.
   `0.3.0-dev+abc1234`), whether made for a PR, a slice or a dispatch. A release's package
   is the plain version. The version goes in the build stamp and the package name
   (Decision 0344-1), whose file name writes `+` as `_`.
4. **The binary stays reusable.** A binary reports the workspace version
   (`CARGO_PKG_VERSION`), which changes only at a release, so a dev version never becomes a
   build input and the binary store still reuses `main`'s binaries (Decision 0075-1). The
   full version a player sees comes from the build stamp beside the binary (#356).

## Rationale
The owner wants every playable build versioned, with versioning landing before builds, so
a playtest note, a bug or a devlog entry names exactly what was played. Decision 0076-2
already took versions as `MAJOR.MINOR.PATCH` but never tagged, published or bumped
anything: no version had been cut. Deriving the bump from commit types uses information the
linted commits already carry.

## Alternatives
| Option | Reason rejected |
|---|---|
| Version typed by hand each release | Drifts from the commits; the owner has to work it out |
| `cargo-release`, `release-please` | Third-party actions outside the Actions policy, and a second changelog tool beside git-cliff |
| Commit-only names (`abhelm-<sha>`) for builds | Says nothing about which release a build is near; the owner asked for versions |
| The dev version compiled into the binary | Every commit becomes a new store key, so no PR reuses `main`'s binaries |
| Each slice bumps the minor | Slices aren't releases (Decision 0076-2's reason stands); a slice's `feat` commits bump the minor at the next release anyway |

## Consequences
- `cliff.toml` gains a `[bump]` section; `ci/release/` holds the version helper and the
  tagging job (spec 0344 steps 1 and 9).
- A release PR changes `Cargo.toml`, a build input, so `main`'s binaries are rebuilt once
  per release.
- A changelog PR opened with `GITHUB_TOKEN` still starts no checks (as under 0076-2); the
  owner pushes to it, or closes and reopens it, to run them.
