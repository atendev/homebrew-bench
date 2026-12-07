---
id: 035
title: Countered casts in the lift diagnostic
type: task
mode: AFK
status: open
blocked_by: [034]
claimed: false
---

## Question

Add a `countered` count to the per-cast diagnostic and `spell-lift.json`, as decided in [Counter pricing](022-counter-pricing.md). Blocked by Build counter pricing, so `spell-lift.json` is regenerated one ticket at a time.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Add a `countered` count to the per-cast diagnostic in the spell lift output and to `spell-lift.json`. No policy bump.
- Build after [Build counter pricing](034-build-counter-pricing.md) is merged, then regenerate the spell baseline with `--threads 4` or lower.
- Decision report of the source ticket: [../assets/022-counter-pricing-report.md](../assets/022-counter-pricing-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
