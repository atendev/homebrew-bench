---
id: 154
title: Areas of chosen creatures spare allies
type: task
mode: AFK
status: closed
blocked_by: [153]
claimed: false
---

## Question

Sweep the modelled area spells whose text lets the caster choose targets (Slow is one) and add `spares: chosen`.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.

## Resolution

`sleep` and `slow` take `spares: chosen`, since both texts say "creatures of your choice". No other modelled area or zone needed it. Only Slow's picks can change, and one Slow spell row moved. The standard party casts Sleep, so the whole baseline was restamped; no curve or panel value moved. Engine 0.1.101, no epoch bump. Report: [154 report](../assets/154-areas-of-chosen-creatures-spare-allies-report.md).

Timing: wall 52m, active 52m, user 0s, wait 0s, blocked 0s | setup 52m | tools 46 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 118k | cost $0.88 sonnet-5-6 + $0.01 haiku-5-5
