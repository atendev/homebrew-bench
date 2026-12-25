---
id: 220
title: Decide whether zone plans look past the buff horizon
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Should the batch planner's zone score count caster turns past `BUFF_HORIZON = 2`, and if so what else must change with it, given that a longer horizon alone makes Storm of Vengeance get cast and lowers the party's win rate?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [213 Why batch never casts Storm of Vengeance](213-why-batch-never-casts-storm-of-vengeance.md) (research: ../assets/213-why-batch-never-casts-research.md, report: ../assets/213-why-batch-never-casts-storm-of-vengeance-report.md).
- `zone_plan` counts turns 1 and 2 only (ADR 0028), so the turn-3 lightning bolts, hail and cold never score.
- Measured with a temporary override inside `zone_plan`: at horizon 3 or 10 Storm of Vengeance is cast 137 times with win lift -5.6% (-8.5 to -2.7). The override changes every zone plan, monsters included, in both spell and control fights.
- Not proven: why casting it loses fights. A likely reason is that the planner overrates the turn-3 bolts against what the caster gives up (Haste, concentration often lost), but no fight was traced.
- No ticket for Earthquake: at horizon 10 it is cast 9 times with a lift whose interval spans 0.

## Resolution

<Filled in at close: the decision and the reason for it.>
