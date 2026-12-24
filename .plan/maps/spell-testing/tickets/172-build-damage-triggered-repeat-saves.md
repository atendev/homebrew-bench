---
id: 172
title: Build damage-triggered repeat saves
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build `until_save` with `on_damage: "normal" | "advantage"` and `turn_end: false` as 122 decided: the keys, the damage hook after the concentration save, the damage-first ordering for a save that lands an `on_damage` group, the load refusals, the `DamageRepeatSaves` vintage step and the schema, plus the Hideous Laughter entry on both conditions with its damage-save clause removed.

## Notes

- Skills: `tdd`.
- Source: [122 Hideous Laughter damage-triggered repeat save](122-hideous-laughter-damage-triggered-repeat-save.md) (report: ../assets/122-hideous-laughter-damage-triggered-repeat-save-report.md; shape under its Resolution).
- Trigger: each `apply_damage` above 0, temporary Hit Points included, any source; a bearer that is down or dropping rolls nothing. Each group with `on_damage` rolls once per trigger, read from the live instances. `advantage` is one source named "damage".
- Refusals: `turn_end: false` without `on_damage`; `on_damage` with `ends_on_damage`; mixed `on_damage` or `turn_end` within one group; `on_damage` with `repeat_damage` or `save_count`.
- Tests: a success on damage ends both conditions; Advantage is applied and cancels with Disadvantage; temporary Hit Points trigger it; a downed bearer rolls nothing; of two groups only the `on_damage` one rolls; a second hit after a success rolls nothing; another ability's `repeat_damage` triggers it; a save's own damage does not; an older vintage ignores it; each refusal.
- Records: an ADR 0005 bullet and a wider **Repeat save** in `CONTEXT.md`; no new ADR. No epoch bump, no planner discount (ticket 160).
- Regen: expected to stale only Hideous Laughter's own lift rows. If `bench baseline status` names others, stop and ask.

## Resolution

Built as 122 decided (engine 0.1.92): `until_save` takes `on_damage` and `turn_end`, rolled by a new damage hook from the `DamageRepeatSaves` vintage, and Hideous Laughter uses it with Advantage. Only its 9 spell-lift rows went stale and were regenerated; its level 1 win lift fell from 0.095 to 0.013. Report: [172 report](../assets/172-build-damage-triggered-repeat-saves-report.md).

Timing: wall 21m, active 21m, user 0s, wait 0s, blocked 0s | implement 19m, audit 1m (2 rounds) | tools 39 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 179k | cost $1.47 sonnet-5-6 + $0.02 haiku-5-5
