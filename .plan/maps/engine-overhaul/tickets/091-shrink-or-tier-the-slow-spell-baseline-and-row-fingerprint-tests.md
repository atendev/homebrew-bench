---
id: 091
title: Shrink or tier the slow spell_baseline and row_fingerprint tests
type: task
mode: AFK
status: open
blocked_by: [089, 020]
claimed: false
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

