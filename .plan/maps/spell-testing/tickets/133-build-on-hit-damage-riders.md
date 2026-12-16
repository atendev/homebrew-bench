---
id: 133
title: Build on-hit damage riders
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Build 125's builds B1 to B3 vocabulary: the `extra_damage` timed-modifier rider (`from: source` marks and `from: bearer`), crit doubling, `extra_dice` reaching the rider's dice, the `weapon` and `melee_weapon` attack filters, the Hex and Hunter's Mark entries, mark-before-Action, the recast rule, and batch valuation of a mark. Follow 125's Resolution for the shape, order, tests, ADR and policy bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite](125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (report: ../assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md) (build B1).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

Built 125's B1 vocabulary: `extra_damage` rider (`from: source` marks, `from: bearer`), crit doubling, `extra_dice` reaching rider dice, `weapon`/`melee_weapon` filters (a `by_spell` flag; repeats, zone moments and delayed effects count as a spell's attack), Hex and Hunter's Mark entries, mark-before-Action, recast rule, mark valuation (top-ranked opponent only). Policy 17, engine 0.1.84, ADR 0031, ADR 0012 amendment, CONTEXT terms, one baseline regen. Council: round 2 claude 8 APPROVE (gemini stalled, cancelled; gpt skipped). Report: [assets/133-build-on-hit-damage-riders-report.md](../assets/133-build-on-hit-damage-riders-report.md). Known biases: mark valuation counts the top opponent only; a mark never moves after its target drops.
