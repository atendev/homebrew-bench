---
id: 201
title: Upcast rows for summon entries that scale only through `cast_level` formulas
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T16:45:24Z
---

## Question

Should a summon entry whose numbers scale only through `cast_level` formulas get upcast rows in spell batch? Rows come from `has_upcast_rule` (`bench-core/src/spell_lift.rs`), and an `upcast_clause` added to force them would make the live agent apply the scaling twice.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [095 Skill: summon spells](095-skill-summon-spells.md) (report: ../assets/095-skill-summon-spells-report.md). See "Upcast on a summon whose numbers are formulas".

## Resolution

<Filled in at close: the decision and the reason for it.>
