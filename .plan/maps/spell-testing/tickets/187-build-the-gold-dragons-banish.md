---
id: 187
title: Build the gold dragons' Banish
type: task
mode: AFK
blocked_by: [163]
---

## Question

Model Banish on both gold dragons: a Charisma save, Force damage (adult 3d6 at DC 21, ancient 7d6 at DC 24), then a seal and Incapacitated, both `rounds: 1`.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [156 Creatures that leave the fight](156-creatures-that-leave-the-fight.md) (report: ../assets/156-creatures-that-leave-the-fight-report.md); see its Resolution.
- Check that a seal loads in a stat block's `on_failure`.
- The fixtures are generated: edit through `data/srd/corrections.json` or the importer.
- Regen ticket: regenerate only the rows `bench baseline status` names, once at the end. Never run beside another regen ticket.

## After the engine overhaul

The ancient dragon deals 7d6, not 3d6 (`data/srd/2024/5e-SRD-Monsters.json`, Banish). The adult is a level 13 panel member, so that level's lift rows go stale too.
