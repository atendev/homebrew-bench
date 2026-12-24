---
id: 168
title: Build source-only attack Disadvantage and spell-damage marks
type: task
mode: AFK
status: closed
blocked_by: [158]
claimed: false
---

## Question

Build `attack_rolls_against_source` and `spell_damage: true` on `extra_damage`, including their valuation and the `from: source` mark rule, per 120's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [120 Bestow Curse choice](120-bestow-curse-choice-of-curses.md), Resolution.
- No regen: edits no entry and leaves `POLICY_VERSION` and `RULES_EPOCH` alone. Check with `bench baseline status` and `bench baseline verify --sample N`; stop and ask if either shows a moved row.

## Resolution

Built as 120 describes. `attack_rolls_against_source` and `extra_damage.spell_damage` work in the engine and the batch planner, with tests and amended ADRs 0005, 0012 and 0031. The first-round drop applies to a mark that is the whole effect of an Action cast; a mark landing on a failed save (Bestow Curse) goes through `rider_value` and scores as before, as the spec states. No entry changed and no baseline row moved. Decision report: [../assets/168-build-source-only-attack-disadvantage-and-spell-damage-marks-report.md](../assets/168-build-source-only-attack-disadvantage-and-spell-damage-marks-report.md).

Timing: wall 29m, active 22m, user 7m, wait 0s, blocked 0s | implement 28m, audit 43s (1 round) | tools 70 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 195k | cost $1.99 sonnet-5-6 + $0.01 haiku-5-5
