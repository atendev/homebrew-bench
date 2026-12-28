---
id: 126
title: Build the Stoneskin temporary resistance modifier
type: task
mode: AFK
blocked_by: []
---

## Question

Build a timed modifier that grants resistance to all bludgeoning, piercing and slashing damage (SRD 5.2.1, magical or not) for a spell's duration, and model Stoneskin with it.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Stoneskin was left out because the engine has no temporary resistance; a test in `bench-core/src/spell/tests.rs` pins its absence and must change with this ticket.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution.

## After the engine overhaul

`data/srd/2024/5e-SRD-Spells.json` gives Stoneskin Resistance to Bludgeoning, Piercing and Slashing, with no "nonmagical" limit. No temporary resistance exists yet. The planner's resistance-adjusted averages (`tactics/resist.rs`) must see the modifier.

## Resolution

<Filled in at close: the decision and the reason for it.>
