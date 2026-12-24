---
id: 179
title: Build target requirements and drop to zero
type: task
mode: AFK
status: open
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
