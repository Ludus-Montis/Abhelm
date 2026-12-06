#!/usr/bin/env python3
"""PostToolUse hook on Edit/Write: format a Rust file the agent just changed.

Runs `rustfmt` on the edited `.rs` file when rustfmt is installed and a `rustfmt.toml`
(which sets the edition) is found above it; otherwise does nothing. Never blocks: a file
rustfmt can't parse is left as it is, and CI's `cargo fmt --check` reports it.
"""

import json
import shutil
import subprocess
import sys
from pathlib import Path


def config_above(path: Path):
    for parent in path.resolve().parents:
        for name in ("rustfmt.toml", ".rustfmt.toml"):
            if (parent / name).is_file():
                return parent / name
    return None


def main() -> int:
    try:
        event = json.load(sys.stdin)
        target = Path(event["tool_input"]["file_path"])
    except (ValueError, KeyError, TypeError):
        return 0
    if target.suffix != ".rs" or not target.is_file():
        return 0
    if shutil.which("rustfmt") is None or config_above(target) is None:
        return 0
    subprocess.run(["rustfmt", "--quiet", str(target)], capture_output=True, check=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
