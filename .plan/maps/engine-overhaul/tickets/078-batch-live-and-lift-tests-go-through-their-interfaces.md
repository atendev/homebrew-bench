---
id: 078
title: Batch, live and lift tests go through their interfaces
type: task
mode: AFK
status: open
blocked_by: [051, 053, 063, 072]
claimed: true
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


## Handoff

Branch `t3/batch-live-lift-test-interfaces`. Three module commits done (batch 46ae8632, live, lift d3bbfff3); all workspace tests pass; `scripts/slow-tests.sh` lists none over 10 s. Lib tests 1149 before and after. Decision report is written: `assets/078-batch-live-and-lift-tests-go-through-their-interfaces-report.md`. Child of wayfinder-master (no CI, no PR, map.md untouched, no Co-Authored-By).

Audit: council round 1 used (two seats: claude, gemini; gpt skipped, Copilot credits 17). Claude seat: DISAPPROVE 7, two blocking:
1. `live/tests/refolds.rs` both-source-units test lost its `fold` hash assertions. Rebuttal: the test still asserts `replay(&state).matches`, and `replay` (history.rs) checks every per-step hash and the final `game_hash`.
2. `spell_lift.rs` control-repeat test lost the index/seed pairing check. Rebuttal: internal to `member_fights`, not visible through `run`; the control rates still compare equal across spells. Listed in report decision 6.
Gemini seat: cancelled before replying (its notes leaned APPROVE). Round 2 must be dispatched (rounds used: 1, cap 5), claude seat with its two rows plus a fresh gemini seat on the diff `git diff wayfinder/engine-overhaul-master`.

Left, in order:
1. Round 2 council; fix or rebut.
2. Add the audit verdict to the report.
3. Run the Timing close (`wf-time.py close --slug engine-overhaul --ticket 078 ...`), append a `### 078` section to `assets/timings.md`.
4. Resolution in the ticket (status closed), delete this Handoff section, commit, push (no force), return DONE with the Decision line.

Surfaced so far: none.
Read first: the report, `bench-core/src/batch/tests.rs`, `live/tests/replay.rs`, `spell_lift.rs` tests (`headline_at`).
