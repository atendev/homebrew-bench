---
id: 116
title: "Slim the three slowest regen-selector cli tests"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Three regen-selector tests in the `bench` cli test binary set its four-thread wall: `a_level_selector_reruns_only_that_panel_level` (6.5 s), `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` (4.9 s) and `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing` (3.0 s). The binary went from 3.19 s to about 6.5 s because of these new coverage tests, not because existing tests slowed down. Shrink what they run (smaller fixtures or fewer fights) without dropping what they assert.

## Done when

- [ ] Each of the three tests runs faster, with the assertions kept, and the cli test binary wall is timed before and after in `assets/timings.md`.
- [ ] Tests pass, and `scripts/slow-tests.sh` is run and any entry over 10 s is named.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `verify-homebrew-bench`, `deslop`.
- Test-only change. Baseline: no regen.

## Resolution
