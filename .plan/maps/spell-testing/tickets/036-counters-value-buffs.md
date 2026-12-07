---
id: 036
title: Counters value buffs
type: task
mode: AFK
status: open
blocked_by: [035]
claimed: false
---

## Question

Make a counter value a buff cast as the caster's own planner values it, as decided in [Counter pricing](022-counter-pricing.md). Blocked by Countered casts in the lift diagnostic.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Today a buff cast scores zero in the counter's `cast_value`, so a limited counter never denies one. This ticket values a buff cast the way the caster's planner values it. It is a policy bump, so the curve, the spell panel and the spell baseline need regeneration with `--threads 4` or lower.
- Build after [Countered casts in the lift diagnostic](035-countered-casts-in-the-lift-diagnostic.md) is merged, so `spell-lift.json` is regenerated one ticket at a time. Counter pricing itself is [Build counter pricing](034-build-counter-pricing.md).
- Decision report of the source ticket: [../assets/022-counter-pricing-report.md](../assets/022-counter-pricing-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
