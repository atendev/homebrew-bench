---
id: 128
title: Build Vampiric Touch lifesteal
type: task
mode: AFK
status: open
blocked_by: [094, 143]
claimed: false
---

## Question

Build lifesteal (the caster heals for half the damage a spell deals) and model Vampiric Touch with it, using the repeat spell attacks from 094.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Vampiric Touch needs 094's repeat spell attacks and a heal for half the damage dealt; a test pins its absence and must change with this ticket.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution.

## Resolution

<Filled in at close: the decision and the reason for it.>
