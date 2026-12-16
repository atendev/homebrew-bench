---
id: 006
title: Shrink the slow simulation tests
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Six debug-build simulation tests take 255 s of the 327 s of summed test time. Each one sets the wall time of its test binary. Rewrite the ones that need no decision so they prove the same behavior with one row, one panel member and one or two fights. Also stop the spell baseline tests from being decided by the stale-panel refusal.

## Done when

- [ ] Measured with 4 test threads and the binaries built: the bench-core lib tests run in about 15 s or less (95 s today), and the cli tests in about 5 s or less (48 s today). Both numbers go in the report and in `assets/timings.md`.
- [ ] No rewritten test runs more than about 20 fights.
- [ ] Each rewritten test still fails when its behavior is broken. Prove it once per test: break the behavior by hand, see the test go red, restore.
- [ ] The skip lists and run times in `.agents/skills/verify-homebrew-bench/SKILL.md` section 6 match the new tests.
- [ ] Only the two known red tests fail.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q4 and its slow-test table, the "fragile" and "redundant" lists of the quality audit, the "heavy" list of the architecture audit.
- Tests to change (times are debug, 4 threads):
  - `spell_baseline.rs:223` `a_real_zone_cast_is_credited_with_its_damage_per_cast` (88.9 s): one member, one row, 1 to 2 fights through `member_fights`. Pattern at `spell_lift.rs:932`.
  - `bench/tests/cli.rs:646` `batch_test_spell_writes_the_lift_rows_and_replays_a_sample` (46.8 s): a one-row spell (sleep) with `--fights 2`, run once. Keep the file checks and the replay check.
  - `spell_lift.rs:956` `a_whole_run_returns_one_row_per_plan_and_replays_its_sample` (31.5 s): a one-row spell, 1 fight. Row planning is already pinned at `:721` and `:733`. Make the replay assertion unconditional; it sits inside an `if let`.
  - `spell_baseline.rs:208` and `:234`: merge into one sleep test with 1 fight. Check magic missile's row count through `plan_rows`.
  - `spell_lift.rs:994` (3.5 s): cut to 1 fight.
  - `batch.rs:1994` `when_haste_ends_the_striker_loses_its_next_turn` (2.1 s, 40 fights): rewrite as a constructed-state `take_turn` test. Pattern at `batch.rs:2742`. Haste is already pinned at `engine.rs:7366-7475`, so `batch.rs:1964` gets the same treatment or is deleted.
  - `spell_baseline.rs:208, 223, 234, 260`: build fresh panel fingerprints inside the test, so the refusal at `spell_baseline.rs:104` does not decide them. `:260` then gets the "nonesuch" error it expects.
- Not here: `calibration.rs:76, 124, 148, 179`. They wait for [Drift checks move from cargo test to the canary](025-drift-checks-move-to-the-canary.md).
- Baseline: moves no numbers. No regen.

## Resolution

The slow simulation tests now run one row at 1 to 2 fights, 20 fights at most (a panel member costs 2: control and spell). Debug, 4 threads: bench-core lib 122.7 s to 15.2 s, cli 61.0 s to 3.6 s, full run about 65 s of test time with only the two known reds failing. The baseline tests build their own fresh panel stamp, so the stale-panel refusal no longer decides them. The zone-credit test moved to `spell_lift.rs`, the two haste tests became constructed-state `take_turn` tests, and `verify-homebrew-bench` section 6 lost its skip lists. Each rewritten test was proven red by a hand-made break. Report: `assets/006-shrink-the-slow-simulation-tests-report.md`; numbers in `assets/timings.md`.

Timing: wall 35m, active 34m, user 0s, wait 0s, blocked 0s | implement 26m, audit 7m (1 round) | tools 111 (9 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 154k | cost $3.51 sonnet-5-5 + $0.02 haiku-5-5
