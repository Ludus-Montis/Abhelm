# Abhelm

A top-down, simulation-driven RPG: you see the world only as your character understands it.
A headless, deterministic Rust simulation with swappable frontends: a ratatui glyph view
now; the engine is not chosen yet (Decision 0002-1). Start with `docs/pitch.md`.

This file points to the rules; it doesn't copy them. The process is `docs/process/`.

## Non-negotiables
- **Every change goes on a Conventional Branch and through a PR, and the owner merges.**
  Never merge, never enable auto-merge, never close an issue directly (a PR's
  `Closes #N` does it). A cloud session's assigned `claude/…` branch is not a Conventional
  Branch: create `feature/…`, `fix/…` or `chore/…` from `main`. The hooks enforce this.
  See `docs/process/workflow.md`.
- **Tests first:** red, then green (`docs/process/quality-gates.md`).
- **CI is the test runner.** In a session, run only the test you are writing
  (`cargo test -p <crate> <name>`), plus fmt and clippy. Never the full suite or coverage
  (a hook blocks them). Don't poll CI: subscribe to the PR's activity and stop;
  unsubscribe once CI is green and every finding has a reply. No fallback or backup
  check-ins (`send_later`).
- **Name the architectural pattern** in every spec step (`**Pattern:**`) and every PR
  (`## Architecture`): what, why, alternatives (Decision 0002-17).
- **Name from the glossary** (`docs/reference/glossary.md`): look a concept up before
  naming it; add a missing term in the same PR. No generic names, no unit suffixes:
  units are types (Decisions 0009-1, 0009-2).
- **The frontend never sees truth.** Frontends depend only on `abhelm-api` and belief-side
  crates (`abhelm-play`). Sim code follows `docs/process/sim-rules.md`: determinism, rules
  over cases, order independence, bounded work.
- **Decisions are append-only** and only the owner authorises one
  (`docs/decisions/README.md`). Decisions and specs take the number of the issue that
  raised them.
- **Usage is a budget.** One step per session. Show only failures and the failing part of a
  log; never echo whole files or diffs. A session summarised more than once hands off.
- **Every finished session names the next command** (e.g. `/implement-step #12`), or says
  a design round comes next and names its subject.
- **Anything that should change how the next agent works goes in the repo:** a skill,
  this file, a Decision, or an issue (`/capture`). Hand-offs go through GitHub
  (`/handoff`); claim another agent took the work only with its session link.
- **GitHub from a cloud session is `gh api` (REST).** The owner-only writes are blocked
  by `.claude/hooks/guard_gh_api.py`. To search text that mentions gh, use the Grep tool.

## Which session are you?
| Session | Skill | Reads first |
|---|---|---|
| Triage | `/triage` | Open `needs-triage` issues, the Project |
| Design | `/design-round #N` | The issue, `docs/design/`, `docs/decisions/INDEX.md` |
| Implementation | `/implement-step #N` | The step in its spec, the Decisions it cites |
| Cascade / auto | `/cascade #spec`, `/cascade auto` (only when the owner says so) | The cascade issue |
| Slice review | `/review-slice #spec` | The spec, its showcase capture, `docs/reviews/` |

Also: `/capture` (an idea becomes an issue), `/decision` (draft one), `/find-decision`,
`/handoff`, `/devlog`. If a request mixes design and implementation, ask which session this is.

## Where things live
| What | Where |
|---|---|
| Pitch, design explorations | `docs/pitch.md`, `docs/design/` (status in `docs/README.md`) |
| Decisions | `docs/decisions/INDEX.md`, then the file you need |
| Specs (one per feature or slice) | `specs/NNNN-*.md`; format in `specs/README.md` |
| Work, questions, "remind me when…" | GitHub issues; Priority on the Project |
| Process: workflow, gates, sim rules, docs | `docs/process/` |
| Docs index | `docs/index.md` |
| Glossary (project language) | `docs/reference/glossary.md` |
| Agents | `.claude/agents/` (step-reviewer, rubric-judge) |
| Related repos (read-only references) | `Ludus-Montis/world-building` (lore, Erden), `Ludus-Montis/Abbrew` (TTRPG stats) |
