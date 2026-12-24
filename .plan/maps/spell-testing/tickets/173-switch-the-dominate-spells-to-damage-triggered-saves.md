---
id: 173
title: Switch the Dominate spells to damage-triggered saves
type: task
mode: AFK
status: closed
blocked_by: [172]
claimed: false
---

## Question

Move `dominate-person` and `dominate-monster` to the damage-only form (`turn_end: false`, `on_damage: normal`) in place of `concentration`, and remove the damage-save clause, so the save becomes an engine roll.

## Notes

- **Needs the user's say-so before the regen runs.** The standard casters from level 13 to 20 carry these spells, so the edit needs a party-block regeneration and stales many rows (a wide regen). It should share another ticket's wide regen.
- Source: [122 Hideous Laughter damage-triggered repeat save](122-hideous-laughter-damage-triggered-repeat-save.md) (report: ../assets/122-hideous-laughter-damage-triggered-repeat-save-report.md; shape under its Resolution).
- Party files: `data/party/standard-spells.json` and `data/party/standard/standard-caster-13.json` to `standard-caster-20.json`.
- The wide regen is shared with [175](175-build-the-hold-chance-and-condition-overlap.md) and [177](177-build-one-damage-event-per-source.md).

## Resolution

`dominate-person` and `dominate-monster` take `until_save {wis, concentration: true, on_damage: normal, turn_end: false}` and lose the damage-save clause, so the engine rolls the save on each damage. Caster blocks 13 to 20 are regenerated. Baseline tables are stale until the shared regen: 2728 of 6820 curve rows, 216 of 539 spell rows and the spell panel at 13, 15 and 17. Report: [173 report](../assets/173-switch-the-dominate-spells-to-damage-triggered-saves-report.md).

Timing: wall 8m, active 8m, user 0s, wait 0s, blocked 0s | setup 7m, audit 35s (1 round) | tools 30 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 124k | cost $0.78 sonnet-5-6 + $0.01 haiku-5-5
