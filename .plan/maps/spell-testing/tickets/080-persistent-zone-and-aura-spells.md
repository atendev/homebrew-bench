---
id: 080
title: Persistent zone and aura spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

How should the engine model a spell that leaves a damaging or controlling zone, or an aura that follows the caster? The ranking puts Spirit Guardians first, with Black Tentacles, Entangle, Cloudkill, Insect Plague, Stinking Cloud, Moonbeam, Call Lightning, Incendiary Cloud, Conjure Woodland Beings, Conjure Minor Elementals, Guardian of Faith and Sleet Storm behind it.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide what counts as a zone (where it sits, whether it moves, who is in it at the start and end of a turn, what happens on entry), how it ends, and what the batch planner does with it. Cost scores run 38 to 65.
- Settle the smallest vocabulary that covers Spirit Guardians and Black Tentacles first. Then say which of the others fit and which stay out.
- Close with the build tickets it implies, written for the grilling to create.

## Resolution

<Filled in at close: the decision and the reason for it.>
