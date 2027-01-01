---
id: 127
title: "Build Enlarge/Reduce: read damage_rolls and model size"
type: task
mode: AFK
blocked_by: []
---

## Question

Redesign first: riders and `choose_one` now cover much of this. Then close the gaps below and model the spell. Reading the unread `damage_rolls` modifier target may not be the best route.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Enlarge/Reduce was left out because `damage_rolls` is never read and no size change exists; a test in `bench-core/src/spell/tests.rs` pins its absence and must change with this ticket.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution.

## After the engine overhaul

- Enlarge's +1d4 fits `ExtraDamage {from: bearer}` (ADR 0031), and the two options fit `choose_one`.
- Gaps: Reduce subtracts 1d4; a rider needs a fixed damage type; `damage_rolls` (`ModifierTarget::DamageRolls`, `effect.rs`) is still unread; the engine never reads size.

## Resolution

<Filled in at close: the decision and the reason for it.>
