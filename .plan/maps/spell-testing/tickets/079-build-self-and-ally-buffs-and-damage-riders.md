---
id: 079
title: Build self and ally buffs and damage riders
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Model the highest-ranked SRD buffs and damage riders: Blur, Shield of Faith, Stoneskin, Hex, Hunter's Mark, Divine Smite, Holy Aura, Enlarge/Reduce and Vampiric Touch.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above.
- Hex, Hunter's Mark and Divine Smite add damage on a hit. If the vocabulary has no on-hit rider, stop at those three and surface the gap, and model the rest.
- Holy Aura and Enlarge/Reduce are the most likely to need new effect kinds.

## Resolution

<Filled in at close: the decision and the reason for it.>
