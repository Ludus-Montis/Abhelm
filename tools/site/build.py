#!/usr/bin/env python3
"""Builds the Pages site (spec 0003 step 8): a static shell whose tabs are folders
(Showcase, Playtests, Metrics, Devlog), from data fetched in CI and never committed.

Usage: build.py <out> <manifest.json> <metrics-history> <devlog> <playtests.json>
  <manifest.json>    the showcase manifest (`ci/showcase/manifest.py merge`); a missing
                     file is an empty manifest
  <metrics-history>  one folder per push to main, each with `metrics.json` and `run.json`
                     ({"date", "commit"}), as `fetch_metrics.sh` writes them
  <devlog>           the `devlog/` folder
  <playtests.json>   the playtest record (`ci/showcase/playtest_record.py`, step 12); a missing
                     file is no playtests
"""
import json
import os
import re
import shutil
import sys

import devlog_tab
import metrics_tab
import playtests_tab
import showcase_tab
from page import TABS, layout, link

HERE = os.path.dirname(os.path.abspath(__file__))
ENTRY = re.compile(r"(\d{4}-\d{2}-\d{2})-[a-z0-9-]+\.md")


def _read_json(path: str, missing: dict) -> dict:
    if not os.path.isfile(path):
        return missing
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def read_metrics_history(folder: str) -> list:
    runs = []
    for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        run_path = os.path.join(folder, name, "run.json")
        metrics_path = os.path.join(folder, name, "metrics.json")
        if not (os.path.isfile(run_path) and os.path.isfile(metrics_path)):
            continue
        with open(run_path, encoding="utf-8") as f:
            run = json.load(f)
        with open(metrics_path, encoding="utf-8") as f:
            run["metrics"] = json.load(f)
        runs.append(run)
    return sorted(runs, key=lambda run: run["date"], reverse=True)


def read_devlog(folder: str) -> list:
    entries = []
    for name in os.listdir(folder) if os.path.isdir(folder) else []:
        matched = ENTRY.fullmatch(name)
        if not matched:
            continue
        with open(os.path.join(folder, name), encoding="utf-8") as f:
            entries.append({"slug": name[:-3], "date": matched.group(1), "text": f.read()})
    return sorted(entries, key=lambda entry: entry["slug"], reverse=True)


def _home() -> str:
    # Older showcase comments link `#showcase`: send a tab's hash to its folder.
    tabs = " · ".join(f'<a href="{link(name)}">{label}</a>' for name, label in TABS)
    return layout("Abhelm", "", (
        "<h1>Abhelm</h1><p>A top-down, simulation-driven RPG: you see the world only as your "
        f"character understands it.</p><p>{tabs}</p>"
        "<script>var t=location.hash.slice(1);"
        f"if({json.dumps([name for name, _ in TABS])}.indexOf(t)>=0)"
        f"location.replace('{link('')}'+t+'/')</script>"
    ))


def build(out: str, manifest: dict, runs: list, entries: list, playtests=None) -> None:
    built = {"": _home()}
    built.update(showcase_tab.pages(manifest))
    built.update(playtests_tab.pages(playtests or {}))
    built.update(metrics_tab.pages(runs))
    built.update(devlog_tab.pages(entries))
    for folder, page in built.items():
        os.makedirs(os.path.join(out, folder), exist_ok=True)
        with open(os.path.join(out, folder, "index.html"), "w", encoding="utf-8") as f:
            f.write(page)
    shutil.copy(os.path.join(HERE, "style.css"), os.path.join(out, "style.css"))


def main(arguments: list) -> int:
    if len(arguments) != 5:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    out, manifest_path, history, devlog_folder, playtests_path = arguments
    manifest = _read_json(manifest_path, {"version": 1, "captures": []})
    build(out, manifest, read_metrics_history(history), read_devlog(devlog_folder),
          _read_json(playtests_path, {}))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
