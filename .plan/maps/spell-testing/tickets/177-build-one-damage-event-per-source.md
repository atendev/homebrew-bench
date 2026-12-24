---
id: 177
title: Build one damage event per source
type: task
mode: AFK
status: closed
blocked_by: [172]
claimed: false
---

## Question

Sum one `damage` or `repeat_damage` list on one target into one `apply_damage`, and cap the concentration DC at 30 in engine and planner.

## Notes

- Source: [174 One damage event per source](174-one-damage-event-per-source.md) (report: ../assets/174-one-damage-event-per-source-report.md); the rules are under its Resolution.
- Scope: `deal_damage_list`, the DC clamp in both places, a new rules vintage step `DamageEvents` after `DamageRepeatSaves`, `RULES_EPOCH` and `POLICY_VERSION` bumps, a **Damage event** term in `CONTEXT.md` and an ADR 0005 bullet. No new ADR. Sibling effects stay separate.
- Tests: a two-type save gives one concentration save at the summed DC; it drops a character with no death save failure; the total kills by massive damage where neither type does; a down target takes one failure; an `on_damage` group rolls once; one of two entries filtered by `if_target` still lands once; an area save gives one event per target; two-type `repeat_damage` gives one event; Magic Missile still gives three; the DC stops at 30 in engine and planner; an older vintage keeps the old behaviour, cap included.
- **The full regen needs the user's say-so**. Share it with [173](173-switch-the-dominate-spells-to-damage-triggered-saves.md) and [175](175-build-the-hold-chance-and-condition-overlap.md).

## Resolution

Built. From the `DamageEvents` rules vintage on, one `damage` or `repeat_damage` list on one target is one `apply_damage`; the concentration DC stops at 30 in the engine (same vintage) and the planner (policy v19). `RULES_EPOCH` 4. The shared full regen is left to the master; 4 tests fail until then. Report: [177 report](../assets/177-build-one-damage-event-per-source-report.md).

Timing: wall 35m, active 35m, user 0s, wait 0s, blocked 0s | research 30m, audit 2m (2 rounds), fix 2m | tools 45 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 141k | cost $1.14 sonnet-5-6 + $0.02 haiku-5-5
