---
id: 024
title: Dev and test build profiles
type: task
mode: AFK
status: open
blocked_by: [002]
claimed: true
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


## Handoff

Branch `t3/dev-test-build-profiles-auto-mode`, base `32baab1`. Build done, deslopped, council round 1 APPROVE (claude haiku 8, gemini-4-neon 8, gpt sat out: Copilot 18 credits). 1 audit round used. Minor problems declined: claude's three (cap decision at real 4 GB not exercised, day-of-use size is the master's, atime reasoning is ticket 002's); gemini's one was fixed in timings.md wording.

Done: `Cargo.toml` (incremental on, `debug = "line-tables-only"`, `[profile.fast]`), `scripts/clean-target.sh` (dry run on main shows debug 5.5 GB over cap, lock guard tested, first `--yes` run on own worktree), `vb` with `VB_PROFILE` (default fast), `AGENTS.md` and `verify-homebrew-bench/SKILL.md`, `assets/timings.md` section 024, curve equality (fast and release byte-identical), decision report `assets/024-dev-and-test-build-profiles-report.md`.

Left, in order:
1. Write `## Resolution` in this ticket (choices: incremental on 4x edit gain; line-tables-only kept; deps opt-level 2 rejected; fast profile; clean-target.sh; vb default fast), set `status: closed`, drop this Handoff section.
2. Run `python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug engine-overhaul --ticket 024 --name 'Dev and test build profiles' --ticket-file .plan/maps/engine-overhaul/tickets/024-dev-and-test-build-profiles.md`.
3. Commit (no co-author clause; descriptor style), push without force, open a PR against `wayfinder/engine-overhaul-master` and link it if the repo uses PRs. Skip CI.
4. Return DONE with Decisions line: "[Dev and test build profiles](tickets/024-dev-and-test-build-profiles.md): incremental stays on for dev and test (edit build 22 s to 5.5 s), `line-tables-only` kept, dependency opt-level 2 rejected, `fast` profile added (edit build about 5 s), `scripts/clean-target.sh` and `vb` default to fast. Numbers in `assets/timings.md`." Surfaced: none. Master adds: size of `target/` after a day.

Read first: ticket 002 Resolution, `assets/timings.md` (024 section), the report.
