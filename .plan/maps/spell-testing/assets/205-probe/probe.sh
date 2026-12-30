#!/bin/sh
# probe.sh <bench binary> <label> <spell ids...>; outputs go to $PROBE_OUT, compare with sum.py.
set -u
here=$(cd "$(dirname "$0")" && pwd)
out=${PROBE_OUT:?set PROBE_OUT to a scratch folder}
bin=$(realpath "$1"); L=$2; shift 2
mkdir -p "$out/home"
for id in "$@"; do
  extra=; [ "$id" = snare ] && extra="--spell $here/snare.json"
  (cd "$out" && BENCH_HOME="$out/home" nice -n 19 "$bin" batch --test-spell "$id" $extra --fights 500 --threads 4 >"$out/$L-$id.out" 2>"$out/$L-$id.err") || echo FAIL "$L" "$id"
done
