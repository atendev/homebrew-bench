---
id: 094
title: Build repeat spell attacks
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the repeat grant from 081: on its later turns (never the cast turn) while the spell lasts, the caster gets a Bonus Action that repeats the entry's listed effects at the cast level, with the same scaling and target cap, no engagement check, unavailable once the caster is down. Migrate Spiritual Weapon and Arcane Hand (agent clauses today) and add Arcane Sword and Conjure Fey (Frightened rider repeats too). Batch scores the repeat as expected damage and control and takes it when it beats every other Bonus Action plan; casting is valued as cast-turn effects plus the repeat's value over the buff horizon. Repeat damage is credited to the cast.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution. Independent of 091 to 093.

## Resolution

Built the repeat grant: engine 0.1.83, policy v16, ADR 0030, CONTEXT term "Repeat grant", CHANGELOG, batch-mode reference.

- **Flag**: a spell entry may carry `repeat: true`; the loader refuses it on a non-concentration spell, with no effects, with delayed effects, or with effects other than `attack` and `saving_throw`.
- **Grant** (`RepeatGrant {spell_id, level, armed}`): set on cast, armed by `finish_turn` (never the cast turn; a pre-cast arms it at once), cleared when concentration ends. The Bonus Action `repeat` replays the entry's effects at the cast level with the same scaling and target cap, no slot, no engagement check, no move; a `repeat` event.
- **Policy**: `repeat_plan` scores it as any attack plan (damage, control, survival) and takes it when it beats every other Bonus Action plan; a cast adds `repeat_gain` (repeat score per round over the buff horizon, cut to rounds left, weighted by concentration keep); `dismissal_cost` counts the repeat. `tally_casts` credits repeat damage to the cast.
- **Data**: Spiritual Weapon and Arcane Hand move to the flag (agent clause removed); `arcane-sword` and `conjure-fey` added (fear approximated as `until_end_of_next_turn`). Grasping Hand grapple repeat and Spiritual Weapon's damage modifier stay unmodeled; a repeat plays one target in policy.
- **Baselines** regenerated once (`--threads 4`): curve, panel and spell lift, because the new standard caster blocks changed the party fingerprint. Panel members changed at level 11 single and level 13 group. Spell lift: 148 of 430 shared rows moved, 5 new; Spiritual Weapon's lift rises at seven of eight levels (headline +0.095 to +0.125, level 13 cast 7 +0.057 to +0.118), Arcane Hand stays near zero. Every moved row is in [094-moved-rows.md](../assets/094-moved-rows.md). Full suite passes (1017 tests).
- **Council**: auto, two seats (GPT out of quota). Claude seat round 1 DISAPPROVE 7 (moved rows incomplete, fixed), round 2 DISAPPROVE 6 (count mismatch, fixed), round 3 APPROVE 8; Gemini seat round 1 APPROVE 8, round 4 confirming APPROVE 8. Three minor problems declined (see report).
- **Surfaced**: none.
- Report: [094 report](../assets/094-build-repeat-spell-attacks-report.md).

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | implement 5m | tools 45 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 159k | cost $1.82 sonnet-5-5
