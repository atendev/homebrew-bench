---
id: 077
title: Build plain save-damage spells
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Model the highest-ranked SRD spells that deal damage on a saving throw with the effect vocabulary we already have: Flame Strike, Circle of Death, Fire Storm, Harm, Freezing Sphere, Blight, Inflict Wounds, Thunderwave, Eldritch Blast, Sorcerous Burst, Weird and Delayed Blast Fireball.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket: regenerate the spell baseline once for the whole batch, and do not run it beside another regen ticket.
- A spell the vocabulary cannot express (Eldritch Blast multi-beam targeting, Sorcerous Burst exploding dice, Weird fear plus repeating damage, Delayed Blast Fireball growth) is left out and listed under Surfaced with the missing piece. Do not invent vocabulary.

## Resolution

<Filled in at close: the decision and the reason for it.>
