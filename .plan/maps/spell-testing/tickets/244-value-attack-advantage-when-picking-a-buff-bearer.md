---
id: 244
title: Value attack advantage when picking a buff's bearer
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2027-01-01T11:17:51Z
---

## Question

The planner does not value attack-roll advantage when it picks a buff's bearer. Make it. Changes outcomes: needs a rules vintage step and an epoch decision (ADR 0035, 0036). Treat as a regen ticket; never run beside another one.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [129](129-foresight-reuses-attacks-against.md) (report: ../assets/129-foresight-reuses-attacks-against-report.md).

## Answer

The planner now values Advantage on attack rolls for a buff's bearer (engine 0.1.153). It is worth, per round, the extra damage from real hit chances against the bearer's top target, and nothing to a bearer whose saves do more. Live saves from before the `AttackAdvantageValue` vintage keep the old choice. It has its own feature epoch, `attack_advantage`, so only the one Foresight row re-ran.

Left out: a flat constant (real hit chances were already used for Faerie Fire), and other opponents, Bonus Actions, reactions and legendary actions in the gain.

Moved baseline rows (`data/baseline/spell-lift.json`, one of 693):

| Foresight, level 9, party level 17 | Before | After |
| --- | --- | --- |
| win lift | +0.1505 (0.114 to 0.187, 1100 fights) | +0.1895 (0.154 to 0.225) |
| single-monster lift | +0.086 (0.031 to 0.141) | +0.164 (0.111 to 0.217) |
| casualty change | -0.1555 (-0.192 to -0.119) | -0.1905 (-0.227 to -0.154) |

Report: [decision report](../assets/244-value-attack-advantage-when-picking-a-buff-bearer-report.md)
