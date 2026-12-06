# Decision 0009-2: Physical quantities are types, not suffixed floats

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #9
- **Authorised by:** owner (@SSidey), follow-up to the infrastructure planning interview
- **Supersedes:** none

## Decision
SI quantities (`docs/design/05`) and time are newtypes (e.g. `Metres`, `Kilograms`, `Newtons`, `Ticks`), not bare `f32`/`f64` values with a unit in the name. `abhelm-api` exposes no bare float public fields. Which quantities and representations (fixed-point or float) are used is settled in design round 1 (#4), and each type is a glossary entry.

## Rationale
Unit mistakes compile silently with bare floats. Newtypes make them type errors, and keep determinism choices (e.g. fixed-point) in one place.

## Alternatives

| Option | Reason rejected |
|---|---|
| Unit suffixes in names (`depth_m`) | Not checked by the compiler |
| A units crate (uom) | Heavy for the needs; decide in design round 1 if wanted |

## Consequences
`xtask api-units` (spec 0003 step 2) fails on a bare float public field in `abhelm-api`.
