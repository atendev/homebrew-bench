---
id: 075
title: Cast card warns when a target is gated out
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Make the cast card say so when a target is skipped because a saving throw's creature-type gate rules it out, instead of listing it as hit.

## Notes

- Found by [Batch planner pads a target the spell cannot affect](073-batch-planner-pads-a-target-the-spell-cannot-affect.md). The engine now logs a `no_effect` event for the skipped save; the card should read it.
- Skills: `tdd`, `codebase-design`.
- Not a regen ticket unless the card's text feeds a baseline; check first.

## Resolution

The cast card is printed before targets are chosen, so it warns in two ways with no new flag. When every effect of the cast is a save with a `creature_type_gate`, it prints a `Reaches only <types> creatures` line (JSON `type_limit`). With `--caster` it also prints a `Warning:` line naming each active combatant of the encounter, the caster aside, whose type the gate rules out (JSON `gated_out`). One predicate, `cast_card::rules_out`, now serves the card and the batch planner's `type_barred`, which stays behavior-identical. `SavingThrow::reaches` and `data/spells/effects.json` are untouched. Card output only: no baseline, policy or replay hash moves, so no regen and the engine stays 0.1.76.

Council auto two-seat, `COUNCIL APPROVE | round 2 | claude 9 | gemini 8 | gpt skipped`. Report: [../assets/075-cast-card-warns-when-a-target-is-gated-out-report.md](../assets/075-cast-card-warns-when-a-target-is-gated-out-report.md).

Timing: wall 13m, active 10m, user 0s, wait 3m, blocked 0s | setup 7m, audit 5m (1 round) | tools 73 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 135k | cost $1.84 sonnet-5-5 + $0.01 haiku-5-5
