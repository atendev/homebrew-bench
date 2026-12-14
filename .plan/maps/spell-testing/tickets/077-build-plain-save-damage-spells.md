---
id: 077
title: Build plain save-damage spells
type: task
mode: AFK
status: closed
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

Eight of the twelve spells are modelled in `data/spells/effects.json` with the existing vocabulary: Flame Strike (10-foot-radius, 40-foot-high cylinder, fire and radiant dice that both grow per slot), Circle of Death and Freezing Sphere (60-foot spheres), Fire Storm (ten 10-foot cubes read as one 20-foot cube, a medium area), Harm, Blight and Inflict Wounds (single target, cap 1; Harm's Hit Point maximum loss and Blight's Plant auto-fail are agent clauses), and Thunderwave (15-foot cube from self, push 10 on a failed save). Inflict Wounds follows the SRD 5.2.1: a Constitution save for 2d10 necrotic. Eldritch Blast, Sorcerous Burst, Weird and Delayed Blast Fireball are left out because the vocabulary cannot express them, and a test pins their absence. The engine is 0.1.78; the baseline was regenerated once (panel and curve moved only in `engine_version` and the effects fingerprint; spell lift is 102 spells, 8 new, 94 unchanged). 885 tests pass.

Council auto two-seat, `COUNCIL APPROVE | round 2 | claude 8 | gemini 8 | gpt skipped`. Three minor problems declined (Fire Storm cube size; two Freezing Sphere clause wording gaps). Report: [../assets/077-build-plain-save-damage-spells-report.md](../assets/077-build-plain-save-damage-spells-report.md).

Timing: wall 1h36m, active 1h34m, user 0s, wait 1m, blocked 0s | implement 1h30m, audit 2m (2 rounds), gate 2m | tools 96 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.18 sonnet-5-5 + $0.01 haiku-5-5
