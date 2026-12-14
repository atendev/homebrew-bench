---
id: 074
title: Hold Monster has no Undead exclusion
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Give `hold-monster` in `data/spells/effects.json` the creature-type limit the SRD states (any creature except Undead), so the engine and the batch planner skip an Undead target as they now skip a non-humanoid for Hold Person.

## Notes

- Found by [Batch planner pads a target the spell cannot affect](073-batch-planner-pads-a-target-the-spell-cannot-affect.md). Read its decision report first: [../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md](../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md).
- `SavingThrow::reaches` reads `creature_type_gate` as an allow list of types. The ticket must check whether an exclude list is needed (every type but Undead) and add one only if so.
- Skills: `tdd`, `codebase-design`.
- Regen ticket: do not batch it with another regen ticket. Regenerate baselines only if a cell moves, diff every moved cell and report real win up and down counts. Use `nice -n 19` and `--threads 4` or lower.

## Resolution

`hold-monster` carries `creature_type_exclude: ["undead"]`, so the engine skips its save on an Undead target (a `no_effect` event) and the batch planner leaves that target out and pads in another, as for Hold Person. An exclude list was needed: stat block types are raw strings (`swarm of tiny beasts`, `swarm of tiny undead`), so an allow list of the SRD types would have cut swarms of beasts. The new `SavingThrow.creature_type_exclude` is a deny list that matches any whole word of the type, case ignored; `SavingThrow::reaches` is now allow and not excluded. The allow list is unchanged, so Hold Person is too. Engine 0.1.77, policy v13.

Regen (release build, `--threads 4`): curve 620 cells, 0 moved, wins up 0, down 0, 0 band changes; panel 0 members moved; spell lift 355 rows, 1 moved: Hold Monster at party level 17, casts 8 to 1 and ids per cast 2.0 to 1.0, lift unchanged at 0.0. Baselines committed with the new fingerprints.

Council auto two-seat, `COUNCIL APPROVE | round 1 | claude 9 | gemini 8 | gpt skipped`. Report: [../assets/074-hold-monster-has-no-undead-exclusion-report.md](../assets/074-hold-monster-has-no-undead-exclusion-report.md).

Timing: wall 2h00m, active 2h00m, user 0s, wait 0s, blocked 0s | implement 1h55m, audit 4m (1 round) | tools 97 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 141k | cost $2.53 sonnet-5-5 + $0.01 haiku-5-5
