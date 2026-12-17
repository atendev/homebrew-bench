---
id: 090
title: Cut the heavy cli panel tests
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

Three tests in `bench/tests/cli.rs` hold most of the cli binary's 88 s: `a_panel_run_with_no_prior_table_builds_every_level` (88 s, 3,069 single-cell fights plus group fights in a debug binary), `a_level_selector_reruns_only_that_panel_level` (17.5 s) and `baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row` (15.8 s, mostly debug cost over the committed tables). Cut each to one party level and a cut fixture set, or move the full-panel build to the slow tier, and keep what each one proves.

## Done when

- [ ] Each of the three tests proves the same property on a cut input (or sits in the slow tier with a one-line reason).
- [ ] `cargo test -p bench --test cli` drops from about 88 s to about 20 s (measured by ticket 088 with the three skipped). Record the new time.

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Files: `bench/tests/cli.rs` (the tests are near `:722`, `:1117` and `:1137`). Find them with `grep -n`.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 24m, active 24m, user 0s, wait 0s, blocked 0s | implement 13m, audit 11m (1 round) | tools 26 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 85k | cost $0.84 sonnet-5-5

Whole cli binary 91.9 s down to 25.6 s (50 passed, 2 ignored). Full report: `assets/090-cut-the-heavy-cli-panel-tests-report.md`.

- Full panel build: `--level N` with no prior table still builds all 9 levels, so no cut input exists. Split: a fast dry-run test proves every level is planned with nothing reused or written; the real build is `#[ignore]`d (85 s) with a one-line reason.
- Level selector: runs the first panel level, 17.6 s down to 7.7 s; still proves only the chosen level changes.
- Status/check: the cost is fixed debug fingerprinting per run, so a cut table fails (missing rows count as stale). Folded one redundant run (5 down to 4), 15.0 s down to 12.2 s; every property kept.
- Decisions line: 090: panel full build moved to the slow tier with a fast dry-run twin; other two tests trimmed, cli binary 92 s to 26 s.
