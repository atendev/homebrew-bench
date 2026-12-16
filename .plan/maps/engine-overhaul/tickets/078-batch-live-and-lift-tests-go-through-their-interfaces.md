---
id: 078
title: Batch, live and lift tests go through their interfaces
type: task
mode: AFK
status: open
blocked_by: [051, 053, 063, 072]
claimed: false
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

