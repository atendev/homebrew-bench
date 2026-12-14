---
id: 078
title: Build save-or-suck condition spells
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Model the highest-ranked SRD spells that apply a condition on a failed saving throw, with repeat saves where the text has them: Banishment, Hideous Laughter, Irresistible Dance, Blindness/Deafness, Phantasmal Killer, Flesh to Stone, Eyebite, Divine Word, Maze, Bestow Curse, Color Spray and Sunbeam.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above. Repeat-save and concentration-tied durations already exist (053, 057, 058).
- Leave out and surface any spell the vocabulary cannot express: the Maze escape check, the Flesh to Stone three-save count, Divine Word hit-point thresholds, Eyebite per-turn retargeting, and Phantasmal Killer disadvantage are the likely ones.

## Resolution

<Filled in at close: the decision and the reason for it.>
