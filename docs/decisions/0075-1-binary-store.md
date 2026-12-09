# Decision 0075-1: Built binaries are reused from a release store, keyed by every build input

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #75
- **Authorised by:** owner (@SSidey), design round on #75; merging this PR authorises it
- **Supersedes:** none

## Decision
Jobs that run a built binary (showcase capture, later the playtest capture and benches)
fetch it from a **binary store** instead of rebuilding. The binary store is ported from
Breach's native store (its spec 49, Decision 179).

1. **Store.** A long-lived pre-release `binary-store` holds one `<key>.zip` per key, with
   the release builds of `abhelm-headless` and `abhelm-glyph`.
2. **Store key.** `<inputs>-<toolchain>-<profile>-<target>`. `<inputs>` is one hash over
   the git tree ids, at the commit, of every **build input**: `crates/`, `frontends/`,
   `xtask/`, `Cargo.toml`, `Cargo.lock`, `.cargo/`, and `rust-toolchain.toml`. The
   toolchain is the pin's channel. Content, scenarios and schemas are read at run time,
   not built in, so they are not inputs: a PR that changes only them reuses `main`'s
   binary.
3. **Build-input check.** CI fails if any tracked workflow, script or config outside the
   build inputs and the store's own helper (`ci/binaries/`) sets a build flag
   (`RUSTFLAGS`, `CARGO_PROFILE_*`, `CARGO_BUILD_*`, `--features`, `target-cpu`,
   `RUSTUP_TOOLCHAIN`). That way a build can't change without its key changing.
4. **Fetch or build.** `store.sh fetch` downloads the key's zip. On a miss it builds from
   the commit's own tree with the pinned toolchain, and uploads only when the run may
   write: a push to `main`, a same-repository PR, a release or a dispatch. A fork's PR
   never writes. Each upload is labelled with where it was first built.
5. **Fill and prune.** A push to `main` that changes a build input fills the store. A
   daily prune keeps the keys of the last 20 distinct input trees on `main` and of every
   release, keeps others for 14 days, and then trims the oldest past 1 GB.

## Rationale
Capture, and later playtests and benches, would otherwise each rebuild the workspace per
PR. Breach has paid for this lesson already (Decision 0002-13). The pre-mortem's regret is
a stale binary shown in a showcase: a binary reused for code it wasn't built from. Its
riskiest assumption is that a key can cover every input. Abhelm's builds span the whole
workspace, not one folder, so the key hashes every input path. The check keeps flags
inside them, and the first step tests both, which is the cheapest test.

## Alternatives

| Option | Reason rejected |
|---|---|
| `actions/cache` with the same key | Branch-scoped (a PR can't read another PR's) and evicted under the 10 GB limit, so reuse is unpredictable |
| Reuse `ci.yml`'s `target/` cache and rebuild | Still builds every time, and shares a cache key with the test jobs |
| One folder's tree id, as in Breach | Abhelm has no single folder that holds every build input |

## Consequences
- Spec 0075 builds this. Spec 0003 step 7 (capture) needs its store step.
- Moving a build input to a new path (a new top-level crate folder) means adding it to
  the key's list. The key script's test lists the workspace members and fails if one isn't
  covered.
