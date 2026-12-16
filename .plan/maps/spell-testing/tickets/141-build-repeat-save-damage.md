---
id: 141
title: Build repeat-save damage
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build 106's `repeat_damage: [Damage]` key on the saving throw: loader rules, engine resolution at the repeat-save moment, live dice treatment, upcast `extra_dice`, and planner valuation (average repeat damage times the sum of p^k over the buff horizon). `engine_version` and the policy version both bump. It adds no entries and moves no baseline, so it is not a regen ticket.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [106 Weird fear plus repeating damage](106-weird-fear-plus-repeating-damage.md) (report: ../assets/106-weird-fear-plus-repeating-damage-report.md) (Build 1).

## Resolution

Built 106's `repeat_damage: [Damage]` key on the saving throw: loader rules (empty list, no direct un-dc'd `until_save`, mixed abilities or `source_ability` refused; the dead `repeat_save` field refused by the spell loader), a `RepeatDamage` state record written only when the condition or modifier lands, resolution at the repeat-save moment (once per failed group, in group order, nothing for a down bearer), player-dice treatment in live mode with a `repeat_damage` event, upcast `extra_dice` on matching die size, and planner valuation `repeat_damage_value` (average x p_fail x sum of p^k x concentration). Policy 18, engine 0.1.85, ADR 0032, ADR 0012 line, CONTEXT term. One baseline regen moved only the version stamps. Council: round 2 claude 9 APPROVE (gemini stalled, cancelled; gpt skipped). Report: [assets/141-build-repeat-save-damage-report.md](../assets/141-build-repeat-save-damage-report.md). Known bias: a record left by a condition that ended another way waits for the next repeat save to drop.

Timing: wall 5h56m, active 5h55m, user 0s, wait 0s, blocked 0s | setup 36s, implement 5h50m, audit 3m (1 round), gate 1m | tools 194 (6 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 156k | cost $6.05 sonnet-5-5 + $0.02 haiku-5-5
