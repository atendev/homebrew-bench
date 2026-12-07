---
id: 035
title: Countered casts in the lift diagnostic
type: task
mode: AFK
status: closed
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

Each spell lift row now carries `countered`, the casts of the tested spell that a counter cancelled, in `lift.json`, `report.txt` and `data/baseline/spell-lift.json`. Shipped as engine 0.1.53 with policy v6 unchanged.

- A countered cast stays in `casts` and in the per-cast divisor, and is credited with no damage or healing, so no existing number moves.
- The field follows `casts`: absent on `not_measured` rows, 0 on `never_cast` rows.
- The regenerated baselines differ from the old ones only in `countered` and `engine_version`.

Decision report: [../assets/035-countered-casts-in-the-lift-diagnostic-report.md](../assets/035-countered-casts-in-the-lift-diagnostic-report.md).

Timing: wall 59m, active 57m, user 0s, wait 1m, blocked 0s | implement 53m, audit 4m (2 rounds), gate 38s | tools 100 (4 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 154k | cost $2.27 sonnet-5-5 + $0.01 haiku-5-5
