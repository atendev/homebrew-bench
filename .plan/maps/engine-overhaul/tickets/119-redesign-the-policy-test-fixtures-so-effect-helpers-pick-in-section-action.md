---
id: 119
title: "Redesign the policy-test fixtures so effect helpers pick in Section::Action"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

The policy-test helpers in the `debuffs.rs`, `haste_and_marks.rs` and `concentration_and_saves.rs` tests pick in `Section::Bonus` beside baseline `zap` and `scorch` actions. Moving them to actions failed 13 of 18 debuffs tests. How should the fixtures change so the effect helpers pick in `Section::Action`?

## Notes

- Source: [Policy: rounds_left recurses without a nesting guard](113-rounds-left-recurses-without-a-nesting-guard.md). Report: `assets/113-rounds-left-recurses-without-a-nesting-guard-report.md`.
- Skills: `tdd`, `deslop`.

## Resolution

Done. The three helpers share one `effect_plan` in `tactics/tests.rs`. It builds the effect as a standalone ability and plans it with `Ctx::plan_for` in `Section::Action`, with `choose`'s entry guards and score bar. The baseline `zap` and `scorch` stay as the only Actions in `block.actions`, so buff and mark values read them as before. Putting the effect in `block.actions` overflowed `threat_nesting` at `threat.rs:29` in 3 tests (the caster's own control Action recurses through `ranked_opponents_keeping` -> `threat`); that is a policy gap, surfaced as a new ticket, not fixed here. 1161 bench-core lib tests pass. Report: `assets/119-redesign-the-policy-test-fixtures-so-effect-helpers-pick-in-section-action-report.md`.

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | implement 9m, audit 8m (1 round) | tools 42 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 117k | cost $1.20 sonnet-5-5 + $0.01 haiku-5-5
