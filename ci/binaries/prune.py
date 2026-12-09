#!/usr/bin/env python3
"""The prune of the binary store (spec 0075 step 3, Decision 0075-1).

    prune.py [--dry-run]

Run from a full checkout (all history and tags) with GH_TOKEN and GH_REPO set. Keeps:
- forever: the keys whose inputs are a release's (every release tag but the store's own),
  and any asset labelled `release`;
- the keys of the last 20 distinct input trees on main's first-parent history;
- every other key (a PR's, a dispatch's) for 14 days.
Deletes the rest; then, while the store is past 1 GB, the oldest assets it doesn't keep
forever. A store key is `<inputs>-<toolchain>-<profile>-<target>` (store_key.sh), so the
prune works by inputs: a key's assets for every toolchain live and die together under
the age rules. The 1 GB trim goes asset by asset, oldest first.

store.sh labels each asset with where it was first built (`main <sha>`, `pr <n> <sha>`,
`release <sha>`, `dispatch <sha>`). The upload skips a key already stored, so a key first
built on a PR keeps its `pr` label after the merge: main's history, not the label alone,
says which keys are main's.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from datetime import UTC, datetime, timedelta
from pathlib import Path

STORE = "binary-store"
KEEP_MAIN = 20
PR_DAYS = 14
CAP = 1024**3
KEY = re.compile(r"^([0-9a-f]{40}|[0-9a-f]{64})-.+-release-.+\.zip$")
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


@dataclass(frozen=True)
class Asset:
    id: int
    name: str
    label: str
    size: int
    created: datetime


def inputs_of(asset):
    match = KEY.match(asset.name)
    return match.group(1) if match else None


def origin(label):
    return (label or "").split(" ", 1)[0]


def plan(assets, forever, main_history, now, cap=CAP, keep_main=KEEP_MAIN):
    """The assets to delete. `forever`: inputs kept for good; `main_history`: main's
    inputs, newest first."""
    keys = [a for a in assets if inputs_of(a)]
    on_main = set(main_history)
    kept_main = set(list(dict.fromkeys(main_history))[:keep_main])

    def kept_forever(asset):
        return inputs_of(asset) in forever or origin(asset.label) == "release"

    def kept(asset):
        if kept_forever(asset):
            return True
        if inputs_of(asset) in on_main:
            return inputs_of(asset) in kept_main
        return now - asset.created <= timedelta(days=PR_DAYS)

    gone = [a for a in keys if not kept(a)]
    total = sum(a.size for a in assets) - sum(a.size for a in gone)
    for asset in sorted((a for a in keys if kept(a) and not kept_forever(a)), key=lambda a: (a.created, a.name)):
        if total <= cap:
            break
        gone.append(asset)
        total -= asset.size
    return gone


def run(*args, stdin=None):
    return subprocess.run(args, check=True, capture_output=True, text=True, input=stdin, cwd=ROOT).stdout


def build_inputs():
    return run("bash", str(HERE / "store_key.sh"), "--inputs").split()


def inputs_at(revisions):
    """The `<inputs>` part of the store key at each revision, as store_key.sh hashes it;
    a revision this checkout can't resolve is left out."""
    paths = build_inputs()
    queries = [q for r in revisions for q in (f"{r}^{{commit}}", *(f"{r}:{p}" for p in paths))]
    if not queries:
        return []
    out = run("git", "cat-file", "--batch-check=%(objectname)", stdin="".join(f"{q}\n" for q in queries)).splitlines()
    result = []
    for start in range(0, len(out), len(paths) + 1):
        commit, *ids = out[start : start + len(paths) + 1]
        if commit.endswith(" missing"):
            continue
        text = "".join(
            f"{p} {'absent' if i.endswith(' missing') else i}\n" for p, i in zip(paths, ids, strict=True)
        ).encode()
        algo = hashlib.sha256 if len(commit) == 64 else hashlib.sha1
        result.append(algo(b"blob %d\0" % len(text) + text).hexdigest())
    return result


def gh_api(path, *args):
    return run("gh", "api", f"repos/{os.environ['GH_REPO']}/{path}", *args)


def store_assets():
    release = json.loads(gh_api(f"releases/tags/{STORE}"))
    pages = gh_api(f"releases/{release['id']}/assets?per_page=100", "--paginate", "--jq", ".[]")
    return [
        Asset(
            a["id"],
            a["name"],
            a.get("label") or "",
            a["size"],
            datetime.fromisoformat(a["created_at"].replace("Z", "+00:00")),
        )
        for a in map(json.loads, pages.splitlines())
    ]


def forever_inputs():
    tags = gh_api(
        "releases?per_page=100", "--paginate", "--jq", f'.[] | select(.tag_name != "{STORE}") | .tag_name'
    ).split()
    return set(inputs_at(tags))


def main_history():
    commits = run("git", "rev-list", "--first-parent", "origin/main", "--", *build_inputs()).split()
    return list(dict.fromkeys(inputs_at(["origin/main", *commits])))


def delete(asset):
    gh_api(f"releases/assets/{asset.id}", "-X", "DELETE")


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dry-run", action="store_true", help="list, delete nothing")
    args = parser.parse_args(argv)
    assets = store_assets()
    gone = plan(assets, forever_inputs(), main_history(), datetime.now(UTC))
    kept_bytes = sum(a.size for a in assets) - sum(a.size for a in gone)
    verb = "Would delete" if args.dry_run else "Deleted"
    summary = [
        f"### Binary store prune: {verb} {len(gone)} of {len(assets)} assets, {kept_bytes} bytes kept",
        *(f"- `{a.name}` ({a.label or 'no label'}, {a.size} bytes)" for a in gone),
    ]
    if not args.dry_run:
        for asset in gone:
            delete(asset)
    print("\n".join(summary))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as out:
            out.write("\n".join(summary) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
