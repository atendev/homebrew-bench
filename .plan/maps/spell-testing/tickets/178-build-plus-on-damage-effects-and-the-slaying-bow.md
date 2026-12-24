---
id: 178
title: Build `plus` on damage effects and use it for the Slaying Bow
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
