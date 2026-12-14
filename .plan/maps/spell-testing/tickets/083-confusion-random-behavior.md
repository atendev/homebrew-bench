---
id: 083
title: Confusion random behavior
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

How should the engine run Confusion? It scores second among the area spells for importance (91) but its target acts on a random behavior table each turn.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide whether a random-action table fits the closed effect vocabulary (ADR 0005), whether live mode lets the agent roll it, and what the batch planner assumes. Other control spells that override a creature's turn would reuse the answer.

## Resolution

<Filled in at close: the decision and the reason for it.>
