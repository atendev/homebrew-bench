---
id: 174
title: One damage event per source
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Should damage of several types from one effect count as one event for concentration saves, death save failures and damage-triggered repeat saves?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [122 Hideous Laughter damage-triggered repeat save](122-hideous-laughter-damage-triggered-repeat-save.md) (report: ../assets/122-hideous-laughter-damage-triggered-repeat-save-report.md; shape under its Resolution).
- Existing fault: a save that deals two damage types (Flame Strike, Ice Storm, Meteor Swarm) calls `apply_damage` once per type, so it causes two concentration saves and two death save failures (`bench-core/src/engine/damage.rs`).
- Changing it would move existing rows.

## Resolution

<Filled in at close: the decision and the reason for it.>
