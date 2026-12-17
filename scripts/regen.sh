#!/usr/bin/env bash
# regen.sh: the only way to start a baseline regen.
# Usage: scripts/regen.sh <generate|panel> [bench baseline args]
# Builds the release binary under the heavy-job lock, then starts
# `nice -n 19 target/release/bench baseline <args> --threads 4` detached, so it
# survives the calling shell. A second call while one runs refuses and names the job.
# Relative paths in the args resolve against the repo root. A killed run resumes from its journal: run the same command again.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="$REPO/target"
REGEN_LOCK="$TARGET/.regen.lock"
JOB_FILE="$TARGET/.regen.job"
LOG_DIR="$TARGET/regen"
BIN="$TARGET/release/bench"
MAX_THREADS=4

die() { echo "regen: $*" >&2; exit 2; }

case "${1:-}" in
  generate | panel) ;;
  *) die "usage: scripts/regen.sh <generate|panel> [bench baseline args]; e.g. generate --spells" ;;
esac

args=("$@")
threads_given=0
for ((i = 0; i < ${#args[@]}; i++)); do
  case "${args[i]}" in
    --threads)
      threads_given=1
      value="${args[i + 1]:-}"
      [[ "$value" =~ ^[0-9]+$ ]] && [ "$value" -le "$MAX_THREADS" ] && [ "$value" -ge 1 ] || die "--threads must be 1 to $MAX_THREADS (the CPU rules)"
      ;;
    --threads=*)
      threads_given=1
      value="${args[i]#--threads=}"
      [[ "$value" =~ ^[0-9]+$ ]] && [ "$value" -le "$MAX_THREADS" ] && [ "$value" -ge 1 ] || die "--threads must be 1 to $MAX_THREADS (the CPU rules)"
      ;;
    --allow-debug) die "--allow-debug is for tests; a regen runs the release binary" ;;
  esac
done
[ "$threads_given" = 1 ] || args+=(--threads "$MAX_THREADS")

mkdir -p "$TARGET" "$LOG_DIR"
exec 9>"$REGEN_LOCK"
if ! flock -n 9; then
  echo "regen: another regen is running: $(cat "$JOB_FILE" 2>/dev/null || echo 'job file missing')" >&2
  exit 1
fi

echo "pid=$$ (building release) args=baseline ${args[*]}" >"$JOB_FILE"
VB_PROFILE=release "$REPO/.agents/skills/verify-homebrew-bench/scripts/vb" build >&2

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
log="$LOG_DIR/$stamp-$1.log"
cd "$REPO"
setsid nohup nice -n 19 "$BIN" baseline "${args[@]}" </dev/null >"$log" 2>&1 &
pid=$!
echo "pid=$pid started=$stamp log=$log args=baseline ${args[*]}" >"$JOB_FILE"

echo "regen: started pid $pid"
echo "regen: log $log (progress lines on stderr, the result JSON at the end)"
echo "regen: follow it with: tail -f $log"
echo "regen: if it dies, run the same command again; the journal beside --out resumes it"
