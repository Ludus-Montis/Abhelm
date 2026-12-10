#!/usr/bin/env bash
# The showcase capture (spec 0003 step 7b): every scenario in scenarios/ played headless
# through the glyph frontend's renderer (`abhelm-glyph capture`, step 7a), its screens
# encoded into a clip and cut into stills. Run from the repo root (abhelm-glyph reads
# content/ from there) by .github/workflows/showcase-capture.yml, with the binaries fetched
# from the binary store (ci/binaries/store.sh, Decision 0075-1).
#
# Usage: ci/showcase/capture.sh <pr|label> <sha> <release> <run-url> <bin-dir> <out-dir> [scenario...]
# The scenarios default to scenarios/*.json; the playtest capture (step 12) passes the
# playtester's recorded scripts, playtests/*.json, with the label `playtest`.
# Writes into <out-dir>: assets/ (pr<N>-<sha7>-<scenario>.webm or <label>-<sha7>-<scenario>.webm,
# a -<still>.webp per still: the clock's moments that changed, the inspect screens, each named
# after the behaviour it shows) and capture.json (the capture's entry in the
# PR's record, or the runs the playtest record is built from) and truth.json (the truth
# sidecar, spec 0275 step 4: each scenario's percepts at each moment beside what they are in
# truth, from `abhelm-truth`; for review only, Decision 0275-3).
set -euo pipefail

pr=$1 sha=$2 release=$3 run_url=$4 bin=$5 out=$6
shift 6
# By default only a scenario that `shows` a behaviour is captured (Decision 0275-2); the
# others still play in the golden runs. Scenarios named on the command line (the playtest's
# recorded scripts) are captured as given.
if [ "$#" -eq 0 ]; then
  for path in scenarios/*.json; do
    case "$path" in *'*'*) continue ;; esac
    if jq -e '(.shows // []) | length > 0' "$path" > /dev/null; then set -- "$@" "$path"
    else echo "== $(basename "$path" .json): shows nothing, not captured"; fi
  done
fi
here=$(cd "$(dirname "$0")" && pwd)
RATE=30                  # screens a second: a screen is 33 ticks, so about real time
MAX_BYTES=$((5 * 1024 * 1024))
base="https://github.com/${GITHUB_REPOSITORY:-Ludus-Montis/abhelm}/releases/download/$release"
mkdir -p "$out/assets" "$out/work" "$out/entries" "$out/truths"
work=$out/work

i=0
for path in "$@"; do
  case "$path" in *'*'*) continue ;; esac   # an unmatched glob: no scenarios there
  i=$((i + 1))
  name=$(basename "$path" .json)
  screens="$work/$name"
  prefix=$(python3 "$here/entry.py" prefix "$pr" "$sha" "$name")
  echo "== $name: capturing"
  "$bin/abhelm-glyph" capture "$path" "$screens" > "$work/$name.log" 2>&1 \
    || { tail -n 30 "$work/$name.log"; exit 1; }
  # The clip's frames, in order (entry.py frames): the clock's screens, then each inspect
  # screen held (spec 0137 step 11), linked as a numbered sequence for ffmpeg.
  mkdir -p "$screens/clip"
  count=0
  while read -r file; do
    ln -s "../$file" "$(printf '%s/clip/frame%08d.ppm' "$screens" "$count")"
    count=$((count + 1))
  done < <(python3 "$here/entry.py" frames "$screens/capture.json")
  echo "== $name: $count frames, encoding"
  clip="$out/assets/$prefix.webm"
  ffmpeg -nostdin -loglevel error -y -framerate "$RATE" -i "$screens/clip/frame%08d.ppm" \
    -c:v libvpx-vp9 -b:v 0 -crf 36 -row-mt 1 -pix_fmt yuv420p "$clip"
  if [ "$(stat -c %s "$clip")" -gt "$MAX_BYTES" ]; then
    rate=$((MAX_BYTES * 8 * 9 / 10 * RATE / count))
    ffmpeg -nostdin -loglevel error -y -framerate "$RATE" -i "$screens/clip/frame%08d.ppm" \
      -c:v libvpx-vp9 -b:v "$rate" -maxrate "$rate" -row-mt 1 -pix_fmt yuv420p "$clip"
  fi
  # The behaviours the scenario shows, checked against its recorded view (spec 0275 step 2).
  python3 "$here/behaviours.py" check "$path" "$screens/views.json" "$here/../../specs" \
    > "$work/$name.behaviours.json"
  # A behaviour's inspect still is named after it, and equal clock stills are left out.
  python3 "$here/entry.py" stills "$screens/capture.json" "$work/$name.behaviours.json" | while read -r moment file; do
    ffmpeg -nostdin -loglevel error -y -i "$screens/$file" \
      -c:v libwebp -quality 85 "$out/assets/$prefix-$moment.webp"
  done
  cp "$screens/capture.json" "$work/$name.capture.json"
  # What each percept is in truth at each moment (spec 0275 step 4), keyed by the scenario.
  "$bin/abhelm-truth" "$path" "$screens/capture.json" "$work/$name.truth.json" \
    > "$work/$name.truth.log" 2>&1 || { tail -n 30 "$work/$name.truth.log"; exit 1; }
  jq --arg name "$name" '{($name): .}' "$work/$name.truth.json" \
    > "$out/truths/$(printf '%02d' "$i")-$name.json"
  python3 "$here/entry.py" entry "$screens/capture.json" "$base" "$prefix" "$work/$name.behaviours.json" \
    > "$out/entries/$(printf '%02d' "$i")-$name.json"
  rm -rf "$screens"
done
[ "$i" -gt 0 ] || { echo "no scenarios to capture"; exit 1; }

jq -s --arg commit "$sha" --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --arg release "$release" --arg run "$run_url" \
  '{commit: $commit, date: $date, release: $release, run: $run, scenarios: .}' \
  "$out"/entries/*.json > "$out/capture.json"
jq -s 'add' "$out"/truths/*.json > "$out/truth.json"
ls -l "$out/assets"
