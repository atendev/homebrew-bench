---
id: 153
title: Build Divine Word
type: task
mode: AFK
status: closed
blocked_by: [151, 186]
claimed: false
---

## Question

Add `spares: chosen` on areas, model Divine Word and take `divine-word` out of the absence test. Follow 118's Resolution, ticket item 3.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.
- From [156](156-creatures-that-leave-the-fight.md): add `vanishes` after the bands, and the home plane clause. Blocked by 186.

## Resolution

Built as 118 and 156 decided. An `area` takes `spares: chosen`, so the planner catches none of the caster's allies, and `opponents` is refused. `divine-word` is a Bonus Action with four Hit Point bands, then `vanishes`, and a home plane clause. Engine 0.1.98, no epoch bump; only the `divine-word` spell rows were generated. Report: [153 report](../assets/153-build-divine-word-report.md).

Timing: wall 19m, active 19m, user 0s, wait 0s, blocked 0s | implement 7m, audit 11m (1 round) | tools 48 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 146k | cost $1.03 sonnet-5-6 + $0.01 haiku-5-5
