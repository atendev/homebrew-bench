---
id: 102
title: Build wall zones and Grease
type: task
mode: AFK
status: closed
blocked_by: [086]
claimed: true
---

## Question

Build the `wall: true` key on placed zones from 082 (batch members step out at the start of their own turn unless `walk_speed` is 0 or `can_act` is false; wall planner value is `appear` plus `end_turn` value only on members that cannot move; policy bump) and the entries Blade Barrier, Wall of Fire, Wall of Ice, Wall of Thorns and Grease (placed zone: Dex save, Prone on `appear`, `enter` and `end_turn`). Cover, Difficult Terrain and passage blocking stay agent clauses.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- This ticket moves the existing wall-of-fire and wall-of-ice rows: include a diff of them.

## Resolution

`wall: true` is a key on placed zones (engine 0.1.113, batch policy v21, ADR 0025 and 0028). In batch a member that can move steps out at the start of its turn, so the planner counts turn-end damage only on members that cannot. Blade Barrier, Wall of Thorns and Grease are new entries, and Wall of Fire and Wall of Ice became wall zones, whose headline rows go from never cast to measured. Cover, Difficult Terrain and blocked passage stay agent clauses, as 082 decided. The row diff is in [the report](../assets/102-build-wall-zones-and-grease-report.md).

Timing: wall 1h09m, active 1h04m, user 4m, wait 45s, blocked 0s | setup 1m, implement 25m, audit 42m (1 round) | tools 77 (1 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 193k | cost $2.10 sonnet-5-6 + $0.01 haiku-5-5
