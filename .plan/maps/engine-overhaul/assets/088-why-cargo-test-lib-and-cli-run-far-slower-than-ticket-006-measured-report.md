# Decision report: why cargo test lib and cli run far slower than ticket 006 measured

Ticket 088, research. No code changed. Per-test data: `assets/088-per-test-times.md`. Method: `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time` (works on stable cargo 1.100.1), debug test profile, 4 test threads, `nice -n 19`, under the heavy-job lock, load 3 to 4.

## Answer

Two tests added after ticket 006 hold almost all of the time. Nothing got slower. Ticket 024's profile change landed after 006 but left the lib at 14.6 s, so it is not the cause.

| Binary | Time now | Test holding it | Added by |
|---|---|---|---|
| bench-core lib | 106.4 s (1,056 tests) | `spell_lift::tests::a_row_computed_with_a_shared_control_equals_the_row_with_its_own`: 80.7 s alone (80.8 s with `--test-threads 1`) | 8526726, ticket 008, merged 49840b2 on 2026-12-16 10:48 |
| bench cli | 88.0 s (50 tests) | `a_panel_run_with_no_prior_table_builds_every_level`: 88.0 s (it runs for the whole binary); next `a_level_selector_reruns_only_that_panel_level` 17.5 s, `baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row` 15.8 s | ddff896, ticket 017, merged af9ac0e on 2026-12-16 20:31 |

- Ticket 006's rule held for the tests it rewrote (cut panel, at most 20 fights). The two new tests broke it: the lib test runs three spell-lift runs over the embedded full panel (`spell_panel::embedded()`, all 9 levels, every fixture) at 2 fights; the cli test builds the whole panel from nothing (`baseline panel --fights 1` is 3,069 single-cell fights over 9 levels plus group fights). One fight per cell stays cheap only when there are few cells.
- Debug cost multiplies it: the same tests in `--profile fast` take lib 12.7 s (8x faster) and cli 42.3 s (2x faster; panel test 42.3 s). The test profile has no `opt-level`; ticket 024 rejected dependency `opt-level = 2` for compile time, and that is unchanged.
- Ticket 024 (`assets/timings.md`, 'As landed': test run 14.6 s; merged as 1ac77f5 at 2026-12-16 08:40 by `git log`) measured the lib at 14.6 s, two hours before 008 merged. At 49840b2 (008 merged, nothing later) the lib took 93.3 s with the test at 76.7 s. Ticket 025's 105 s is that test plus later additions.
- Second tier in the lib: ten tests of 4 to 13 s from `spell_baseline` (`only_the_spells_whose_rows_are_stale_run_again` 13.5 s, added 4577569, ticket 016) and `row_fingerprint` (`editing_a_real_spell_changes_exactly_the_rows_that_can_cast_it` 11.8 s, added ec6ca15, ticket 012). They are not the jump, but sum to about 75 s of test time.
- The cli `baseline_check_prints_the_status_report...` test fell from 15.8 s to 1.8 s in fast; it is mostly debug cost over the committed tables, added by fc1197e (025).

## Measured with the heavy tests skipped

`--skip` of the one lib test above and three cli tests (`a_panel_run...`, `a_level_selector...`, `baseline_check_prints...`): lib 38.3 s (1,055 tests), cli 19.5 s (47 tests). With the rest of `cargo test` at about 11 s (025 table), the whole run is about 70 s, not 22 s.

## Recommendation (new tickets)

1. Shrink the shared-control lib test to a cut panel (4 members, one level, as ticket 006 did) or `#[ignore]` it into the slow tier. Saves about 68 s (measured: 106.4 s to 38.3 s).
2. Cut the three heavy cli tests to one level (`--level 1`) and a cut fixture set, or move the full-panel build to the slow tier. Saves about 60 s of cli wall, leaving about 20 s.
3. Shrink or tier the ten 4 to 13 s `spell_baseline` and `row_fingerprint` tests (share one built fixture, or run the heaviest `#[ignore]`d). The lib falls to about 20 s (estimate, not measured).
4. A test-time guard: a script (or `verify-homebrew-bench` step) that runs `--report-time` and lists any test over 10 s, so the next 80 s test is seen in its own ticket instead of three tickets later.
5. Research: does `[profile.test] opt-level = 1` for `bench-core` alone give lib near 13 s at a small compile cost? Ticket 024 tried 2 for every dependency, not this.

Estimate (not measured) after 1 to 3: lib about 20 s, cli about 20 s, rest about 11 s; whole `cargo test` about 50 s. The ticket 025 target of 22 s needs item 5 as well, or the fast profile for tests (lib 12.7 s, but an 80 s clean build against 26 s).

## Decisions made

| Question | Options | Choice | By |
|---|---|---|---|
| How to time per test | nightly `--report-time`; `--test-threads 1` per name | `RUSTC_BOOTSTRAP=1 --report-time` (works), single-test re-run to confirm the 80 s | main thread |
| Is it the profile or the tests | profile change since 006; new tests | New tests: lib was 14.6 s after the profile landed (024), 93 s once 008 merged | main thread |
| Fix in this ticket | change code; recommend only | Recommend only, per the ticket | main thread |

Audit: council single-mode (Claude seat), APPROVE in round 2, score 8. Round 1 scored 6 (DISAPPROVE) on a wrong debug-cost ratio and a skip label; both fixed. Round 2 minors (citation of the 08:40 merge time) fixed. Declined: none.
