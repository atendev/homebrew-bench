---
id: 116
title: "Slim the three slowest regen-selector cli tests"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Three regen-selector tests in the `bench` cli test binary set its four-thread wall: `a_level_selector_reruns_only_that_panel_level` (6.5 s), `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` (4.9 s) and `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing` (3.0 s). The binary went from 3.19 s to about 6.5 s because of these new coverage tests, not because existing tests slowed down. Shrink what they run (smaller fixtures or fewer fights) without dropping what they assert.

## Done when

- [x] Each of the three tests runs faster, with the assertions kept, and the cli test binary wall is timed before and after in `assets/timings.md`.
- [x] Tests pass, and `scripts/slow-tests.sh` is run and any entry over 10 s is named.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `verify-homebrew-bench`, `deslop`.
- Test-only change. Baseline: no regen.

## Resolution

Done. Trimming tables does not help: every `status`, `check` and `generate --dry-run` call recomputes all row fingerprints (0.5 s curve, 1.0 s with `--spells`) whatever the file holds. So the three tests now run independent calls as a pair on two threads (`Bench::run_pair`), and the dry run reads one copy while the real run writes another. Same commands and assertions, same CPU. Cli binary wall 5.6 s to 4.2 s; the tests 4.9 to 3.1 s, 3.0 to 2.0 s, 1.5 to 1.1 s. `scripts/slow-tests.sh`: none over 10 s. Timings in `assets/timings.md`; report in `assets/116-slim-the-three-slowest-regen-selector-cli-tests-report.md`. Council round 1: claude 8, gemini 8, approve.


Timing: wall 15m, active 14m, user 0s, wait 1m, blocked 0s | implement 9m, audit 6m (1 round) | tools 35 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 114k | cost $1.15 sonnet-5-5 + $0.01 haiku-5-5
