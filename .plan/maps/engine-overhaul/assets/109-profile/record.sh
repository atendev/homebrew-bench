#!/usr/bin/env bash
# Profile every binary in target/p109/<label>/ that has no saved profile yet.
# Runs inside the throwaway container that wizard.sh starts.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../../../.." && pwd)
samply=/home/aten/.cargo/bin/samply
lock=$(cd "$repo" && realpath "$(git rev-parse --git-common-dir)")/heavy-job.lock

profile() { # out-file, bench args...
  local out=$1; shift
  flock "$lock" nice -n 19 "$samply" record --save-only --rate 4000 --unstable-presymbolicate -o "$out" -- "$bin" "$@" >/dev/null
}

done_any=0
for bin in "$repo"/target/p109/*/bench; do
  label=$(basename "$(dirname "$bin")")
  out=$here/$label
  [[ -f $out/curve.json.gz ]] && continue
  echo "Profiling the '$label' build (about a minute)..."
  mkdir -p "$out"
  work=$(mktemp -d)
  export BENCH_HOME=$work/home
  cd "$repo"
  profile "$out/bane.json.gz" batch --test-spell bane --threads 1 --fights 3 --out "$work/bane"
  profile "$out/curve.json.gz" baseline generate --fights 1 --threads 1 --out "$work/curve.json"
  done_any=1
done
(( done_any )) && echo "Profiles saved under $here" || echo "Nothing new to profile."
