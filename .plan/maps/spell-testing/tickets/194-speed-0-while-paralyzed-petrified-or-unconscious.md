---
id: 194
title: Speed 0 while Paralyzed, Petrified or Unconscious
type: task
mode: AFK
blocked_by: [193]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T08:08:05Z
---

## Question

Give Paralyzed, Petrified and Unconscious creatures Speed 0. Batch currently walks them into melee.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [171 Dodge as an action any creature can take](171-dodge-as-an-action-any-creature-can-take.md) (decision in its Resolution; report: ../assets/171-dodge-as-an-action-any-creature-can-take-report.md).
- Needs a `RULES_EPOCH` bump and a `RulesVintage` step (ADR 0035, required by 171). This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). Name any test that reads committed rows and fails until then.

## After the engine overhaul

Change both `walk_speed` and the flyer branch of `speed_is_zero` (`engine/rolls.rs`). The source ticket (171) also requires a `RulesVintage` step, which this ticket had left out. The regen moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
