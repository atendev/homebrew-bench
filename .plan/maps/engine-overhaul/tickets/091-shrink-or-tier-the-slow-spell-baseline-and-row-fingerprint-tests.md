---
id: 091
title: Shrink or tier the slow spell_baseline and row_fingerprint tests
type: task
mode: AFK
status: closed
blocked_by: [089, 020]
---

## Question

Ten lib tests of 4 to 13 s each come from `spell_baseline` (`only_the_spells_whose_rows_are_stale_run_again`, 13.5 s) and `row_fingerprint` (`editing_a_real_spell_changes_exactly_the_rows_that_can_cast_it`, 11.8 s, and its neighbours). Share one built fixture between them, or run the heaviest `#[ignore]`d in the slow tier, so the lib binary reaches about 20 s after ticket 089.

## Done when

- [ ] The ten tests share a built fixture or the heaviest sit in the slow tier with a one-line reason each; the bare test name list and what each proves are unchanged.
- [ ] `cargo test -p bench-core --lib` is about 20 s on this checkout (ticket 088's estimate, not measured). Record the measured time.

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Files: `bench-core/src/spell_baseline.rs` (the stale-rows test is near `:651`) and `bench-core/src/row_fingerprint/tests.rs` (near `:327`). Find them with `grep -n`.
- Blocked by 089 (so the lib time is measured once, after the big test is gone) and by 020 (same files).
- Baseline: moves no numbers. No regen.

## Resolution

Shared one built fixture (party, cut panel, a `sleep` table and a `sleep`+`magic-missile` run, via `OnceLock`) across the six `spell_baseline` tests, and `#[ignore]`d the two heaviest `row_fingerprint` tests with a reason each (a spell edit changes its lift rows, 10.5 s; a real-spell edit matches the text oracle, 12.1 s). Slow tier: `cargo test -p bench-core --lib -- --ignored row_fingerprint` (14 s, passes; listed in the verify skill). Lib time measured: 50.2 s before, 43.0 s after, the after run under load 6 to 7 (about 0.5 before). The 20 s estimate is not reachable here: the rest is `spell_lift`, `tactics::fills` and `baseline` tests. Moves no numbers; no regen. Report: `assets/091-shrink-or-tier-the-slow-spell-baseline-and-row-fingerprint-tests-report.md`.

Timing: wall 11m, active 11m, user 0s, wait 0s, blocked 0s | implement 8m, audit 32s (1 round), record 2m | tools 27 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 94k | cost $0.79 sonnet-5-5 + $0.01 haiku-5-5
