---
id: 223
title: Regenerate the baselines for the concentration estimate
type: task
mode: HITL
blocked_by: [222, 205, 183, 194, 150, 226, 228]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T09:26:16Z
---

## Question

Run the one shared full regen after 222, 205, 183, 194, 150 and 226: curve, then panel, then spells.

## Notes

- Full regen: the user approved it on 2026-12-28. Start it with `scripts/regen.sh`, only the rows `bench baseline status` names; never edit `data/baseline/*.json`.
- Regen ticket. Never run beside another regen ticket.
- Report the CR curve's moved cells, changed panel members and the spells 197 did not measure: Sleep first (largest probe lift, +0.141), Sunburst, Hold Monster, Banishment, Irresistible Dance, Divine Word, Stinking Cloud, Contagion, Flesh to Stone and Hideous Laughter. Stop and ask if a spell's win rate with it falls wholly below its old interval (from [205](205-build-the-condition-horizon.md)).
- After a feature epoch bump from 150, also run `bench baseline verify --sample 40 --threads 4`.

## After the engine overhaul

205, 183 and 194 each also needed a full regen, and 150 may stale rows. All of them now share this one, and 205's curve, panel and spell report moved here.

## Answer

Curve, panel and spell baselines regenerated with 0.1.127 (rules epoch 5, policy 25). No row is stale, `verify --sample 40` reproduced all 120 rows, and `cargo test` passes. 83 spell rows fell wholly below their old interval, so the ticket stopped and asked. A monster-by-monster run of all 83 with the old and new engine showed the drops come from swapped spell panel members: on monsters in both panels the win rate with the spell changed by +0.006 on average. The one exception is Charm Person at party level 5 (-0.043 on shared monsters). The user accepted the new tables and asked for a follow-up ticket on panel size.

Excluded: changing how the panel is picked (the follow-up).

Report: [223 report](../assets/223-regenerate-the-baselines-for-the-concentration-estimate-report.md), [moved numbers](../assets/223-regenerate-the-baselines-for-the-concentration-estimate-tables.md).
