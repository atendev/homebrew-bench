---
id: 228
title: Plan Line breaths as areas in the batch attack planner
type: task
mode: AFK
blocked_by: [222]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T09:12:34Z
---

## Question

The batch attack planner reads area saves through `prose_area`, so it plans a Line breath as a single-target strike. Plan it as an area, using the helper ticket [222](222-count-breath-weapons-in-the-concentration-estimate.md) added.

The one shared full regen (ticket 223) covers the rows this moves, so do not regenerate here. Name any test that fails until then.

## Notes

- Skills: `tdd`, `code-review`.
- Source: Follow-up of ticket 222 ([report](../assets/222-count-breath-weapons-in-the-concentration-estimate-report.md)).

## Answer

The batch attack planner now plans Line breaths, and the storm giant's Cylinder, as areas (policy v25). `prose_area` reads the two-size texts itself, so `area_save_rolls` uses it alone. Nothing was regenerated; five tests reading committed rows fail until ticket 223, as they did before this change.

Details: [report](../assets/228-plan-line-breaths-as-areas-in-the-batch-attack-planner-report.md).
