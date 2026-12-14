---
id: 074
title: Hold Monster has no Undead exclusion
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Give `hold-monster` in `data/spells/effects.json` the creature-type limit the SRD states (any creature except Undead), so the engine and the batch planner skip an Undead target as they now skip a non-humanoid for Hold Person.

## Notes

- Found by [Batch planner pads a target the spell cannot affect](073-batch-planner-pads-a-target-the-spell-cannot-affect.md). Read its decision report first: [../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md](../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md).
- `SavingThrow::reaches` reads `creature_type_gate` as an allow list of types. The ticket must check whether an exclude list is needed (every type but Undead) and add one only if so.
- Skills: `tdd`, `codebase-design`.
- Regen ticket: do not batch it with another regen ticket. Regenerate baselines only if a cell moves, diff every moved cell and report real win up and down counts. Use `nice -n 19` and `--threads 4` or lower.

## Resolution

<Filled in at close: the decision and the reason for it.>
