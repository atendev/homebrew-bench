---
id: 129
title: Foresight reuses attacks_against
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T13:43:12Z
---

## Question

Optional. Model Foresight with the `attacks_against` modifier target from 079 (disadvantage on attacks against the bearer) plus advantage on the bearer's D20 tests.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Optional; take it only if the D20-test advantage fits the existing modifier targets without a new one.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution.

## Answer

Foresight is modeled with four modifiers that all existed already, lasting 8 hours on one target: advantage on `attack_rolls`, `saving_throws` and `ability_checks`, and disadvantage on `attacks_against` (decided in auto mode). No engine or vocabulary change, so no epoch bump.

Its spell lift row moves from not measured to measured, pre-cast before every fight.

Left out:

- The engine reads no `ability_checks` modifier, so escape checks and Initiative get no advantage. This also leaves the Hex and Bestow Curse ability-check disadvantage doing nothing.
- Death saves are rolled without advantage (Holy Aura has the same gap).
- The planner gives attack-roll advantage no value when it picks who gets Foresight, so it chooses on saves and defence alone. The measured lift may be lower than with the best bearer.

An agent clause tells the live agent about the first two.

Moved baseline rows (`data/baseline/spell-lift.json`, one of 667):

| Foresight, level 9, party level 17 | Before | After |
| --- | --- | --- |
| status | not measured | measured |
| control win rate | - | 0.5992 |
| win lift | - | +0.1165 (0.083 to 0.150, 1100 fights) |
| single-monster lift | - | +0.068 (0.016 to 0.120) |
| group lift | - | +0.165 (0.123 to 0.208) |
| casualty change | - | -0.0955 (-0.130 to -0.061) |

Report: [decision report](../assets/129-foresight-reuses-attacks-against-report.md)
