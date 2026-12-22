---
id: 076
title: Engine tests go through step
type: task
mode: AFK
status: closed
blocked_by: [044, 072]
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

Timing: wall 38m, active 35m, user 0s, wait 2m, blocked 0s | implement 23m, audit 14m (2 rounds) | tools 93 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.09 sonnet-5-5 + $0.01 haiku-5-5
