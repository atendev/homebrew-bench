---
id: 127
title: Build Enlarge/Reduce: read damage_rolls and model size
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Make the engine read the `damage_rolls` modifier target, which it never reads today, and model the size change Enlarge/Reduce makes, then model the spell.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Enlarge/Reduce was left out because `damage_rolls` is never read and no size change exists; a test pins its absence and must change with this ticket.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution.

## Resolution

<Filled in at close: the decision and the reason for it.>
