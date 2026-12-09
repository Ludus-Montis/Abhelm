---
spec_type: hybrid
issue: 192
status: draft
---

# Spec 0192: The devlog as an interview

A devlog entry becomes a short record of design thinking, lessons and visible progress,
written for the owner's record and talks (Decision 0192-1). `/devlog` drafts it in an
interview: candidate topics, a few questions, then a near-final entry (Decision 0192-2). A
nightly nudge says when material progress has landed; nothing drafts unattended (Decision
0192-3).

## Pre-mortem
- **Regret in a month:** drafts too dry to post; a pile of unedited drafts; the agent's
  voice standing in for the owner's; entries with no pictures of the game.
- **Riskiest assumption:** that the owner will edit drafts regularly.
- **Cheapest test:** the interview itself, run in this design round against PR #185's
  draft as the example. Answered: the owner chose a short interview before a near-final
  draft, short entries, inline links only, and a nudge instead of a nightly draft. Step 4
  repeats the test on the first real entry.

## Context
- Decision 0002-15 (superseded by 0192-1) and spec 0003 step 9 built `/devlog` as a
  skeleton of every merged PR and Decision under fixed headings
  (`.claude/skills/devlog/devlog_entry.py`). PR #185 was its first entry; PR #186 proposed
  a daily draft (Decision 0135-1), which this round replaces: close #186 unmerged.
- The showcase decides "changes the game" by files changed (`ci/showcase/is_game_change.py`,
  spec 0003 step 7b); the nudge reuses that rule.
- Showcase stills and clips live as release assets, indexed by the `showcase-index`
  pre-release's `manifest.json` (spec 0003 step 7b, Decision 0075-2).

## Decisions
- [0192-1](../docs/decisions/0192-1-devlog-entry-a-short-record.md): a devlog entry is a short record of design thinking, lessons and visible progress
- [0192-2](../docs/decisions/0192-2-devlog-drafted-in-an-interview.md): an entry is drafted in an interview with the owner
- [0192-3](../docs/decisions/0192-3-nightly-devlog-nudge.md): a nightly nudge when material progress has landed, not a nightly draft

## Steps

### Step 1: Devlog briefing
**Needs:** none
**Touches:** `.claude/skills/devlog/devlog_entry.py`, `.claude/skills/devlog/test_devlog_entry.py`
**Pattern:** *Strategy* sources kept (`Source` with `gather(since)`), the *template method*
skeleton replaced by a briefing: material grouped by kind (game changes, Decisions added,
spec milestones closed, other merges counted, not listed) for the agent to propose topics
from. A PR is a game change by `ci/showcase/is_game_change.py`'s rule over its files.
Alternatives: keep the entry skeleton and cut it down (it still shapes the entry around
PRs, not topics); let the agent gather by hand each time (repeated, and easy to miss
material).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given merged PRs since a date, some touching `crates/` and some only `.github/`, when the
  briefing is built, then the game changes are listed with their links and the rest are
  counted, not listed.
- Given a Decision added and a spec milestone closed since the date, then each is listed
  under its kind with its link.
- Given nothing merged since the date, then the briefing says so and lists nothing.

Done when: `test_devlog_entry.py` is green and `devlog_entry.py --since <date>` prints the
briefing.

### Step 2: Showcase stills in the briefing
**Needs:** step 1
**Touches:** `.claude/skills/devlog/devlog_entry.py`, `.claude/skills/devlog/test_devlog_showcase.py`
**Pattern:** A new `Source` (the strategy step 1 keeps) reading the `showcase-index`
manifest: for each PR in the briefing, its captures' still and clip links. Alternatives:
the agent browses the site for pictures (no record of which PR a still belongs to);
copying stills into the repo (rejected by Decision 0192-1).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given a manifest with captures for a PR merged since the date, when the briefing is
  built, then that PR's stills and clip are linked under it.
- Given no manifest (no capture yet), then the briefing has no pictures and says so.

Done when: `test_devlog_showcase.py` is green.

### Step 3: Material-progress check
**Needs:** step 1
**Touches:** `.claude/skills/devlog/material_progress.py`, `.claude/skills/devlog/test_material_progress.py`
**Pattern:** A pure predicate over step 1's briefing (*functional core*), with a thin CLI
(*imperative shell*) that the scheduled task runs: exit 0 and a one-line summary when
material progress landed since the newest entry, exit 1 otherwise. Alternatives: a
GitHub workflow that notifies (it can't send a push notification to the owner's phone);
judging by commit type (rejected by Decision 0192-3).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given only CI, docs and dependency PRs merged since the newest entry, then there is no
  material progress.
- Given a merged PR touching `content/` (or `crates/`, `frontends/`, `scenarios/`,
  `Cargo.toml`, `Cargo.lock`), then there is, and the summary names it.
- Given a Decision added, or a spec milestone closed, then there is.
- Given no entry in `devlog/` yet, then the check runs from the first commit.

Done when: `test_material_progress.py` is green.

### Step 4: The interview skill and its first entry
**Needs:** steps 1, 3
**Touches:** `.claude/skills/devlog/SKILL.md`, `devlog/README.md`, `docs/process/workflow.md`, `devlog/`
**Pattern:** *Policy* (the skill's three moves: outline, ask, write; Decision 0192-2) and
the README's entry format (Decision 0192-1). Alternatives: as in the Decisions.
**Priority:** P2
**Commit type:** docs

The skill: run the briefing; propose two or three candidate topics with their evidence;
ask with `AskUserQuestion`, two to four questions; write 300 to 600 words from the answers,
with inline links only where they back a point and showcase stills where there are any;
show the draft; open a PR on `chore/devlog-<date>`. No owner markers; never an opinion the
owner didn't give. The README describes the entry and the nudge; the workflow doc's devlog
line matches. With the owner, in the same session: write the first entry this way
(replacing PR #185, which is closed), and re-point the paused "Abhelm daily devlog draft"
scheduled task to run step 3's check nightly at 23:00 UK and notify, not draft.

Scenarios (policy, checked by the owner in the session):
- Given material since the newest entry, when `/devlog` runs, then it proposes two or
  three topics before writing anything.
- Given the owner's answers, then the entry is 300 to 600 words, states only opinions the
  owner gave, and has no owner markers and no list of sources.

Done when: the skill, README and workflow doc say this; the first entry is merged; the
scheduled task nudges instead of drafting.

## Built
