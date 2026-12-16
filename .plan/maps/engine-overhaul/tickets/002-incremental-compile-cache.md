---
id: 002
title: Incremental compile cache
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

May dev, test and a release-style `fast` profile keep cargo's incremental cache on, with a cleanup script, instead of `incremental = false`?

Facts:
- `Cargo.toml:47-50` turns it off, with the comment "otherwise grows to tens of GB in target/". That was a deliberate choice, so undoing it is the user's call.
- Measured cache size: 334 MB debug plus 122 MB release per `target/` folder. The audit's guess is that the tens of GB came from many worktrees, each with its own `target/`. Five worktrees exist now.
- Measured gain: a test build after an engine edit goes from 20.6 s to 5.6 s. A release build after an edit goes from 32.7 s to 3.8 s.

Options:
1. On everywhere, with a script that deletes `target/*/incremental` folders older than a few days and the targets of dead worktrees (recommended).
2. On in the main checkout only. Children in worktrees stay non-incremental.
3. Off. Then the crate split is the only compile-time lever left (see [Split bench-core into crates?](069-split-bench-core-into-crates.md)).

## Done when

- [x] The choice is recorded.
- [x] If on: the cleanup rule is stated (age limit, and who or what runs it).
- [x] The Resolution says what [Dev and test build profiles](024-dev-and-test-build-profiles.md) must do.

## Notes

- Skills: `grilling`.
- Sources: Q5. Quality audit section 6 question 1 and assumption 1.
- A two-minute decision. It unblocks the biggest per-session saving for every later ticket.

## Resolution

Decided in auto mode: the main thread wrote the questions and recommendations, a grilling subagent (sonnet) chose, the council audited. Full record: [decision report](../assets/002-incremental-compile-cache-report.md).

**Choice: option 1, on.** `dev` and `test` (test inherits dev) and a new `fast` profile build incrementally. `release` and `dist` stay non-incremental, because `release` is the regeneration profile.

**Why the old comment was wrong.** Measured on 2026-12-16 with cargo 1.100.1, which stores units as `target/<profile>/build/<pkg>/<hash>/`. The main checkout's `target/` is 5.6 GB with incremental already off. `target/debug/incremental` is empty, because the cache is off; the ticket's 334 MB and 122 MB are the audit's measure of the cache with it turned on. 5.4 GB sits in `target/debug/build/`: 237 hash folders for `bench-core` (3.6 GB, median 19 MB, largest 43 MB) and 175 for `bench` (1.9 GB), dated 2026-12-05 to 2026-12-16. Each hash folder holds one unit's `fingerprint/` and `out/`. Every fingerprint change (a version bump, a profile or feature change, a toolchain update) leaves a new hash folder, and cargo never deletes the old ones: the 237 `bench-core` folders spanning 11 days are still there. So stale unit folders pile up with or without incremental, and they alone filled 5.4 GB in 11 days. Incremental adds to it: rustc's session cleanup works inside one crate hash's folder, so nothing removes the incremental folders of dead hashes. Ticket 024's after-a-day measure confirms how much. The cleanup has to cover both. Worktree targets measured 67 MB to 763 MB across 9 worktrees.

**Cleanup rule.**
- Script: `scripts/clean-target.sh` (not `clean-incremental.sh`, since it cleans more than incremental folders). It never runs `cargo clean` and never runs a build.
- No per-unit sweep. Each unit folder holds its own fingerprint, so a delete is always safe, but no signal tells a live unit from a dead one: the disk is ZFS mounted `noatime`, and cargo does not rewrite a fresh unit. serde's live build-script units in the main checkout are 11 days old. An age sweep would delete them at every run and rebuild serde and everything above it.
- **Lock guard, for both rules below.** The script skips a checkout where any `target/*/.cargo-*lock` file is held (`flock -n` fails), so a build in progress is never touched.
- **Size cap, in every checkout it visits.** When any profile folder under `target/` (`debug`, `release`, `fast`, `dist` or any other) holds more than 4 GB, the script deletes that folder's `build/` and `incremental/` (and `deps/` and `.fingerprint/` if an older cargo made them). That equals a clean of that profile. The uplifted binaries at the top of the folder stay. It costs one clean build of that profile, about 70 s for debug. The main checkout grew 5.4 GB in 11 days, so it should trip about once a week.
- **Idle worktrees, with `--all-worktrees`.** The script walks `git worktree list`. A worktree other than the main checkout loses its whole `target/` when no file under `target/` is newer than 3 days (`find -newermt`). A worktree git reports prunable has no folder left, so it needs nothing. The main checkout only ever gets the size cap.
- Flags: dry run by default, listing every checkout, each profile size, and each planned deletion with its size. `--yes` deletes. `--cap-gb N` (default 4). `--days N` sets the idle age (default 3). `--all-worktrees` as above.
- Who runs it: the wayfinder master, with `--all-worktrees --yes`, at each batch merge. The user may run it any time. No cron or systemd timer, because that is a system config change outside the repo. `vb build` does not run it, because a build should not delete files as a side effect.

**No ADR and no `CONTEXT.md` term.** The choice is one Cargo.toml line and cheap to reverse, so it fails the ADR "hard to reverse" test. It names no domain concept. The Cargo.toml comment carries the reason instead.

**What [Dev and test build profiles](024-dev-and-test-build-profiles.md) must do.**
1. Remove `incremental = false` from `[profile.dev]`. Rewrite its comment: the cache stays on, `target/` grows from stale per-hash unit folders that cargo never deletes and dead incremental folders, and `scripts/clean-target.sh` caps it.
2. Add `[profile.fast]` with `inherits = "release"` and `incremental = true`. Leave `release` and `dist` as they are.
3. Write `scripts/clean-target.sh` to the rule above, under that name. Its header says it never runs `cargo clean` or a build. Update ticket 024's Files line to the new name.
4. Done when: a dry run on the main checkout names `debug` as over the cap and prints the planned deletions with sizes.
5. Measure the edit-build timings again on cargo 1.100.1. The 20.6 s to 5.6 s and 32.7 s to 3.8 s figures may predate the per-package build-dir layout. If the measured edit-build gain falls below 2x, stop and reopen this choice instead of landing it.
6. Record each profile folder's size in the main checkout before and after the first `--yes` run, in `assets/timings.md`. The size after a day of use is added by the master at the next batch merge if 024 closes sooner, so 024 does not wait a day. Both feed the 4 GB cap.
7. Prove with the curve equality pass that `fast` and `release` give byte-identical curve rows. `release` stays the regeneration profile either way.
8. Surface a line for the map Notes telling the master to run `scripts/clean-target.sh --all-worktrees --yes` at each batch merge.

Timing: wall 10m, active 7m, user 0s, wait 2m, blocked 0s | grill 1m, audit 7m (3 rounds) | tools 53 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.78 opus-5-5 + $0.02 haiku-5-5 + $0.12 sonnet-5-5
