# ci/showcase: the showcase capture

Spec 0003 step 7b, ported from Breach's showcase capture; Decisions 0075-1 and 0075-2. Every
PR that changes the game shows it: `.github/workflows/showcase-capture.yml` plays every
scenario in `scenarios/` through the glyph frontend's renderer and puts a clip and its
stills on the PR, and in the manifest the site's Showcase tab reads (step 8).

## Which PRs

`is_game_change.py`: a PR whose diff touches `crates/`, `frontends/`, `content/`,
`scenarios/`, `Cargo.toml` or `Cargo.lock`, `.md` files excepted. A PR touching only
`docs/`, specs, CI or `xtask/` is skipped. A PR from a fork is skipped, and says so in the
job summary.

## What a capture makes

`store.sh fetch` (`ci/binaries/`) puts the PR head's `abhelm-headless` and `abhelm-glyph`
in a folder: from the binary store, or built once and stored. Then `capture.sh`, for each
`scenarios/*.json` that lists `shows` (a scenario without it only plays in the golden runs,
Decision 0275-2; scenarios named on the command line, the playtest's, are captured as given), in name order:
- `abhelm-glyph capture <scenario> <dir>` (step 7a): a 1280×720 screen every 33 ticks and
  `capture.json` with the capture moments, then one `inspect<NN>.ppm` per percept with its
  inspect panel shown (spec 0137 step 9).
- `pr<N>-<sha7>-<scenario>.webm` (VP9 at 30 screens a second, about real time; re-encoded
  at a lower rate if over 5 MB): the clock's screens, then each inspect screen held for 3 s
  (`entry.py frames`, spec 0137 step 11). `pr<N>-<sha7>-<scenario>-<moment>.webp` for `first`,
  `key`, `midpoint` and `last`, each its moment's screen (no `key` still without a command, and
  none whose screen digest, `capture.json`'s `screen_digests` without the status line, equals
  the one before it), then one per inspect screen: `inspect00`, `inspect01`, …, or, for the
  percept a behaviour's check selected, the behaviour's name (`likened`), captioned in the
  entry's `captions` with its `shows` sentence and result.
  `<sha7>` is the PR's head commit.

A behaviour's percept index is its place in the `last` moment's percepts, which is also its `inspect<NN>` number (one inspect screen per percept, in list order); behaviours are grouped by that screen, and each screen that shows any is one still. The still is named after its one behaviour (`likened`), or `screenshot<NN>` (its inspect index) when it shows several; its caption is a list, every behaviour on the screen in name order with its `shows` sentence and result. A malformed `json behaviours` block, a duplicate id or a capture with no `views.json` gives `unknown` with a reason, and the capture carries on.

`views.json` (spec 0275 step 1) holds the perceived view at each moment (`first`, `key`, `midpoint`, `last`; `key` is `null` without commands): per percept `at`, `tier`, `subject`, `likeness`, `description` (`identified_as`, then `descriptors`) and `facts` (`trait:<key>` / `part:<kind>` to a mark), in snake case. Only keys the character holds appear; the same scenario gives the same bytes.

`entry.py` turns each scenario's `capture.json` into its entry: asset URLs, moments, seed,
last tick, screen count and the last screen's text.

`behaviours.py` (spec 0275 step 2, Decision 0275-1) checks the behaviours a scenario `shows`
(`NNNN/id`) against its `views.json`, using the fenced `json behaviours` block of
`specs/NNNN-*.md`: at `moment`, one record `in` a collection whose fields match `where` must
match `expect` as a subset. `capture.sh` puts each result (`shown`, `not_shown`, or `unknown`
with a reason for a spec or id not found) in the scenario's entry under `behaviours`. A
`not_shown` or `unknown` result never fails the capture; the order of a block's entries and
of `shows` changes nothing.

The truth sidecar (spec 0275 step 4, Decision 0275-3): `abhelm-truth <scenario>
<capture.json> <truth.json>`, the scenario runner's command, replays the scenario to each
clock moment of the capture and writes each percept there (its tile, tier and subject)
beside its `truth`: `kind` (the creature key), `size`, `traits` (expanded), `parts` (count
per kind) and `seen` (the `trait:`/`part:` keys sight reveals). `capture.sh` merges them,
keyed by scenario, into `truth.json` beside `capture.json`, and `comment.py` shows each
scenario's last moment as a collapsed belief-versus-truth table. The command is built only
with the `showcase-truth` cargo feature (the binary store builds it in its own `cargo build`);
no frontend and not the api enable it (`cargo xtask truth-feature`, in CI's lint job); CI lints and tests it through the
`cargo truth-clippy` and `cargo truth-test` aliases (`.cargo/config.toml`).
Percepts are listed by tile, then content, so spawn order changes nothing.

Until spec 0137 fills the perceived view, screens show only the clock and why each advance
stopped, and `key` is the script's last command (for two-wolves it equals `first`).

## Where it is kept

- The assets go to the pre-release `showcase-YYYY-MM` (UTC month of the capture), made if
  missing.
- Each PR's showcase record, `pr-<N>.json`, goes to the pre-release `showcase-index`. Only
  that PR's runs write it (one concurrency group a PR), so two PRs never overwrite each
  other.
- `manifest.json`, beside the records, is rebuilt from every record on every run
  (`manifest.py merge`, `index.sh`): `{"version": 1, "captures": [...]}`, newest first. Each
  capture is marked `display`: `shown` or `folded` (below). Each
  capture carries its PR's `pr`, `title`, `state` (`open`, `merged` or `closed`), `url`,
  `closed_at` once closed, and its showcase category (Decision 0075-2): `milestone` (its
  title, or `null`: "Unfiled"), `areas` (its `area:*` labels, without the prefix) and `type`
  (from the Conventional Commit title). Then its `commit`, `date`, `release`, `run` and
  `scenarios`. The PR's fields come from the workflow's event, so they are refreshed on
  every capture and when the PR closes.

**Milestones** (spec 0275 step 5, Decision 0275-4): a capture is `shown` when it first shows
a behaviour, is the latest to show one, or is listed in `milestones.json`
(`{"add": [<sha7>…], "remove": [<sha7>…]}`; `remove` wins); every other capture is `folded`.
Folded captures keep their assets. It is a view over the records, so it is recomputed on
every run and does not depend on the order the records are read in.

**Retention** (as in Breach): an open PR keeps its last two captures, and a new capture of a
commit already captured replaces it. On close, merged or not, only the last is kept; no
capture is made on close, and a capture still running is cancelled. The assets let go are
deleted from their release.

## The PR comment

One comment, marked `<!-- showcase-capture -->` and edited in place (`comment.py`,
`post_comment.sh`): a row per scenario with its stills and, below, each named still with a line per behaviour it shows, marked ✅ shown or ❌ not shown, the clip's link, its last tick and
screen count, then the run and a link to the Showcase tab (`tools/site/`, step 8). Once a
capture is published, or a captured PR closes, the workflow dispatches `site-pages.yml` to
rebuild the site.

**Advisory:** every capture step continues on error (`test_workflow.py` checks it). A
failure edits the comment to say so, with the run's link, and the PR's checks stay as they
were. A later push that changes no game path makes no capture, so the comment keeps the
last capture's stills. The run's logs and each scenario's `capture.json` are kept as the `showcase-capture`
artifact for 14 days.

## Playtests (step 12)

The same pipeline with a different scenario source: `.github/workflows/playtest-capture.yml`
runs on a push to `main` that touches `playtests/` (and by hand) and passes `capture.sh` the
agent playtester's recorded scripts, `playtests/*.json`, with the label `playtest` in place
of a PR (`entry.py prefix`: `playtest-<sha7>-<name>`). `playtest_record.py record` joins each
replay to its playtest report (`playtests/<name>.md`) into the playtest record,
`playtests.json` on the pre-release `playtests`. Every run replays every script and replaces
the record whole; `playtest_record.py removed` names the last record's assets the new one doesn't,
and they are deleted. Then `site-pages.yml` is dispatched; the site's Playtests tab reads the
record. Advisory like the showcase: every step continues on error. See `playtests/README.md`.

## Tests

`python3 -m unittest discover -s ci/showcase -p "test_*.py"` (CI's `tooling` job and the
`hook-unittests` pre-commit hook). The workflow's run itself is checked by its runs on game
PRs.
