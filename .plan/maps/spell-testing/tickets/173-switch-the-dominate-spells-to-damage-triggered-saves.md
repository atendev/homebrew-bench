---
id: 173
title: Switch the Dominate spells to damage-triggered saves
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
