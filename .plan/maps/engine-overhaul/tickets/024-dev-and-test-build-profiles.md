---
id: 024
title: Dev and test build profiles
type: task
mode: AFK
status: closed
blocked_by: [002]
claimed: false
---

## Question

Every engine edit costs 20.6 s before a test runs and 32.7 s before the release CLI can be tried. Apply the decision from [Incremental compile cache](002-incremental-compile-cache.md), add a fast release-style profile for edit-and-try loops, and measure each setting.

## Done when

- [ ] `assets/timings.md` holds a measured table: clean build, build after an engine edit, and test run, for each setting kept or rejected. Expected with incremental on: test edit build 20.6 s to about 5.6 s, fast-profile edit build 32.7 s to about 4 s.
- [ ] The `fast` and `release` binaries give byte-identical rows on the curve equality pass.
- [ ] The cleanup script exists and follows the rule from ticket 002. The size of `target/` after a day of use is recorded.
- [ ] Edit-build timings are measured again on cargo 1.100.1. If the edit-build gain falls below 2x, stop and reopen [Incremental compile cache](002-incremental-compile-cache.md) instead of landing it.
- [ ] A dry run of `scripts/clean-target.sh` on the main checkout names `debug` as over the 4 GB cap and prints the planned deletions with sizes. Each profile folder's size before and after the first `--yes` run goes in `assets/timings.md`.
- [ ] `scripts/vb build` in the verification skill, and `AGENTS.md`, name the right profile for each job: `fast` for trying a change, `release` for regeneration.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q5. The dependency experiment is added by the merge agent.
- Files: `Cargo.toml:47-50`, a new `scripts/clean-target.sh`, `.agents/skills/verify-homebrew-bench/scripts/vb` (`BIN` already honors `VB_BENCH`), `AGENTS.md`.
- Changes to try, each measured:
  - Remove `incremental = false`.
  - `[profile.fast]` with `inherits = "release"` and `incremental = true`.
  - `debug = "line-tables-only"` for dev and test (measured: 11 to 13% less build time).
  - Experiment: `[profile.dev.package."*"] opt-level = 2`, which optimizes dependencies only. Keep it only if the test run gets faster and the edit build does not get slower.
- Cleanup rule, script flags and lock guard are in the Resolution of [Incremental compile cache](002-incremental-compile-cache.md). The script is `scripts/clean-target.sh`, not `clean-incremental.sh`.
- Do not set opt-level 1 for the whole test profile. Measured: edit builds take 3.4x longer.
- `release` stays non-incremental. It is the regeneration profile.
- Baseline: moves no numbers. No regen.

## Resolution

Decided in auto mode: council round 1 approved (claude 8, gemini 8, gpt sat out on quota, 3 minor problems declined). Full record: [decision report](../assets/024-dev-and-test-build-profiles-report.md). Numbers: [timings.md](../assets/timings.md), section 024.

**Choices.**
- **Incremental on for `dev` and `test`.** Edit build 22 s to 5.5 s, a 4x gain, so the 2x gate on cargo 1.100.1 passes and [Incremental compile cache](002-incremental-compile-cache.md) stays closed.
- **`debug = "line-tables-only"` kept.** Clean build 3 to 10% faster, edit builds and test runs equal within noise, `target/` 18% smaller.
- **Dependency `opt-level = 2` rejected.** Edit build 4 to 5x slower, clean build 3x slower, no sign of a faster test run.
- **`[profile.fast]`** (`inherits = "release"`, `incremental = true`). Edit build of the CLI 4.2 to 6.0 s against 55.7 to 86.0 s on `release` at the same load. `release` stays non-incremental as the regeneration profile.
- **Curve equality.** `fast` and `release` give byte-identical rows (1,664,300 bytes, sha256 `53731e9e...560e`). No regen.
- **`scripts/clean-target.sh`** follows the rule from ticket 002, measures disk usage (`du -sB1`) because ZFS compression inflates apparent size, and guards both `.cargo-*lock` and `.heavy-job.lock`. Dry run on the main checkout names `debug` at 5.5 GB, over the 4 GB cap, and lists `debug/build` (5.5 GB) and `debug/incremental` for deletion. First `--yes` run, on this worktree with `--cap-gb 0`: `debug` 258 MB to 19 KB, `fast` 221 MB to 5.9 MB, `release` 100 MB to 6.0 MB (`du -sh`).
- **`scripts/vb`** defaults to `fast`, with `VB_PROFILE=release` for regeneration. `AGENTS.md` and the verification skill name `fast` for trying a change and `release` for regeneration.

**Left open.** The size of `target/` after a day of use goes into `timings.md` at the next batch merge. Test timings were measured with `-p bench-core --lib`, not the whole workspace.

Timing: wall 42m, active 40m, user 0s, wait 1m, blocked 0s | implement 37m, audit 3m (1 round) | tools 73 (4 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 156k | cost $2.54 sonnet-5-5 + $0.01 haiku-5-5
