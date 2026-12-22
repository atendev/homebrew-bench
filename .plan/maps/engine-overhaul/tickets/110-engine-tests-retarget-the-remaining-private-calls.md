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

Engine tests now retarget concentration, recharge, repeat saves, usage, band and pre-cast calls through `step_events` and four new `testing.rs` helpers (`end_turn_of`, `start_turn_of`, `strike`, `engage`). Pure predicates, pure transforms, stream plumbing and the unreachable death-save path stay direct, each listed as an exception in the [report](../assets/110-engine-tests-retarget-the-remaining-private-calls-report.md). One duplicate rider test was replaced by a delayed-spell-attack test, so the lib count stays 1147; all pass, no slow test over 10 s. Council: round 2 APPROVE (claude 8, gemini 9), 3 minor declined. Death saves cannot be reached through `step_events` (`start_next_turn` skips Unconscious creatures first), surfaced as a follow-up.

Timing: wall 35m, active 34m, user 0s, wait 0s, blocked 0s | implement 24m, audit 10m (2 rounds) | tools 112 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 154k | cost $3.40 sonnet-5-5 + $0.02 haiku-5-5
