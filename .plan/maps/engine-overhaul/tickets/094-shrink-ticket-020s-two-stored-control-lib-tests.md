---
id: 094
title: Shrink ticket 020's two stored-control lib tests
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

After ticket 089 cut the shared-control test to 3.4 s, `cargo test -p bench-core --lib` still takes about 300 s, because two lib tests added by ticket 020 run the full panel: `spell_lift::tests::a_stale_or_unservable_stored_control_runs_live_and_says_so` (about 270 s) and `spell_lift::tests::a_current_stored_control_is_read_and_gives_the_row_a_live_control_gives` (about 137 s). Cut each to a small panel (one level, one single member, no group members, the way ticket 089 did with `skip_levels`) or move it to the slow tier (`#[ignore]` with a one-line reason), and keep what each proves: a current stored control is read and gives the row a live control gives, and a stale or unservable stored control runs live and says so.

## Done when

- [x] Each of the two tests proves the same property on a cut panel (or sits in the slow tier with a one-line reason), and each takes under 5 s.
- [x] `cargo test -p bench-core --lib` is measured and recorded. Ticket 089 estimated about 20 s without these two tests (the next slowest test takes 15 s).

## Notes

- Source: surfaced by [Shrink the shared-control lib test](089-shrink-the-shared-control-lib-test.md), whose decision report (`assets/089-shrink-the-shared-control-lib-test-report.md`) holds the per-test times and the cut ticket 089 used.
- Files: `bench-core/src/spell_lift.rs` (the tests are near `:1206` and `:1223`). Find them with `grep -n`. Ticket 055 also moves tests out of this file: never in the same batch as 055.
- Skills: `verify-homebrew-bench`. Run every test under `nice -n 19` and the heavy-job lock, and time with `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time`.
- If ticket 095 (opt-level 2 for bench-core) lands first, these two tests fall to about a sixth of these times, so measure again before cutting.
- Baseline: moves no numbers. No regen.

## Resolution

Both tests now run on a one-level, one-member panel (the cut ticket 089 used, as two shared helpers): 0.76 s and 1.13 s, down from about 137 s and 270 s. They keep every assertion. `cargo test -p bench-core --lib` is 1060 passed in 6.57 s (fast profile), down from about 300 s. Report: `assets/094-shrink-ticket-020s-two-stored-control-lib-tests-report.md`. Baseline moves no numbers.

Timing: wall 8m, active 8m, user 0s, wait 0s, blocked 0s | setup 8m | tools 21 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 74k | cost $0.52 sonnet-5-5 + $0.01 haiku-5-5
