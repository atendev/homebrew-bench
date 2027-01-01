---
id: 145
title: "Skill: spell-granted actions at intake"
type: task
mode: AFK
blocked_by: [143, 144]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T13:29:37Z
---

## Question

Write the homebrew-bench skill text for spell-granted actions: the `move` values (the `repeat` values and area repeats are already written), `moved_into`, the out-of-scope list and the intake flags from 090's Resolution. Extend 089's `references/spell-zones.md`, including its rows that call granted actions "not modeled".

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [090 Actions a spell grants while it lasts](090-actions-a-spell-grants-while-it-lasts.md) (report: ../assets/090-actions-a-spell-grants-while-it-lasts-report.md) (Build 3).
- Docs only. No engine change, no regen.

## After the engine overhaul

`references/spell-summons.md` already documents both `repeat` values and area repeats. Left: the `move` values, `moved_into`, the out-of-scope list, the intake flags and the `spell-zones.md` rows that call granted actions "not modeled".

## Answer

The homebrew-bench skill now covers spell-granted actions. `references/spell-zones.md` has a section on moving a placed zone (the `move` values and `moved_into`) with its intake flags, and no longer calls a granted move "not modeled". `references/spell-summons.md` lists the grants that are not modeled and what to write for each. Intake, live mode and the two batch references have short matching lines, including `bench zone move`.

Two points differ from a plain copy of 090. A cast that only readies an attack (Flame Blade, Produce Flame) is an agent clause, as 090 left it out. A Dash granted as a Bonus Action (Expeditious Retreat) is an agent clause, because the engine's extra action covers only one attack and Disengage.

Docs only: no engine change and no regen. Report: [145 report](../assets/145-skill-spell-granted-actions-at-intake-report.md).
