---
id: 179
title: Build target requirements and drop to zero
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Add `saving_throw.target_has {any_of, from_actor}` and the `drop_to_zero` effect.

## Notes

- Source: [155 Effects that need a condition on the target](155-effects-that-need-a-condition-on-the-target.md) (report: ../assets/155-effects-that-need-a-condition-on-the-target-report.md); see its Resolution.
- No regen, no epoch, policy or vintage bump, no fixture changes. `bench baseline verify --sample 40 --threads 4` checks the claim.
- Scope: `target_has`, `drop_to_zero`, the shared predicate in `bench-core/src/rules.rs`, the live refusal (`bench action` and legendary actions), the planner filter, the cast card lines, the ADR 0005 bullet and the intake text.
- Tests: the Death Glare entry in the Resolution against a Frightened and an unafraid target at 20 and 21 Hit Points, a Multiattack whose first step lands the condition, `from_actor` with two sources, an implied condition, a party member already at 0, a summon, and a refused legendary action.

## Resolution

Built in engine 0.1.95. A save takes `target_has: {any_of, from_actor}` and `drop_to_zero` is a new effect, allowed where `dies` is. The engine, planner and cast card read one predicate in `bench-core/src/rules.rs`. `bench action` (also with no named target) and a direct legendary action refuse a condition-only ability when no named target qualifies. No regen or epoch, policy or vintage bump: `bench baseline verify --sample 40 --threads 4` passed (120 rows verified), as did the workspace tests.

Known limit: the legendary refusal reads the state before the turn ends.

Report: [179 report](../assets/179-build-target-requirements-and-drop-to-zero-report.md).

Timing: wall 11m, active 11m, user 0s, wait 0s, blocked 0s | implement 8m, audit 48s (1 round), gate 1m | tools 49 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 186k | cost $1.65 sonnet-5-6 + $0.02 haiku-5-5
