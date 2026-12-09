#!/usr/bin/env bash
# Fetches the Metrics tab's history (spec 0003 step 8): every unexpired `gate1-metrics`
# artifact, which only pushes to main upload (metrics.yml, step 3). Each becomes a folder
# <out>/<artifact id>/ holding its metrics.json and a run.json ({"date", "commit"}).
#
# Usage: tools/site/fetch_metrics.sh <out>   (needs GH_TOKEN and GH_REPO)
set -euo pipefail

out=$1
mkdir -p "$out"
page=1
while :; do
  rows=$(gh api "repos/$GH_REPO/actions/artifacts?name=gate1-metrics&per_page=100&page=$page" \
    --jq '.artifacts[] | select(.expired | not)
          | "\(.id) \(.created_at) \(.workflow_run.head_sha // "unknown")"')
  [ -z "$rows" ] && break
  while read -r id date commit; do
    dir="$out/$id"
    mkdir -p "$dir"
    gh api "repos/$GH_REPO/actions/artifacts/$id/zip" > "$dir/artifact.zip"
    unzip -qo "$dir/artifact.zip" metrics.json -d "$dir" || { rm -rf "$dir"; continue; }
    rm "$dir/artifact.zip"
    printf '{"date": "%s", "commit": "%s"}\n' "$date" "$commit" > "$dir/run.json"
  done <<< "$rows"
  page=$((page + 1))
done
echo "$(find "$out" -name run.json | wc -l) metrics runs fetched."
