#!/usr/bin/env bash
# The binary store (spec 0075 step 2, Decision 0075-1): assets on the long-lived
# pre-release `binary-store`, one `<key>.zip` per store key (`store_key.sh`), holding the
# release builds of abhelm-headless and abhelm-glyph, and of abhelm-truth (the truth
# sidecar's command, spec 0275 step 4), built on its own so its `showcase-truth` feature never
# unifies into the frontends' build (Decision 0275-3).
#
#   store.sh fetch <commit> <profile> <target> <dir>
#
# Downloads the key's zip and unzips it into <dir>. On a miss, builds it from <commit>'s
# own tree (a worktree, so the working tree is never built) with the head's pinned
# toolchain (the one the key names), puts it in <dir>, and uploads it when the run may
# write. <profile> is `release`; <target> is the host's triple or a known cross target
# (`cross_targets`, built with `--target` and its linker; spec 0344 step 2).
#
# May write: a push to main, a same-repository PR, a release, workflow_dispatch; never a
# fork's PR, and never outside GitHub Actions. An upload's label says where the key was
# first built (`main <sha>`, `pr <n> <sha>`, `release <sha>`, `dispatch <sha>`), for the
# prune. gh reads the repository from GH_REPO, or the checkout. Every build flag lives here
# or in a build input (check_build_inputs.py), so the key covers it.
set -euo pipefail

store=binary-store
binaries=(abhelm-headless abhelm-glyph)
truth=abhelm-truth
# Cross targets a Linux host builds, each with its linker (spec 0344 step 2, Decision 0344-1).
cross_targets=(x86_64-pc-windows-gnu)

usage() {
	echo "usage: store.sh fetch <commit> <profile> <target> <dir>" >&2
	exit 2
}
[ "$#" -eq 5 ] && [ "$1" = fetch ] || usage
commit="$2" profile="$3" target="$4" dir="$5"
case "$profile" in release) ;; *) echo "store.sh: unknown profile $profile (only release)" >&2; exit 2 ;; esac

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
key="$(bash "$here/store_key.sh" "$commit" "$profile" "$target")"
zip_name="$key.zip"

python=
for candidate in python3 python; do
	if command -v "$candidate" > /dev/null 2>&1 && "$candidate" -c 'import zipfile' > /dev/null 2>&1; then
		python="$candidate"
		break
	fi
done
[ -n "$python" ] || { echo "store.sh: needs Python for zip files" >&2; exit 1; }

work="$(mktemp -d)"
tree=
cleanup() {
	[ -z "$tree" ] || git -C "$root" worktree remove --force "$tree" > /dev/null 2>&1 || true
	rm -rf "$work"
}
trap cleanup EXIT

event_field() { # <key>...: the event payload's field at that path
	"$python" -c 'import json, sys
value = json.load(open(sys.argv[1]))
for key in sys.argv[2:]:
    value = value[key]
print(value)' "${GITHUB_EVENT_PATH:-/nonexistent}" "$@" 2> /dev/null
}

may_write() {
	[ -n "${GITHUB_ACTIONS:-}" ] || return 1
	case "${GITHUB_EVENT_NAME:-}" in
		push) [ "${GITHUB_REF:-}" = refs/heads/main ] ;;
		release | workflow_dispatch) return 0 ;;
		pull_request)
			local head_repo
			head_repo="$(event_field pull_request head repo full_name)" || return 1
			[ -n "$head_repo" ] && [ "$head_repo" = "${GITHUB_REPOSITORY:-}" ]
			;;
		*) return 1 ;;
	esac
}

origin_label() {
	local sha
	sha="$(git -C "$root" rev-parse "$commit^{commit}")"
	case "${GITHUB_EVENT_NAME:-}" in
		push) echo "main $sha" ;;
		pull_request) echo "pr $(event_field pull_request number) $sha" ;;
		release) echo "release $sha" ;;
		*) echo "dispatch $sha" ;;
	esac
}

unzip_into() { # <zip> <dir>: every file executable (zipfile drops the mode)
	mkdir -p "$2"
	"$python" -c 'import os, sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
    for name in z.namelist():
        os.chmod(z.extract(name, sys.argv[2]), 0o755)' "$1" "$2"
}

zip_dir() { # <dir> <zip>: the files directly in <dir>, by name alone
	"$python" -c 'import os, sys, zipfile
with zipfile.ZipFile(sys.argv[2], "w", zipfile.ZIP_DEFLATED) as z:
    for name in sorted(os.listdir(sys.argv[1])):
        z.write(os.path.join(sys.argv[1], name), name)' "$1" "$2"
}

report() { # <how>
	local size
	size="$(wc -c < "$work/$zip_name" | tr -d ' ')"
	echo "store.sh: $zip_name, $size bytes ($1)"
	[ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "- \`$zip_name\`: $size bytes ($1)" >> "$GITHUB_STEP_SUMMARY"
}

# 1. The store has it.
if gh release download "$store" -p "$zip_name" -D "$work" > /dev/null 2>&1 && [ -f "$work/$zip_name" ]; then
	unzip_into "$work/$zip_name" "$dir"
	report fetched
	exit 0
fi

# 2. Build it from the commit's own tree, with the head's pin: the toolchain the key names.
toolchain="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' \
	"$root/rust-toolchain.toml" | head -n 1)"
if command -v rustup > /dev/null 2>&1; then
	rustup toolchain install "$toolchain" --profile minimal > /dev/null 2>&1 || true
fi
host="$(RUSTUP_TOOLCHAIN="$toolchain" rustc -vV | sed -n 's/^host: //p')"
cross=
if [ "$host" != "$target" ]; then
	for known in "${cross_targets[@]}"; do [ "$known" = "$target" ] && cross=1; done
	if [ -z "$cross" ] || [ "$host" != x86_64-unknown-linux-gnu ]; then
		echo "store.sh: $target is not buildable here; accepted: $host (this host), ${cross_targets[*]} (cross, from x86_64-unknown-linux-gnu)" >&2
		exit 1
	fi
	export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
	# RUSTUP_TOOLCHAIN overrides rust-toolchain.toml, so add the target's std by name.
	if command -v rustup > /dev/null 2>&1; then
		rustup target add "$target" --toolchain "$toolchain" > /dev/null 2>&1 || true
	fi
fi

tree="$work/tree"
git -C "$root" worktree add -q --detach "$tree" "$commit^{commit}"
staged="$work/staged"
mkdir -p "$staged"
exe=
case "$target" in *windows*) exe=.exe ;; esac
packages=()
for bin in "${binaries[@]}"; do packages+=(-p "$bin"); done
flags=(--release --locked)
built=target/release
if [ -n "$cross" ]; then
	flags+=(--target "$target")
	built="target/$target/release"
fi
export RUSTUP_TOOLCHAIN="$toolchain"
(cd "$tree" && cargo build "${flags[@]}" "${packages[@]}" \
	&& cargo build "${flags[@]}" -p abhelm-scenario --features showcase-truth --bin "$truth") \
	> "$work/build.log" 2>&1 || { tail -n 30 "$work/build.log" >&2; exit 1; }
for bin in "${binaries[@]}" "$truth"; do
	cp "$tree/$built/$bin$exe" "$staged/"
done
zip_dir "$staged" "$work/$zip_name"
unzip_into "$work/$zip_name" "$dir"

# 3. Upload it, when the run may write.
if ! may_write; then
	report "built, not uploaded: this run may not write"
	exit 0
fi
assets() { gh release view "$store" --json assets --jq '.assets[].name' 2> /dev/null; }
if ! assets > /dev/null; then
	gh release create "$store" --prerelease --title "Binary store" \
		--notes "abhelm-headless and abhelm-glyph, keyed by every build input, toolchain, profile and target (spec 0075, Decision 0075-1). Written by CI only." \
		> /dev/null 2>&1 || assets > /dev/null # another run made it first
fi
if assets | grep -qxF "$zip_name"; then
	report "built, upload skipped: already stored"
elif gh release upload "$store" "$work/$zip_name#$(origin_label)" > /dev/null 2>&1; then
	report "built and uploaded"
elif assets | grep -qxF "$zip_name"; then
	report "built, upload skipped: stored meanwhile"
else
	echo "store.sh: uploading $zip_name failed" >&2
	exit 1
fi
