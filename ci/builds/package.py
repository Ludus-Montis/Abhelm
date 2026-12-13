"""Assembles a playable package (spec 0344 step 3, Decision 0344-1).

`package(store_zip, tree, stamp)` is a pure function: the zip's bytes depend only on the
store zip, the tree's `content/` and `scenarios/`, and the stamp. Entries are sorted and
carry a fixed timestamp, so the order of the inputs never changes the zip or its checksum.
Every file in the store zip is packaged: no frontend is named, except that the README's run
lines use `abhelm-headless` when it is among them.

CLI (the workflow's shell):
  package.py build <store.zip|dir> <tree> <out-dir> <version> <commit> <store-key> <target> <source>
  package.py sums <out-dir>      # writes SHA256SUMS beside the zips
"""

import hashlib
import io
import json
import sys
import zipfile
from pathlib import Path

TIMESTAMP = (1980, 1, 1, 0, 0, 0)
RUNNER = "abhelm-headless"
SHIPPED = ("content", "scenarios")


def file_name(version: str, target: str) -> str:
    return f"abhelm-{version.replace('+', '_')}-{target}.zip"


def readme(stamp: dict, binaries: list[str], scenarios: list[str]) -> str:
    windows = "windows" in stamp["target"]
    sep = "\\" if windows else "/"
    prefix = ".\\" if windows else "./"
    lines = [
        f"Abhelm {stamp['version']} for {stamp['target']}",
        f"Commit {stamp['commit']}, made for {stamp['source']}. build.json holds the stamp.",
        "",
        "Unzip this folder anywhere and run from inside it. No install and no Rust needed.",
        "",
    ]
    exe = RUNNER + (".exe" if windows else "")
    if exe in binaries:
        lines.append("Run a scenario:")
        lines += [f"  {prefix}{exe} scenarios{sep}{s}" for s in scenarios]
    else:
        lines.append("Programs in this package: " + ", ".join(binaries))
    lines.append("")
    if windows:
        lines += [
            "Windows may say 'Windows protected your PC' (SmartScreen, unknown publisher):",
            "the package is unsigned. Choose 'More info', then 'Run anyway'.",
            "",
        ]
    lines += [
        "A program looks for content/ beside itself first, then in the working directory.",
        "A symlinked program looks beside the link (not its target), then in the working",
        "directory: run it from this folder.",
        "",
        "Check a download against SHA256SUMS; `gh attestation verify <zip> --repo "
        "Ludus-Montis/abhelm` checks its build provenance.",
        "",
    ]
    return "\n".join(lines)


def package(store_zip: bytes, tree: Path, stamp: dict) -> bytes:
    entries: dict[str, tuple[bytes, int]] = {}
    with zipfile.ZipFile(io.BytesIO(store_zip)) as store:
        for info in store.infolist():
            if not info.is_dir():
                entries[info.filename] = (store.read(info), 0o755)
    binaries = sorted(entries)
    for folder in SHIPPED:
        for path in sorted((tree / folder).rglob("*")):
            if path.is_file():
                entries[path.relative_to(tree).as_posix()] = (path.read_bytes(), 0o644)
    scenarios = sorted(p.name for p in (tree / "scenarios").glob("*.json"))
    entries["build.json"] = (
        (json.dumps(stamp, indent=2, sort_keys=True) + "\n").encode(), 0o644)
    entries["README.txt"] = (readme(stamp, binaries, scenarios).encode(), 0o644)
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name in sorted(entries):
            data, mode = entries[name]
            info = zipfile.ZipInfo(name, TIMESTAMP)
            info.external_attr = (0o100000 | mode) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)
    return out.getvalue()


def store_bytes(path: Path) -> bytes:
    """The store zip's bytes: a zip as is, or a folder `store.sh fetch` unzipped, re-zipped."""
    if path.is_file():
        return path.read_bytes()
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        for f in sorted(p for p in path.iterdir() if p.is_file()):
            z.writestr(f.name, f.read_bytes())
    return out.getvalue()


def sha256sums(files: list[Path]) -> str:
    return "".join(
        f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n"
        for f in sorted(files, key=lambda f: f.name)
    )


def main(argv: list[str]) -> int:
    if len(argv) == 10 and argv[1] == "build":
        store, tree, out, version, commit, key, target, source = argv[2:]
        stamp = dict(version=version, commit=commit, store_key=key, target=target, source=source)
        data = package(store_bytes(Path(store)), Path(tree), stamp)
        dest = Path(out) / file_name(version, target)
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
        print(dest)
        return 0
    if len(argv) == 3 and argv[1] == "sums":
        out = Path(argv[2])
        (out / "SHA256SUMS").write_text(sha256sums(list(out.glob("*.zip"))))
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
