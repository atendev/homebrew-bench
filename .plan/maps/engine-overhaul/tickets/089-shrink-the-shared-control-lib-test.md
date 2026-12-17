---
id: 089
title: Shrink the shared-control lib test
type: task
mode: AFK
status: open
blocked_by: [020]
claimed: false
---

## Question

The lib test `spell_lift::tests::a_row_computed_with_a_shared_control_equals_the_row_with_its_own` takes about 81 s of the 106 s lib binary. It runs three spell-lift runs over the embedded full panel (all 9 levels, every fixture) at 2 fights. Cut it to a small panel (about 4 members, one level, as ticket 006 did) or mark it `#[ignore]` into the slow tier, and keep what it proves: a row computed with a shared control equals the row with its own.

## Done when

- [ ] The test proves the same property on a cut panel (or sits in the slow tier with a one-line reason), and its time falls under 5 s.
- [ ] `cargo test -p bench-core --lib` drops from about 106 s to about 38 s on this checkout (measured by ticket 088 with the test skipped). Record the new time.

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Files: `bench-core/src/spell_lift.rs` (the test is near `:1173`). Find it with `grep -n`.
- Blocked by 020 (now done), which changed the same file and the same control code.
- Baseline: moves no numbers. No regen.

## Resolution

