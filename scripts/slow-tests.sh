#!/usr/bin/env bash
# slow-tests.sh: list every test over a time limit in the bench-core lib and bench cli binaries.
# Usage: scripts/slow-tests.sh [seconds]   (default 10; SLOW_TEST_PROFILE=fast to use another cargo profile)
# A report, not a gate: it always exits 0. It runs the tests under nice and the heavy-job lock,
# with RUSTC_BOOTSTRAP=1 so the stable toolchain accepts --report-time.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LIMIT="${1:-10}"
[[ "$LIMIT" =~ ^[0-9]+([.][0-9]+)?$ ]] || { echo "slow-tests: seconds must be a number" >&2; exit 2; }
PROFILE_ARGS=()
[ -n "${SLOW_TEST_PROFILE:-}" ] && PROFILE_ARGS=(--profile "$SLOW_TEST_PROFILE")

cd "$REPO"
LOCK="$(git rev-parse --git-common-dir)/heavy-job.lock"
OUT="$(mktemp)"
INCOMPLETE=""
trap 'rm -f "$OUT"' EXIT

run() {
  echo "== $1" >&2
  shift
  RUSTC_BOOTSTRAP=1 flock "$LOCK" nice -n 19 cargo test "${PROFILE_ARGS[@]}" "$@" -- -Z unstable-options --report-time >>"$OUT" 2>&1
}

run "bench-core lib" -p bench-core --lib
run "bench cli" -p bench --test cli

if grep -qE '^test .* \.\.\. FAILED|^error(\[E[0-9]+\])?:' "$OUT"; then
  INCOMPLETE=" (INCOMPLETE: a build or test failed, see cargo test)"
  echo "slow-tests: a build or a test failed; times below may be partial" >&2
fi

echo "Tests over ${LIMIT}s${INCOMPLETE}:"
awk -v limit="$LIMIT" '
  /^test .* \.\.\. (ok|FAILED) <[0-9.]+s>$/ {
    t = $NF; gsub(/[<>s]/, "", t)
    if (t + 0 > limit + 0) printf "%8.2fs  %s\n", t, $2
  }' "$OUT" | sort -rn | { grep . || echo "  none"; }
exit 0
