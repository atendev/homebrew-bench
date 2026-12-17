#!/usr/bin/env bash
# clean-target.sh: keep cargo's target/ folders from growing without bound.
# It never runs `cargo clean` and never runs a build. Dry run by default.
#
# Why target/ grows: cargo keeps one unit folder per fingerprint under
# target/<profile>/build/<pkg>/<hash>/ and never deletes the folders of dead
# hashes, and incremental builds add per-hash folders under
# target/<profile>/incremental/. Nothing tells a live unit from a dead one
# (atime is off and cargo does not rewrite a fresh unit), so there is no per-unit
# sweep. The rules are:
#
#   Size cap (every checkout visited): when a profile folder (debug, release,
#     fast, dist, ...) holds more than --cap-gb GB, delete its build/ and
#     incremental/ (plus deps/ and .fingerprint/ from older cargo). That equals a
#     clean of that profile and costs one clean build of it. The binaries at the
#     top of the folder stay.
#   Idle worktrees (--all-worktrees only): a worktree other than the main checkout
#     loses its whole target/ when no file under it is newer than --days days. The
#     main checkout only ever gets the size cap.
#   Lock guard: a checkout is skipped when any target/**/.cargo-*lock file or
#     the shared heavy-job lock (<git-common-dir>/heavy-job.lock) is held, so a build in progress is never touched.
#
# Sizes are disk usage (du -sB1), the same figure as `du -sh`.
# Usage: scripts/clean-target.sh [--yes] [--cap-gb N] [--days N] [--all-worktrees]
#   --yes             delete (default is a dry run that lists every planned deletion)
#   --cap-gb N        profile folder size cap in GB (default 4)
#   --days N          idle age for worktree targets, in days (default 3)
#   --all-worktrees   visit every git worktree, not just this checkout
set -euo pipefail

CAP_GB=4
DAYS=3
YES=0
ALL=0

die() { echo "clean-target: $*" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --yes) YES=1 ;;
    --all-worktrees) ALL=1 ;;
    --cap-gb) CAP_GB="${2:?--cap-gb needs a number}"; shift ;;
    --days) DAYS="${2:?--days needs a number}"; shift ;;
    -h|--help) sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) die "unknown argument: $1" ;;
  esac
  shift
done
[[ "$CAP_GB" =~ ^[0-9]+$ ]] || die "--cap-gb must be a whole number"
[[ "$DAYS" =~ ^[0-9]+$ ]] || die "--days must be a whole number"

CAP_BYTES=$((CAP_GB * 1024 * 1024 * 1024))
SWEEP_DIRS=(build incremental deps .fingerprint)
freed_total=0

human() { numfmt --to=iec --suffix=B "$1"; }
size_of() { du -sB1 "$1" 2>/dev/null | cut -f1; }

lock_held() {
  local target="$1" f common
  common="$(cd "$target/.." && realpath "$(git rev-parse --git-common-dir)")/heavy-job.lock"
  if [ -e "$common" ] && ! flock -n "$common" true 2>/dev/null; then echo "$common"; return 0; fi
  while IFS= read -r f; do
    flock -n "$f" true 2>/dev/null || { echo "$f"; return 0; }
  done < <(find "$target" -maxdepth 3 \( -name '.cargo-*lock' -o -name '.heavy-job.lock' \) -type f 2>/dev/null)
  return 1
}

delete_dir() {
  local dir="$1" bytes="$2" verb="would delete"
  [ "$YES" = 1 ] && verb="deleting"
  printf '    %s %s (%s)\n' "$verb" "$dir" "$(human "$bytes")"
  [ "$YES" = 1 ] && rm -rf -- "$dir"
  freed_total=$((freed_total + bytes))
}

visit_size_cap() {
  local target="$1" lock profile bytes d dsize after
  while IFS= read -r lock; do
    profile="$(dirname "$lock")"
    [ "$profile" = "$target" ] && continue
    bytes="$(size_of "$profile")"
    printf '  %-40s %10s' "${profile#"$target"/}" "$(human "$bytes")"
    if [ "$bytes" -le "$CAP_BYTES" ]; then
      echo "  within ${CAP_GB} GB cap"
      continue
    fi
    echo "  OVER ${CAP_GB} GB cap"
    for d in "${SWEEP_DIRS[@]}"; do
      [ -d "$profile/$d" ] && [ ! -L "$profile/$d" ] || continue
      dsize="$(size_of "$profile/$d")"
      delete_dir "$profile/$d" "$dsize"
    done
    if [ "$YES" = 1 ]; then
      after="$(size_of "$profile")"
      printf '    %s: %s before, %s after\n' "${profile#"$target"/}" "$(human "$bytes")" "$(human "$after")"
    fi
  done < <(find "$target" -maxdepth 3 -name '.cargo-lock' -type f 2>/dev/null | sort)
}

visit_checkout() {
  local checkout="$1" is_main="$2" target held bytes
  target="$checkout/target"
  echo "$checkout"
  if [ ! -d "$target" ] || [ -L "$target" ]; then
    echo "  no target/ folder"
    return
  fi
  if held="$(lock_held "$target")"; then
    echo "  SKIPPED: build in progress, lock held: ${held#"$target"/}"
    return
  fi
  if [ "$is_main" = 0 ] && [ "$ALL" = 1 ] && [ -z "$(find "$target" -type f -newermt "$DAYS days ago" -print -quit 2>/dev/null)" ]; then
    bytes="$(size_of "$target")"
    echo "  idle: no file under target/ newer than $DAYS days"
    delete_dir "$target" "$bytes"
    return
  fi
  visit_size_cap "$target"
}

repo_top="$(git rev-parse --show-toplevel)"

if [ "$ALL" = 0 ]; then
  main_checkout="$(git worktree list --porcelain | awk '/^worktree /{print substr($0,10); exit}')"
  is_main=0
  [ "$repo_top" = "$main_checkout" ] && is_main=1
  visit_checkout "$repo_top" "$is_main"
else
  path=""
  first=1
  prunable=0
  flush() {
    [ -n "$path" ] || return 0
    if [ "$prunable" = 1 ] || [ ! -d "$path" ]; then
      echo "$path"
      echo "  prunable worktree, no folder left"
    elif [ "$first" = 1 ]; then
      visit_checkout "$path" 1
    else
      visit_checkout "$path" 0
    fi
    first=0
  }
  while IFS= read -r line; do
    case "$line" in
      "worktree "*) flush; path="${line#worktree }"; prunable=0 ;;
      prunable*) prunable=1 ;;
    esac
  done < <(git worktree list --porcelain; echo)
  flush
fi

if [ "$YES" = 1 ]; then
  echo "freed about $(human "$freed_total")"
else
  echo "dry run: $(human "$freed_total") would be freed. Pass --yes to delete."
fi
