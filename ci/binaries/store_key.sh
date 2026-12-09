#!/usr/bin/env bash
# The key a built binary is stored under in the `binary-store` pre-release (spec 0075,
# Decision 0075-1):
#
#   store_key.sh <commit> <profile> <target>
#   -> <inputs>-<toolchain>-<profile>-<target>
#   store_key.sh --inputs
#   -> the build input paths, one per line
#
# <inputs> is one hash over the git ids, at <commit>, of every build input path (an absent
# path hashes as absent, so adding one changes the key). Content, scenarios and schemas are
# read at run time, so they are not inputs. check_build_inputs.py keeps every build flag
# inside these paths, and test_store_key.py fails if a workspace member falls outside them.
# The toolchain is the pin of the checkout running this script (the head), not of <commit>.
set -euo pipefail

BUILD_INPUTS=(crates frontends xtask Cargo.toml Cargo.lock .cargo rust-toolchain.toml)

if [ "$#" -eq 1 ] && [ "$1" = "--inputs" ]; then
	printf '%s\n' "${BUILD_INPUTS[@]}"
	exit 0
fi
if [ "$#" -ne 3 ] || [ -z "$1" ] || [ -z "$2" ] || [ -z "$3" ]; then
	echo "usage: store_key.sh <commit> <profile> <target> | store_key.sh --inputs" >&2
	exit 2
fi
commit="$1" profile="$2" target="$3"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
pin="$root/rust-toolchain.toml"
toolchain="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$pin" | head -n 1)"
if [ -z "$toolchain" ]; then
	echo "store_key.sh: no channel in $pin" >&2
	exit 1
fi

commit="$(git -C "$root" rev-parse --verify "$commit^{commit}")"
inputs="$(
	for path in "${BUILD_INPUTS[@]}"; do
		id="$(git -C "$root" rev-parse --verify --quiet "$commit:$path" || echo absent)"
		printf '%s %s\n' "$path" "$id"
	done | git -C "$root" hash-object --stdin
)"
echo "$inputs-$toolchain-$profile-$target"
