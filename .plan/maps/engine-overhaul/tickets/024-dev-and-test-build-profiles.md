---
id: 024
title: Dev and test build profiles
type: task
mode: AFK
status: open
blocked_by: [002]
claimed: false
---

## Question

Every engine edit costs 20.6 s before a test runs and 32.7 s before the release CLI can be tried. Apply the decision from [Incremental compile cache](002-incremental-compile-cache.md), add a fast release-style profile for edit-and-try loops, and measure each setting.

## Done when

- [ ] `assets/timings.md` holds a measured table: clean build, build after an engine edit, and test run, for each setting kept or rejected. Expected with incremental on: test edit build 20.6 s to about 5.6 s, fast-profile edit build 32.7 s to about 4 s.
- [ ] The `fast` and `release` binaries give byte-identical rows on the curve equality pass.
- [ ] The cleanup script exists and follows the rule from ticket 002. The size of `target/` after a day of use is recorded.
- [ ] `scripts/vb build` in the verification skill, and `AGENTS.md`, name the right profile for each job: `fast` for trying a change, `release` for regeneration.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q5. The dependency experiment is added by the merge agent.
- Files: `Cargo.toml:47-50`, a new `scripts/clean-incremental.sh`, `.agents/skills/verify-homebrew-bench/scripts/vb` (`BIN` already honors `VB_BENCH`), `AGENTS.md`.
- Changes to try, each measured:
  - Remove `incremental = false`.
  - `[profile.fast]` with `inherits = "release"` and `incremental = true`.
  - `debug = "line-tables-only"` for dev and test (measured: 11 to 13% less build time).
  - Experiment: `[profile.dev.package."*"] opt-level = 2`, which optimizes dependencies only. Keep it only if the test run gets faster and the edit build does not get slower.
- Do not set opt-level 1 for the whole test profile. Measured: edit builds take 3.4x longer.
- `release` stays non-incremental. It is the regeneration profile.
- Baseline: moves no numbers. No regen.

## Resolution

