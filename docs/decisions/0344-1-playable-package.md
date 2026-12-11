# Decision 0344-1: A playable package is built from the binary store for Windows and Linux

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #344
- **Authorised by:** owner (@SSidey), design round on #344; merging this PR authorises it
- **Supersedes:** none

## Decision
A **playable package** is a zip the owner downloads and runs with no Rust toolchain or
checkout. CI makes it from the binary store (Decision 0075-1); nothing is rebuilt to
package it.

1. **Targets.** `x86_64-pc-windows-gnu`, cross-compiled on Linux with mingw-w64, and
   `x86_64-unknown-linux-gnu`. The Windows build is one more store key: the key already
   names its target. No macOS target until the owner asks for one.
2. **Contents.** Every binary in the store's zip (every frontend: a rule, not a list),
   plus `content/`, `scenarios/`, a **build stamp** (`build.json`: version (Decision
   0344-4), commit, store key, target, and the PR or spec it was made for) and a
   `README.txt` with the run line for each scenario. The name is `abhelm-<version>-<target>.zip`.
3. **Content beside the binary.** Content is shipped, not embedded, so it stays outside
   the store key and a content-only PR still reuses `main`'s binaries. A frontend looks
   for `content/` beside its own executable first, then in the working directory.
4. **Trust.** Packages are unsigned. A `SHA256SUMS` file lists each package, and each
   package carries a GitHub build-provenance attestation (`actions/attest-build-provenance`,
   GitHub-owned and pinned by SHA, as the Actions policy requires), which the GitHub CLI's
   `attestation verify` checks.
5. **What was played.** A scenario fixes its seed, so a package's name, its build stamp
   and the scenario's path name a run exactly. The playable frontend shows the stamp on
   screen; that belongs to the interactive loop (#356, raised by the #341 round).

## Rationale
The pre-mortem's riskiest assumption is that a downloaded binary runs as-is on the
owner's Windows machine. So the first steps build the Windows key and a package for the
owner to try before anything links to it. The owner's regrets set the rest:
- **Packaging tied to the glyph frontend:** every frontend is packaged by rule, and the
  package assumes no particular frontend.
- **CI passing while the owner's machine fails:** content is found beside the executable,
  and the README gives a run line per scenario.
- **Runner minutes:** cross-compiling uses the same Linux runners and store as capture.
- **Notes that can't say what was played:** the build stamp.

## Alternatives

| Option | Reason rejected |
|---|---|
| A `windows-latest` runner (MSVC) | About twice the Linux minutes, and a cold build per key; the GNU target serves a pure-Rust workspace |
| `cargo-xwin` (MSVC from Linux) | Downloads Microsoft's CRT and SDK at build time: a licence to accept and another network host |
| Content embedded at build time | Makes content a build input, so every content PR rebuilds and Decision 0075-1's key changes |
| Package only the glyph frontend | Has to change when #342 adds a frontend |
| Code-signing (Authenticode) | A paid certificate and a secret to manage; the SmartScreen prompt is acceptable for now |
| macOS targets | The owner doesn't play on macOS, and its runners cost about ten times Linux's |

## Consequences
- `ci/binaries/store.sh` accepts a cross target it knows how to build, not only the
  host's. `binary-store.yml` fills both targets on `main`.
- `abhelm-headless` and `abhelm-glyph` stop assuming the working directory holds
  `content/`.
- Windows SmartScreen warns "unknown publisher" on first run; the README says how to
  continue. Signing is revisited if builds go beyond the owner.
- A web build (WASM) is a later target of the same package rule (#355, Decision 0344-3).
