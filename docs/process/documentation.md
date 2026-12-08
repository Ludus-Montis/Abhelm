# Documentation

Documentation stays true as part of done. Most of it is generated or checked so that no
agent has to remember it.

| What | Where | How it stays true |
|---|---|---|
| Orientation | `README.md` ([Standard Readme](https://github.com/RichardLitt/standard-readme)) | Checked in the PR's Documentation block when install, usage or layout changes |
| Changelog | `CHANGELOG.md` | **Generated** from Conventional Commits by git-cliff when a milestone or release is cut (Decision 0002-8). Never hand-edited per PR |
| Docs index | `docs/index.md` ([Diátaxis](https://diataxis.fr)) | `xtask docs`: every page reachable, no broken links in the index |
| Decisions | `docs/decisions/` | Append-only; `INDEX.md` generated (`docs/decisions/README.md`) |
| Specs | `specs/` | `specs/README.md`; steps become issues through `github-sync` |
| Design explorations | `docs/design/` | Become Decisions as they settle; marked with their status |
| Process | `docs/process/` | Changed by `docs:` PRs; a change to a rule here may need a Decision |
| Playtests | `docs/playtests/` | One note per slice playtest |
| Devlog | `devlog/` | Drafted by `/devlog`, edited by the owner |

## A PR's Documentation block
Every PR fills this in. "N/A" needs a reason.

```
### Documentation
- README: updated | verified, no change | N/A (reason)
- Docs: <paths updated or created> | N/A (reason)
- Decisions: <files added> | none
```

What needs updating, by change type:

| Change | README | Docs |
|---|---|---|
| New capability, behaviour change | check | yes: reference or explanation |
| Install, setup, dependency, config | yes | check |
| Public API (`abhelm-api`) or data format | check | yes: reference |
| Architectural choice | no | a Decision |
| Refactor, tests, CI only | no | no |

"Check" means: read the section the change touches and confirm it is still true. Read only
that section, not the whole file.

## Where a page goes (Diátaxis)
- `docs/tutorials/`: teach a first run of a capability.
- `docs/how-to/`: a multi-step task.
- `docs/reference/`: APIs, data formats, CLI flags, config.
- `docs/explanation/`: why it is this way. Decisions and `docs/design/` serve here.

A document that lives beside what it describes (a tool's README) stays there, and the index
links to it. A page doesn't mix quadrants.
