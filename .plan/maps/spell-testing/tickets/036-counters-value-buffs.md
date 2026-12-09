---
id: 036
title: Counters value buffs
type: task
mode: AFK
status: closed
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

A counter now values a buff cast as the caster's own planner does. `cast_value` adds the held cast's timed modifiers (ADR 0012 horizon, rounds left, concentration keep chance, nothing for a modifier its bearer already has). Shipped as engine 0.1.61 with policy v8.

- A cast of only modifiers counts the target-borne ones on each standing target and the caster-borne ones once. A cast that also attacks or forces a save counts only the caster-borne ones, as its plan does. A heal or an area adds nothing. The resource cost is not subtracted from the denied value.
- What the planner scores zero is still never countered: a spell with no effects, `temp_hp`, a roll modifier, a self-teleport. These are recorded as known limits in ADR 0019.
- Baselines regenerated at 4 threads. Only the Lich fixture's curve cells moved (the CR 21 and 22 pools, by 0 to 2 wins of 100 per level). Mage and Archmage cells are identical, because the party never casts Haste against them. The spell panel and spell lift changed only in version and fingerprint fields.
- 766 tests pass.

Decision report: [../assets/036-counters-value-buffs-report.md](../assets/036-counters-value-buffs-report.md).

Timing: wall 52m, active 52m, user 0s, wait 0s, blocked 0s | implement 47m, audit 3m (1 round) | tools 91 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 147k | cost $3.00 sonnet-5-5 + $0.01 haiku-5-5
