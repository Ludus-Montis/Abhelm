# Decision 0009-3: Lint policy: unsafe forbidden, clippy pedantic, no panics in the sim

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #9
- **Authorised by:** owner (@SSidey), follow-up to the infrastructure planning interview
- **Supersedes:** none

## Decision
Workspace `[lints]`: `unsafe_code = "forbid"` everywhere; `clippy::pedantic` at warn (CI denies warnings), with a short allow-list kept in the workspace `Cargo.toml`, each entry with a comment saying why. In `abhelm-sim`, `abhelm-perception` and `abhelm-api`, these are also denied: `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented`, `dbg_macro`, `print_stdout`, `print_stderr` and `float_cmp`. Tests are exempt through `clippy.toml` (`allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`, `allow-indexing-slicing-in-tests`). `missing_docs` is denied in `abhelm-api`. `disallowed-names` holds the generic list from Decision 0009-1.

## Rationale
A simulation that panics loses a save and a run. Explicit errors keep failures recoverable and testable. Pedantic catches casts and precision loss that matter for determinism. Breach ran default clippy only.

## Alternatives

| Option | Reason rejected |
|---|---|
| Default clippy (as Breach) | Misses casts, panics and precision loss |
| Pedantic without the panic policy | Panics stay possible in the sim |

## Consequences
Spec 0003 steps 1 and 2 put the policy in place. Allowing a lint locally needs `#[expect(lint, reason = "…")]` (not `allow`), so a stale exemption warns.
