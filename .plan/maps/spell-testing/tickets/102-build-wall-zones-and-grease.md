---
id: 102
title: Build wall zones and Grease
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: false
---

## Question

Build the `wall: true` key on placed zones from 082 (batch members step out at the start of their own turn unless `walk_speed` is 0 or `can_act` is false; wall planner value is `appear` plus `end_turn` value only on members that cannot move; policy bump) and the entries Blade Barrier, Wall of Fire, Wall of Ice, Wall of Thorns and Grease (placed zone: Dex save, Prone on `appear`, `enter` and `end_turn`). Cover, Difficult Terrain and passage blocking stay agent clauses.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- This ticket moves the existing wall-of-fire and wall-of-ice rows: include a diff of them.

## Resolution

<Filled in at close: the decision and the reason for it.>
