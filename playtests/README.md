# playtests: the agent playtester's recorded runs

Spec 0003 step 12. Each run of the agent playtester (once H1 has a playable loop,
`docs/process/workflow.md`, Reflection) is two files here:

- `<name>.json`: the **playtest script**, the run recorded as a scenario (the format of
  `scenarios/`: seed, actors, command script, last tick), so it replays exactly.
- `<name>.md`: the **playtest report**, what it learned and where it got stuck, in the
  Markdown a devlog entry uses (`devlog/README.md`). A script without one shows "No report."

When either lands on `main`, `.github/workflows/playtest-capture.yml` replays every script
through the showcase capture (`ci/showcase/capture.sh`, assets named
`playtest-<sha7>-<name>`) and publishes the playtest record (`ci/showcase/playtest_record.py`,
`playtests.json` on the `playtests` pre-release), which the site's Playtests tab shows
(`tools/site/playtests_tab.py`). The owner's own playtest notes go to `docs/playtests/`
(Decision 0076-1), not here.
