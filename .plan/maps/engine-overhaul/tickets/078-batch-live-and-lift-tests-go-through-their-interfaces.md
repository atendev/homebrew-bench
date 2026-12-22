---
id: 078
title: Batch, live and lift tests go through their interfaces
type: task
mode: AFK
status: closed
blocked_by: [051, 053, 063, 072]
---

## Question

Tests of the fight loop, of live mode and of the lift runner reach past each module's interface into private helpers. Retarget them, now that each module has a small interface.

## Done when

- [ ] Batch tests go through `run_fights` and `replay_fight`. None constructs `Log::new` or calls `take_turn`, `execute` or `decided`, or the report lists the exception with a reason.
- [ ] Live tests go through the command interface (`execute`, `replay`, `undo`). None calls `apply`, `fold` or `event_line` directly.
- [ ] Spell-lift tests go through `run`. None calls `member_fights` or `measured_row` directly.
- [ ] A shallow test that a new interface-level test replaces is deleted. The count change is explained. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "past the interface" item of the architecture audit.
- At the audit, batch tests built `Log::new` 12 times.
- Some constructed-state `take_turn` tests are the cheap replacement for long simulations (ticket 006 added one for Haste). Keep those, and say so: a test that needs one turn of a built state is a fair exception.
- Do one module per commit: batch, then live, then lift.
- Baseline: none.

## Resolution

Batch, live and lift tests now go through their interfaces, three commits, tests only. Batch: six `Log::new` plus `take_turn` copies collapse into `turn_log`, `end_turn_log` and `tally` helpers in `batch/tests.rs` (the one `Log::new` site); those constructed-state tests and the `tally_casts` hand-built-stream tests stay as listed exceptions. Live: `fold`, `apply` and `event_line` tests drive `execute`, `replay` and the public log. Lift: shatter and zone credit tests go through `run`; the pre-cast and control-pairing tests and the `measured_row` tests stay as exceptions (a `Row` cannot show them). Lib tests 1149 before and after; workspace passes; `slow-tests.sh` finds no new slow test. Council: 3 rounds, claude 8, gemini 9. Report: [078 report](../assets/078-batch-live-and-lift-tests-go-through-their-interfaces-report.md).

Timing: wall 47m, active 39m, user 0s, wait 8m, blocked 0s | implement 16m, audit 11m (2 rounds), fix 2m, record 10m, handoff 6m | tools 111 (8 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 162k | cost $3.47 sonnet-5-5 + $0.02 haiku-5-5
