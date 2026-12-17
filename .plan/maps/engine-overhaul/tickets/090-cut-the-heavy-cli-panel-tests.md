---
id: 090
title: Cut the heavy cli panel tests
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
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

