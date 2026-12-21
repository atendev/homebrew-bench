---
id: 151
title: Build Hit Point bands
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the `hit_point_bands` effect, the `dies` effect, the refusal of a written `hp_gate`, the planner arm, the ADR 0005 bullet and the intake text, with the Power Word Kill, Solar's Slaying Bow and Nightmare entries. Follow 118's Resolution, ticket item 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.

## Resolution

Built as 118 decided: `hit_point_bands` and `dies` effects, a written `hp_gate` refused, a planner arm, the ADR 0005 bullet, intake text, and the Power Word Kill, Slaying Bow and Nightmare entries. Engine 0.1.88. `dies` and bands are also refused under an area in a damaging save. Details and evidence: [report](../assets/151-build-hit-point-bands-report.md).

Surfaced: Strike plans prefer a band kill over a higher threat (grilling, blocked by nothing).

Timing: wall 40m, active 38m, user 0s, wait 27s, blocked 0s | setup 3m, implement 18m, audit 8m (2 rounds), fix 9m | tools 117 (14 subagent) | limits 0, compactions 0, handoffs 3 | ctx peak 155k | cost $4.16 sonnet-5-5 + $0.97 opus-5-5
