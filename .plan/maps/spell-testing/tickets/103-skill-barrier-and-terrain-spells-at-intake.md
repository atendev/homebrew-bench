---
id: 103
title: "Skill: barrier and terrain spells at intake"
type: task
mode: AFK
blocked_by: [098, 100, 102]
---

## Question

Write the intake skill text for barrier and terrain spells: writing seal and `wall: true` entries (the caster-turn text is already written), the refusal "terrain and barrier geometry is not modeled" for a spell whose only combat effect is terrain or geometry, and the intake flags for modeled spells with terrain parts.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`. Edit `.agents/skills/homebrew-bench/`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Docs only, no baseline regen.

## After the engine overhaul

`references/spell-zones.md` already covers `source_start_turn`, `source_end_turn`, `turns`, `pick` and `break_concentration`. Still missing: `wall: true`, seal entries and the terrain refusal. Also fix the line in `spell-zones.md` that lists a wall as only an agent clause (the "Neither" bullet), and the sealed-off refusal in `spell-intake.md` (the "creature sent out of the fight" bullet).

## Resolution

<Filled in at close: the decision and the reason for it.>
