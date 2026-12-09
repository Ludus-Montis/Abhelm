# Abhelm

A top-down, simulation-driven RPG where you see the world only as your character
understands it, and a nobody can learn their way to godhood.

Abhelm is a solo, single-player desktop game in early development: a headless,
deterministic Rust simulation with swappable frontends (a glyph view first; the engine is
not chosen yet). See [`docs/pitch.md`](docs/pitch.md).

## Background
- Design: [`docs/README.md`](docs/README.md) (explorations and their status) and
  [`docs/decisions/`](docs/decisions/INDEX.md) (what is settled)
- Documentation index: [`docs/index.md`](docs/index.md)

## Install
A Cargo workspace; `rust-toolchain.toml` pins the toolchain, so `rustup` fetches it.

```sh
cargo build --locked
cargo run -p abhelm-glyph      # the glyph frontend (nothing to show yet)
cargo run -p abhelm-glyph -- capture scenarios/core-tech-two-wolves.json target/capture
                               # its screens as pictures, for the showcase
cargo run -p abhelm-headless -- scenarios/core-tech-two-wolves.json  # a scenario's run record
cargo xtask                    # project tasks and checks
pre-commit install             # local checks on commit (Decision 0009-5)
```

Layout: `crates/` holds the simulation (`abhelm-sim`), its storage facade (`abhelm-storage`,
the only crate that may name the storage library), perception, the frontend port
(`abhelm-api`), content and the launcher (`abhelm-scenario`); `frontends/` holds the
binaries, which depend on `abhelm-api` only, bar the launcher their `main` names
(`cargo xtask arch-check` enforces the layering); `scenarios/` holds headless scenarios; `xtask/` holds the project's checks. CI (`.github/workflows/ci.yml`) runs the tests;
`.github/workflows/metrics.yml` posts the Gate 1 metrics on each PR (`cargo xtask metrics`).

## Contributing
Work is tracked as GitHub issues and built through specs (`specs/`). Every change goes
through a PR on a Conventional Branch; see [`docs/process/workflow.md`](docs/process/workflow.md).
AI agents start from [`CLAUDE.md`](CLAUDE.md).
