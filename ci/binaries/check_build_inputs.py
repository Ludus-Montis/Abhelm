"""Fail if a build flag is set outside the build inputs (spec 0075 step 1, Decision 0075-1).

The binary store keys a binary by the git ids of every build input path, the pinned
toolchain, the profile and the target. A flag set elsewhere (a workflow's RUSTFLAGS, a
script's --features) would change a build without changing its key, so a stored binary
could be used for code it wasn't built from. This check keeps every such flag inside the
build inputs. The store's own helper (ci/binaries/) may set RUSTUP_TOOLCHAIN to the pin,
and `.claude/` is session tooling that names flags without building, so both are exempt.

Usage: python3 ci/binaries/check_build_inputs.py   (scans the files git tracks)
"""

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]

# The build inputs (as store_key.sh lists them), the store's helper, and session tooling.
ALLOWED_PREFIXES = (
    "crates/",
    "frontends/",
    "xtask/",
    ".cargo/",
    "ci/binaries/",
    ".claude/",
)
ALLOWED_FILES = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml"}

# Files that run or configure a build: workflows, scripts, configs. Prose (.md) isn't.
SCANNED_SUFFIXES = {".yml", ".yaml", ".sh", ".bash", ".py", ".ps1", ".bat", ".cmd", ".toml"}

BUILD_FLAG = re.compile(r"RUSTFLAGS|CARGO_PROFILE_\w*|CARGO_BUILD_\w*|--features\b|target-cpu|RUSTUP_TOOLCHAIN")


@dataclass(frozen=True)
class Finding:
    path: str
    line: int
    text: str


def _scanned(rel: str) -> bool:
    return rel not in ALLOWED_FILES and not rel.startswith(ALLOWED_PREFIXES) and Path(rel).suffix in SCANNED_SUFFIXES


def find_build_inputs(root: Path, paths: list[str]) -> list[Finding]:
    """Every non-comment line, in the scanned files among `paths`, that sets a build flag."""
    findings = []
    for rel in sorted(p for p in paths if _scanned(p)):
        try:
            text = (root / rel).read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        for number, line in enumerate(text.splitlines(), start=1):
            stripped = line.strip()
            if not stripped.startswith("#") and BUILD_FLAG.search(stripped):
                findings.append(Finding(rel, number, stripped))
    return findings


def tracked_files(root: Path) -> list[str]:
    out = subprocess.run(["git", "ls-files"], cwd=root, check=True, capture_output=True, text=True).stdout
    return out.splitlines()


def main() -> int:
    findings = find_build_inputs(REPO_ROOT, tracked_files(REPO_ROOT))
    for f in findings:
        print(f"{f.path}:{f.line}: sets a build flag outside the build inputs: {f.text}")
    if findings:
        print(
            "Move the setting into a build input (Cargo.toml, .cargo/config.toml or the "
            "toolchain pin) so the binary store's key covers it (Decision 0075-1)."
        )
        return 1
    print("check_build_inputs: no build flag is set outside the build inputs.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
