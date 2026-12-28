#!/usr/bin/env bash
# Profile target/p109/{before,after}/bench, skipping any that already has a good profile.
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

# A recording without modules, samples or symbols cannot be read.
usable() {
  [[ -f $1 ]] && python3 -I -c 'import gzip, json, sys
p = json.load(gzip.open(sys.argv[1]))
s = json.load(open(sys.argv[1][:-3] + ".syms.json"))
sys.exit(not (p["libs"] and s["data"] and sum(len(t["samples"]["stack"]) for t in p["threads"]) > 100))' "$1"
}

for label in before after; do
  bin=$repo/target/p109/$label/bench
  [[ -x $bin ]] || { echo "Missing $bin"; exit 1; }
  out=$here/$label
  usable "$out/bane.json.gz" && usable "$out/curve.json.gz" && continue
  echo "Profiling the '$label' build (about a minute)..."
  mkdir -p "$out"
  work=$(mktemp -d)
  export BENCH_HOME=$work/home
  cd "$repo"
  profile "$out/bane.json.gz" batch --test-spell bane --threads 1 --fights 3 --out "$work/bane"
  profile "$out/curve.json.gz" baseline generate --fights 1 --threads 1 --out "$work/curve.json"
  for f in bane curve; do
    usable "$out/$f.json.gz" || { echo "The '$label' $f profile is unusable. Tell the agent."; exit 1; }
  done
done
echo "All four profiles are good. Saved under $here"
