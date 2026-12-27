#!/usr/bin/env bash
# Timing harness for ticket 126. Source it from the repo root, then: m <label> <command...>
# Waits for a quiet window, holds the shared heavy-job lock, appends one row to $RAW.
ROOT=$(git rev-parse --show-toplevel)
LOCK=$(git rev-parse --path-format=absolute --git-common-dir)/heavy-job.lock
RAW=$ROOT/.plan/maps/engine-overhaul/assets/126-raw-timings.log
OUT=$ROOT/target/m126/out
mkdir -p "$OUT"
busy() { ps -eo stat=,comm= | awk '$1!~/^Z/ && $2~/^(cargo|rustc|bench|rust-lld)$|^(bench_core|cli|calibration|skill)-/' | grep -q .; }
m() {
  local label=$1 s e rc after load; shift
  exec 9>"$LOCK"; flock 9
  while busy || awk '{exit !($1>20)}' /proc/loadavg; do flock -u 9; sleep 15; flock 9; done
  load=$(cut -d' ' -f1 /proc/loadavg)
  TIMEFORMAT='%R %U %S'
  { time nice -n 19 "$@" >"$OUT/$label.out" 2>"$OUT/$label.err" 9>&-; } 2>"$OUT/$label.time"
  rc=$?; after=quiet; busy && after=BUSY
  flock -u 9
  printf '%s\t%s\trc=%s\tload=%s\tafter=%s\n' "$label" "$(cat "$OUT/$label.time")" "$rc" "$load" "$after" | tee -a "$RAW"
}
