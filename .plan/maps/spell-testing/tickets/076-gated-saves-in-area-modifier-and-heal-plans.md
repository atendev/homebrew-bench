---
id: 076
title: Gated saves in Area, modifier and heal plans
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Make Area, modifier and heal plans drop a target a gated save would skip, as `plan_for` does now. Nothing enforces today's safe state (no data entry has a gate there), so a future gated Area spell would list a target the engine skips.

## Notes

- Found by [Batch planner pads a target the spell cannot affect](073-batch-planner-pads-a-target-the-spell-cannot-affect.md). Both council seats raised it as minor. Prefer one shared filter over three copies.
- Skills: `tdd`, `codebase-design`.
- Only regen if a cell moves; today's data should move none.

## Resolution

<Filled in at close: the decision and the reason for it.>
