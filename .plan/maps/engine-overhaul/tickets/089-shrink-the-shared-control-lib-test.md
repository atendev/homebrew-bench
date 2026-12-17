---
id: 089
title: Shrink the shared-control lib test
type: task
mode: AFK
status: closed
blocked_by: [020]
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

Timing: wall 48m, active 48m, user 0s, wait 0s, blocked 0s | implement 33m, audit 15m (1 round) | tools 18 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 80k | cost $0.55 sonnet-5-5 + $0.01 haiku-5-5

The test now cuts the embedded panel to one single member per level and no group members, and runs only the level both spells share (`skip_levels`, party level 5: bane's level-3 upcast row and fireball's headline row). It still proves a row from a warmed shared control equals the row with its own control, and reuse still happens. Added asserts keep it from passing empty. The test fell from 80.1 s to 3.4 s. The whole lib did not fall to about 38 s: it takes 300 s to 309 s because ticket 020's `a_stale_or_unservable_stored_control_runs_live_and_says_so` (270 s) and `a_current_stored_control_is_read_and_gives_the_row_a_live_control_gives` (137 s) run the full panel; with them skipped the lib is about 20 s. Surfaced a ticket for those. Workspace suite: 1154 passed, 0 failed, 3 ignored. Report: `assets/089-shrink-the-shared-control-lib-test-report.md`.
