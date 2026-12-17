---
id: 088
title: Why cargo test lib and cli run far slower than ticket 006 measured
type: research
mode: AFK
status: closed
blocked_by: []
---

## Question

[Shrink the slow simulation tests](006-shrink-the-slow-simulation-tests.md) recorded the bench-core lib test binary at 15.2 s and the bench cli test binary at 3.6 s. [Drift checks move to the canary](025-drift-checks-move-to-the-canary.md) measured them at about 105 s and about 101 s on a quiet checkout, the same before and after its own change. What made them 7x and 28x slower since ticket 006? Name the tests or the change that account for the time, and say what would bring the whole `cargo test` back to the ticket 025 target of about 22 s.

## Done when

- [x] The per-test times of the lib and cli binaries are measured (release-like settings off, as `cargo test` runs them), and the tests that hold most of the time are named.
- [x] The cause of the jump since ticket 006 is found: a test that grew, a new test, a debug-build cost, or a change in a shared helper. The commit that introduced it is named when git history shows one.
- [x] A recommendation: which tests move to the slow tier, shrink, or go, and the new tickets for it. This ticket changes no code.

## Notes

- Skills: `verify-homebrew-bench`, `why`.
- Source: surfaced by [Drift checks move to the canary](025-drift-checks-move-to-the-canary.md); its decision report and `assets/timings.md` hold the before and after table.
- Method: `cargo test -p bench-core --lib -- --report-time` needs nightly; on stable use `--test-threads 1` with a per-test timing wrapper, or run the binary with `-- --list` and time the heaviest names one by one. Run under `nice -n 19` and the heavy-job lock.
- Baseline: moves no numbers. No regen.

## Resolution

Two tests added after ticket 006 hold the time; the profile change in ticket 024 (merged 08:40, test run still 14.6 s after it) and no helper change did.

- Lib 106.4 s: `spell_lift::tests::a_row_computed_with_a_shared_control_equals_the_row_with_its_own` is 80.7 s alone (three spell-lift runs over the embedded full panel at 2 fights). Added by 8526726 (ticket 008, merged 49840b2, 2026-12-16 10:48). Ticket 024's own timings (`assets/timings.md`, as landed: test run 14.6 s; merged as 1ac77f5 at 08:40 by `git log`) put the lib at 14.6 s two hours earlier; at 49840b2 it was 93.3 s. A second tier of ten 4 to 13 s `spell_baseline` and `row_fingerprint` tests adds about 75 s of test time.
- Cli 88.0 s: `a_panel_run_with_no_prior_table_builds_every_level` holds the whole 88 s (3,069 single-cell fights plus group fights, in a debug binary). Added by ddff896 (ticket 017, merged af9ac0e, 2026-12-16 20:31). `a_level_selector_reruns_only_that_panel_level` 17.5 s and `baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row` 15.8 s follow.
- Debug cost is a multiplier on top: `--profile fast` gives lib 12.7 s (8x faster) and cli 42.3 s (2x faster).
- With the one heaviest lib test and three heaviest cli tests skipped: lib 38.3 s (1,055 tests), cli 19.5 s (47 tests), whole run about 70 s. Fixing the tests (below) brings the whole run to about 50 s (an estimate; only the 70 s step is measured); 22 s also needs an opt-level for `bench-core` in the test profile.
- Surfaced tickets: shrink the shared-control lib test; cut the heavy cli panel tests; tier the second tier of lib tests; a test-time guard; research `[profile.test]` opt-level for bench-core.

Report: `assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`. Data: `assets/088-per-test-times.md`.

Timing: wall 37m, active 37m, user 0s, wait 0s, blocked 0s | research 34m, audit 2m (2 rounds), record 30s | tools 50 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 102k | cost $1.20 sonnet-5-5 + $0.02 haiku-5-5
