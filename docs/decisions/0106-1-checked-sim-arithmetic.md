# Decision 0106-1: Sim arithmetic is checked: unchecked operators are denied

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #106
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
`clippy::arithmetic_side_effects` is denied in `abhelm-sim`, `abhelm-perception` and
`abhelm-api`, the crates that deny the panic lints under Decision 0009-3. This extends that
list and changes nothing else in it. Arithmetic that can overflow, divide by zero or lose
range uses a checked form (`checked_add`, `Tick::checked_add`, …) and turns the failure into
an error. Saturating or wrapping forms are allowed only where that is the rule's meaning,
behind `#[expect(clippy::arithmetic_side_effects, reason = "…")]` naming why.
`abhelm-quantities` gives every sim quantity that the sim adds or subtracts a checked
method. Its operators (`+`, `-`) stay for tests and tools. Tests are exempt through a
file-level `#![expect(clippy::arithmetic_side_effects, reason = "tests may panic")]`
(Decision 0009-3's test exemption). The release profile keeps `overflow-checks = true`
(Decision 0009-4) as a backstop: a missed overflow still panics and never wraps.

## Rationale
A panic loses a save and a run (Decision 0009-3), and an integer overflow is a panic that
the 0009-3 lints don't catch. Bad input reaches it: a content duration converts to any
whole number of ticks, and `Tick + Ticks` on that number panics. The scheduler hit this
first (PR #100). A lint makes the rule general: every future operator is checked or carries
a stated reason, instead of being found one case at a time.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep plain operators; panic on overflow (0009-4 alone) | An input-driven crash in the sim, against 0009-3 |
| Saturate at the type's limit everywhere | Hides bad input as a silently wrong outcome |
| Bound inputs at content load only | Fixes one source; commands and derived values can still overflow, and nothing stops a new unchecked operator |
| Deny the lint in every crate | Tools, xtask and frontends may panic on a bug; the policy is the sim's |

## Consequences
- A follow-up chore (issue #106) turns the lint on in the three crates' `[lints.clippy]`
  tables and fixes what it flags today: one site in `abhelm-sim/src/random/` plus the test
  files, which get the exemption. Later steps meet the lint as they write arithmetic.
- New sim quantities in `abhelm-quantities` need a checked method before the sim can use
  them. Their errors come back to callers as `Result`, as `TickOverflow` does in the
  scheduler.
