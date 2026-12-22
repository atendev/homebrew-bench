---
id: 110
title: "Engine tests: retarget the remaining private calls"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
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
