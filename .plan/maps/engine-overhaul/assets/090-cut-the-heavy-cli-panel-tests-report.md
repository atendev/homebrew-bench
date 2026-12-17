# 090 Cut the heavy cli panel tests: decision report

Whole `cargo test -p bench --test cli` binary: 91.9 s before, 25.6 s after (50 passed, 2 ignored; before 50 passed, 1 ignored). Per test:

| Test | Before | After |
|---|---|---|
| `a_panel_run_with_no_prior_table_builds_every_level` | 91.9 s | `#[ignore]` (85 s when run), plus a new fast dry-run test under 1 s |
| `a_level_selector_reruns_only_that_panel_level` | 17.6 s | 7.7 s |
| `baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row` | 15.0 s | 12.2 s |

## Decisions

1. **Full panel build.** Options: cut to one level, or slow tier. Chosen: split. `--level N` with no prior table still builds all 9 levels (measured 90 s), and the fixtures are embedded, so no cut input exists. The property "no prior table plans and builds every level" is split: a fast dry-run test (`a_panel_dry_run_with_no_prior_table_plans_every_level`: 9 levels planned, reused 0, nothing written) and the real build stays as the `#[ignore]`d test with a one-line reason. Made by: implementer. Audit: APPROVE.
2. **Level selector.** Property: `--level N` reruns only that level and keeps the rest. Chosen: use the first panel level (cheapest) instead of the third. The loop over all levels still asserts only the chosen level changes. Made by: implementer.
3. **Status/check test.** Property: `check` exits 0 exactly when `status` shows every table current, prints the status report, and fails with `stale_baseline` on one stale row. Truncating the curve table fails (missing rows count as stale: 6761 stale), and the cost is fixed debug fingerprinting per run (2.4 s curve, 3.9 s with spells). Chosen: fold the redundant curve-only `status` run into the final one, 5 runs down to 4. Made by: implementer.

## Audit

Round 1, Claude seat: APPROVE 8/10. Minor problems declined: hard-coded 9 in the dry-run test (matches the panel's 9 levels like the old test did); nothing runs the ignored test regularly (the slow tier is run by hand per the verify skill). No non-test code touched, no regen.

## Surfaced

The `status`/`check` test still costs 12 s because the debug binary recomputes every row fingerprint. A cheaper cut needs a release-profile bench for tests (non-test change).
