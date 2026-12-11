"""The next version, from the Conventional Commits since the last `v*` tag.

One source (Decision 0344-4): git-cliff's `[bump]` rules in cliff.toml. With no tag yet the
next version is the workspace version in Cargo.toml.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
KINDS = ("dev", "release")


def workspace_version(repo: Path) -> str:
    text = (repo / "Cargo.toml").read_text()
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not match:
        raise ValueError("Cargo.toml has no workspace version")
    return match.group(1)


def has_release_tag(repo: Path) -> bool:
    tags = subprocess.run(
        ["git", "tag", "--list", "v[0-9]*"], cwd=repo, check=True, capture_output=True, text=True
    )
    return bool(tags.stdout.split())


def next_version(repo: Path = ROOT) -> str:
    if not has_release_tag(repo):
        return workspace_version(repo)
    result = subprocess.run(
        ["git-cliff", "--config", str(ROOT / "cliff.toml"), "--bumped-version"],
        cwd=repo, check=True, capture_output=True, text=True,
    )
    return result.stdout.strip().removeprefix("v")


def build_version(kind: str, short_sha: str, next_: str | None = None) -> str:
    if kind not in KINDS:
        raise ValueError(f"build kind must be one of {', '.join(KINDS)}, not {kind!r}")
    base = next_ or next_version()
    return base if kind == "release" else f"{base}-dev+{short_sha}"


if __name__ == "__main__":
    args = sys.argv[1:]
    print(next_version() if not args else build_version(args[0], args[1]))
