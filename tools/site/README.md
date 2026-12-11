# tools/site: the Pages site

Spec 0003 step 8, ported from Breach's `tools/site/`. The site lives at
<https://ludus-montis.github.io/Abhelm/>: a static shell whose tabs are folders, each page a
plain HTML file with no script.

| Tab | Folder | Built from |
|---|---|---|
| Showcase | `showcase/`, and one page per filter: `showcase/area/<area>/`, `showcase/type/<type>/`, `showcase/state/<state>/` | `manifest.json` on the `showcase-index` pre-release (`ci/showcase/`, step 7b) |
| Playtests | `playtests/` | `playtests.json` on the `playtests` pre-release (`ci/showcase/playtest_record.py`, step 12): the last replay of each of the agent playtester's scripts, its clip, stills and playtest report |
| Metrics | `metrics/` | the `gate1-metrics` artifact of each push to `main` (`metrics.yml`, step 3); artifacts expire after 90 days, so the tab shows about the last 90 days |
| Devlog | `devlog/`, one page per entry `devlog/<date-slug>/` | `devlog/YYYY-MM-DD-<slug>.md` |

**Showcase** (Decision 0075-2): each PR's captures appear under its milestone, a PR with no
milestone under "Unfiled". The milestone with the newest capture comes first, "Unfiled"
last; within a milestone the PR with the newest capture comes first, and a PR's captures
read newest first. Each capture plays its clip on the page (a `<video>`, its first still as poster, fetched only when played), shows its named stills (each with the captions and results of the behaviours it shows, and the inspect stills) and links the clip for download. A capture the manifest marks `folded` is listed in a `<details>` history under its milestone (Decision 0275-4). A filter is a page per area label,
type and state, so a filter shows only the PRs that carry it.

## Build and deploy

`.github/workflows/site-pages.yml` runs on push to `main`, by hand, and when a showcase
capture publishes or a captured PR closes (`showcase-capture.yml` dispatches it), and when
a playtest capture publishes (`playtest-capture.yml`, step 12). It fetches
the data (`gh release download`, `fetch_metrics.sh`), builds with
`build.py <out> <manifest.json> <metrics-history> <devlog> <playtests.json>` and deploys to Pages. The data is
never committed. The Pages source must be GitHub Actions (owner checklist, issue #7).

Modules: `page.py` (the shell and tabs), `showcase_tab.py`, `playtests_tab.py` (a replay
shown as a showcase scenario is, its report rendered as a devlog entry is), `metrics_tab.py`,
`devlog_tab.py` (a small Markdown renderer for what an entry uses; HTML is escaped and
`<!-- owner: … -->` markers left out), `style.css`.

## Tests

`python3 -m unittest discover -s tools/site -p "test_*.py"` (CI's `tooling` job and the
`hook-unittests` pre-commit hook).
