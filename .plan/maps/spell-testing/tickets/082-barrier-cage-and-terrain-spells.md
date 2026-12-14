---
id: 082
title: Barrier, cage and terrain spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Should the engine model walls, cages and terrain? Forcecage, Wall of Force, Resilient Sphere, Blade Barrier, Reverse Gravity, Earthquake and Storm of Vengeance rank well on importance and cost 60 to 91 to model.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- The engine has no positions beyond the existing target-point and area shapes. Decide whether a barrier or terrain effect is worth the positional model it needs, or whether these stay out of the effects file and go to agent clauses.

## Resolution

<Filled in at close: the decision and the reason for it.>
