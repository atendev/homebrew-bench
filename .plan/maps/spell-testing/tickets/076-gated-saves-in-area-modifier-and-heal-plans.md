---
id: 076
title: Gated saves in Area, modifier and heal plans
type: task
mode: AFK
status: closed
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

One shared filter, `type_barred`, now returns a closure built once per plan from the ability's flattened effects. `plan_for`, `area_plan`, `modifier_plan` and `heal_plan` all read it, so a plan never lists a target a gated save would skip. The filter now looks through an Area's own effect (an area spell wraps its save), and the area plan drops barred allies as well as barred foes. Only an area or bare save can carry a gate today, so the modifier and heal wiring is ahead of the data: a Bane-like gated save goes through `plan_for`, and no heal can be gated. `modifier_plan` has a direct test; the heal filters have none through data. Engine and policy versions are unchanged and no cell moved (808 lib tests pass, fingerprints current). Council audit: Claude 8 and Gemini 9 in round 2. Report: [076 report](../assets/076-gated-saves-in-area-modifier-and-heal-plans-report.md).

Timing: wall 15m, active 12m, user 0s, wait 2m, blocked 0s | implement 5m, audit 6m (2 rounds), gate 2m | tools 58 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 138k | cost $1.80 sonnet-5-5 + $0.01 haiku-5-5
