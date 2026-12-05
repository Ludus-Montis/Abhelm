# Handoff: infrastructure & workflow session

Brief for the next session, which sets up Abhelm's infrastructure and development
workflow. The design discovery so far lives in this `docs/` folder.

## Read first
- `docs/pitch.md`: the pitch, pillars, principles and horizons
- `docs/design/08-architecture-implications.md`: the technical consequences of the
  design. This is the main input
- `docs/README.md`: status of every design exploration and the suggested first
  playable (H1, "Know your enemy")

## Constraints
- Solo developer, not an artist. Desktop, single-player.
- Preferred stack: **Rust** for the simulation, **Godot** for rendering (via
  `gdext`). Bevy is an option to evaluate, not a requirement.
- A personal project that may feed talks and blog posts. The developer wants a
  **devlog workflow** (possibly an agent) built in.

## Architecture requirements from the design
- A **headless, deterministic simulation core** with no engine dependency:
  `(state, commands, seed) → state`, with seeded RNG streams per system.
- A **truth/belief split** enforced by crate boundaries. The frontend can only
  see a perceived view.
- A **tick scheduler** (0.1 s ticks, timed actions with wind-up, resolve and
  recovery phases). The clock driver (step or continuous with auto-pause) sits
  outside the sim.
- **Data-driven content** (RON or TOML): body plans, tissues, materials, creatures,
  knowledge subjects and aspects. Some truths are seeded per world.
- An **append-only event log** feeding history, journals, debugging, replays and
  devlog material.
- **serde snapshots** with save versioning from day one.
- **Swappable frontends:** a glyph/TUI debug view, the Godot main view, and a
  headless mode for tests and automated playtesting.

## Workflow wishes
- `docs/decisions/` for short decision records. The explorations in
  `docs/design/` become decisions as they settle.
- A `devlog/` drafted from commits, decision records and event-log highlights.
- CI: fmt, clippy, tests, and golden runs (fixed seed plus command script giving a
  known end state).
- Possible spin-off sessions for self-contained mechanics (anatomy and wounds
  first), with results synthesised back into `docs/`.

## Related repositories
- `Ludus-Montis/world-building`: the lore vault (Erden is the chosen starting
  world). An extraction of Erden detail is in progress.
- `Ludus-Montis/Abbrew`: the TTRPG rules system. Its statistics (Score/Rank split,
  eight stats) inform Abhelm's.

## Repository state
- `main` holds only an initial README. **The default branch must be set to `main`
  in GitHub settings**, after which `claude/festive-hopper-g7wb6i` can be deleted.
- The design docs are on `docs/discovery`, which is not yet merged into `main`.
