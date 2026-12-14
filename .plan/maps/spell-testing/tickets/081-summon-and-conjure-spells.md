---
id: 081
title: Summon and conjure spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Should the engine model summoned creatures, and how? The ranking puts Conjure Animals, Animate Objects, Conjure Elemental, Summon Dragon, Conjure Celestial, Arcane Sword and Shapechange high on importance and very high on engine cost (48 to 98).

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide: summoned combatants in the initiative order or a damage rider, who controls them, how the batch policy picks their actions, how they count in casualties and win rate, and whether any of these are out of scope for the engine.
- Shapechange is a full stat block replacement and may be a separate yes or no.

## Resolution

<Filled in at close: the decision and the reason for it.>
