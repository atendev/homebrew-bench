---
id: 178
title: Build `plus` on damage effects and use it for the Slaying Bow
type: task
mode: AFK
status: closed
blocked_by: [177]
claimed: false
---

## Question

Add `plus: [Damage]` to a `damage` effect and use it for the Solar's Slaying Bow, so it is one damage event.

## Notes

- Source: [174 One damage event per source](174-one-damage-event-per-source.md) (report: ../assets/174-one-damage-event-per-source-report.md); see its Resolution.
- Scope: schema, loader, `resolve_damage`, the planner's value, the cast card, upcast `extra_dice` (picks an entry as it does in a save's list), the homebrew skill's authoring text, the Solar fixture, and `plus` in the ADR 0005 bullet. No vintage step: no older save holds the key.
- Tests: one event per target with both types adjusted apart; an entry without `plus` serializes unchanged; the Slaying Bow gives one concentration save.
- Small regen (rows that read the Solar). If ready in time, share the regen of [177](177-build-one-damage-event-per-source.md).

## Resolution

Built. A `damage` effect takes `plus: [Damage]` (`DamageEffect`), one damage event per target, and the Solar's Slaying Bow uses it. Engine 0.1.94; no vintage step or epoch; stale rows regenerated. Report: [178 report](../assets/178-build-plus-on-damage-effects-and-the-slaying-bow-report.md).

Timing: wall 26m, active 26m, user 0s, wait 0s, blocked 0s | setup 26m | tools 53 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 153k | cost $1.30 sonnet-5-6 + $0.01 haiku-5-5
