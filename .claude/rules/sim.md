---
paths:
  - "crates/**"
---

# Simulation rules (summary; full text in docs/process/sim-rules.md)

- **Truth never reaches a frontend.** Only `abhelm-api` types (commands, `PerceivedView`)
  cross to frontends. Never add a truth field to an API type.
- **Deterministic:** `(state, commands, seed) → state`. One seeded RNG stream per system.
  No `HashMap`/`HashSet` iteration, wall-clock time or threads in outcomes.
- **A general rule over special cases.** A special case needs the owner's recorded reason;
  propose the general rule and ask.
- **Ids and creation order never decide outcomes.** Resolve from one snapshot, then apply.
  Break ties by properties, then a seeded draw.
- **Bounded work:** per-tick queries are bounded by a radius or count; work follows change
  through a work list; no hidden O(n) scans inside loops over the same things.
- **Content in data files,** validated at load; code holds rules.
- **Size:** at most 300 lines per file and 40 per function; one concern per file; specific
  names.
- **Test-first:** each Given/When/Then becomes a test that fails for the right reason
  before the implementation exists.
