---
id: 110
title: "Engine tests: retarget the remaining private calls"
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Ticket 076 retargeted engine tests onto `engine::step_events`, but about 130 calls to private functions remain (`disposition`, `apply_damage`, `process_repeat_saves`, `roll_death_saves`, `break_concentration`, `spend_usage`, `bind_effect` and similar), heaviest in `attack_dispositions.rs`, `lighting.rs`, `tests.rs` and `combat_basics.rs`. Retarget them through the engine interface and the test-support helpers, one topic file at a time, or list each as an exception with a reason.

## Done when

- [ ] Each remaining private call is retargeted or listed as an exception with a reason in the report.
- [ ] A shallow test that a new interface-level test replaces is deleted, not kept beside it.
- [ ] The test count change is explained file by file.
- [ ] Everything passes.

## Notes

Skills: tdd, deslop, verify-homebrew-bench. Source: [076 report](../assets/076-engine-tests-go-through-step-report.md). Tests only, baseline none. If it does not fit one session, finish whole files and surface a follow-up.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/engine-tests-retarget-private-calls`, base `wayfinder/engine-overhaul-master`. Audit round 0 so far (no council yet).

Done: all retargets committed (work commit 4972acae). Lib tests 1146 pass (one duplicate rider test deleted). `testing.rs` has `end_turn_of`, `start_turn_of`, `strike`, `engage`. The decision report is written at `assets/110-...-report.md`, with exceptions listed. Deslop ran clean.

Left, in order:
1. Run `scripts/slow-tests.sh` (a run was started in the background and may have died; rerun it, 120 s+) and name any new entry in the report's Slow tests section and the resolution.
2. Run the `council-audit` skill (two seats, Claude and Gemini) against the ticket's Done when, the report and `git diff wayfinder/engine-overhaul-master`. Up to five rounds.
3. Run the wf-time close (`--slug engine-overhaul --ticket 110`), fill `## Resolution`, delete this section, commit, push without force.
4. Return DONE. Surfaced ticket: "Engine: death saves are unreachable through step_events (start_next_turn skips Unconscious creatures before roll_death_saves)" | task | none.
5. Decisions line for the master: "110: engine tests retarget concentration, recharge, repeat saves, usage, band and pre-cast calls through step_events; pure predicates and transforms stay direct, death saves unreachable."

Read first: the report, `bench-core/src/testing.rs` (tail), `engine/tests.rs` (`repeat_saves_turn`).
