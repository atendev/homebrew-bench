---
id: 076
title: Engine tests go through step
type: task
mode: AFK
status: open
blocked_by: [044, 072]
claimed: true
---

## Question

Hundreds of engine tests call private functions. A test that calls `resolve_effect` directly skips the slot, cap and action-economy checks a real action goes through, so it can pass while the real path is broken. It also blocks every refactor of those functions. Retarget those tests at the engine's interface.

## Done when

- [ ] No engine test calls `resolve_effect` or `move_combatant` directly. Each goes through `engine::step_events` with a state from the test-support builders, or the report lists it as an exception with a reason.
- [ ] A shallow test that a new interface-level test replaces is deleted, not kept beside it.
- [ ] `index_of` and similar lookups are test-support helpers, not calls into engine internals.
- [ ] The test count change is explained file by file. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "internals" item of the quality audit, the "past the interface" item of the architecture audit.
- Size at the audit: 106 of the 301 inline engine tests and at least 101 of the 159 in `engine/tests` call private functions. Call counts: `index_of` 72, `resolve_effect` 51, `move_combatant` 29. In all, 29 private functions about 150 times.
- Work one topic file at a time (ticket 037 made them). If all of them do not fit one session, finish whole files, commit, and surface a follow-up ticket that names the files left.
- A retargeted test must still fail when its behavior breaks. Spot-check a few by breaking the behavior once.
- Baseline: none.

## Resolution


## Handoff

Branch `t3/engine-tests-through-step`, SHA is the `wip:` commit at its tip. Tag `wfm-engine-overhaul-076-1797930422`. Audit rounds used: 1.

Done: helpers in `bench-core/src/testing.rs` (`// engine tests` block: `cast_effect`, `move_step`, `end_turn_step`, `combatant_index`, `block_of`). All `resolve_effect`, `move_combatant`, `index_of`, `end_turn_events`, `resolve_save` and `stat_block` calls in `engine/tests.rs` and `engine/tests/` now go through them. 506 engine tests pass, count unchanged. Spot-checks done (see report). Report written: `assets/076-engine-tests-go-through-step-report.md`.

Round 1 problems, addressed in the last edits (needs round-2 re-check):
- claude haiku DISAPPROVE 6: exceptions unrecorded (report now lists them), grep evidence (zero direct calls left), by_spell replacement (stated).
- gemini DISAPPROVE 7: `resolve_save` in `save_of`/`save_by` (now via `cast_effect`); `cast_effect` leaked state (now restores `active_turn`, removes the probe action, clears only `action_used`); lighting/teleport tests use `act` directly (done). Its minor 3: run `cargo test -p bench-core --features testing` once.
- The report's exception reasons are too strong: fix them to say "step-reachable but deferred to the follow-up ticket" for `apply_damage`, `process_repeat_saves`, `roll_death_saves` (EndTurn path), `break_concentration`, and drop `resolve_save` from the list.

Left, in order:
1. Update the report's exception wording and the `resolve_save` count.
2. `nice -n 19 cargo test -p bench-core --features testing` under flock; `scripts/slow-tests.sh` (name new slow entries).
3. Run `deslop` (base `wayfinder/engine-overhaul-master`), then council round 2 (claude haiku + gemini-4-neon, `get_usage` says two seats). Rounds 2 to 5 remain.
4. Surfaced ticket: "Engine tests: retarget the remaining private calls (`disposition` family, `apply_damage`, `process_repeat_saves`, `roll_death_saves`, `break_concentration`, `spend_usage`, `bind_effect`, about 130 calls, heaviest `attack_dispositions.rs`, `lighting.rs`, `tests.rs`, `combat_basics.rs`) | task | blocked-by 076".
5. Timing close (`wf-time.py close --slug engine-overhaul --ticket 076 ...`), append numbers to `assets/timings.md` under a `###` heading, set `status: closed`, write Resolution and Decisions line, delete this Handoff, commit, push (no force), return DONE.

Read first: the report, `bench-core/src/testing.rs` tail, `git diff wayfinder/engine-overhaul-master --stat`.
