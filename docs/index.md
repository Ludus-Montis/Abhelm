# Abhelm documentation

Organised by [Diátaxis](https://diataxis.fr). Every page under `docs/` is reachable from
here (checked by `cargo xtask docs`).

## Start here
- [Pitch](pitch.md): what Abhelm is, its pillars and horizons
- [Design explorations](README.md): status of each design question and the suggested H1

## Explanation: why it is this way
- [Decisions](decisions/INDEX.md) ([how they work](decisions/README.md))
- [Slice reviews](reviews/README.md): finished slices walked with the owner
- Design explorations:
  [01 Perception](design/01-perception-and-presentation.md),
  [02 Knowledge](design/02-knowledge-and-learning.md),
  [03 Time](design/03-time-and-turns.md),
  [04 Crafting](design/04-crafting-quality-and-minigames.md),
  [05 Anatomy](design/05-anatomy-and-physical-model.md),
  [06 World](design/06-world-quests-and-persistence.md),
  [07 Setting](design/07-setting-and-cosmology.md),
  [08 Architecture](design/08-architecture-implications.md),
  [09 Storage & content](design/09-sim-storage-and-content.md)
- [Early notes](notes/early-notes.md) (raw source material)
- [Infrastructure hand-off brief](handoff-infrastructure.md) (historical)

## How the project works
- [Workflow](process/workflow.md): sessions, lifecycle, branches, human-only actions
- [Quality gates](process/quality-gates.md): what CI, hooks and AI review check
- [Simulation and code rules](process/sim-rules.md)
- [Documentation](process/documentation.md)
- [Specs](../specs/README.md): format; [infrastructure spec](../specs/0003-infrastructure.md)

## Reference
- [Glossary](reference/glossary.md): the project language; check it before naming anything
- [Scenario format](reference/scenario-format.md): scenario files, the headless run record and the golden runs
- [Content format](reference/content-format.md): content files, composition by reference and the loading stages
- [Snapshot format](reference/snapshot-format.md): the saved run state, its version and the digest
- API references arrive with the code.

## How-to and tutorials
None yet.
