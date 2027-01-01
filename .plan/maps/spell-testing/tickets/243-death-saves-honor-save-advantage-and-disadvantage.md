---
id: 243
title: Death saves honor save advantage and disadvantage
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2027-01-01T09:58:37Z
---

## Question

Death saves should honor advantage and disadvantage from save modifiers (Foresight, Holy Aura). Changes outcomes: needs a rules vintage step and an epoch decision (ADR 0035, 0036). Treat as a regen ticket; never run beside another one.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [129](129-foresight-reuses-attacks-against.md) (report: ../assets/129-foresight-reuses-attacks-against-report.md).

## Answer

A death save now rolls with Advantage or Disadvantage from modifiers and lighting traits that reach every saving throw (engine 0.1.152, vintage `DeathSaveModifiers`). It has its own feature epoch, `death_save_modifiers`, so only the foresight and holy-aura spell rows re-ran. Foresight's engine clause about death saves is gone.

Excluded: Holy Aura still does not reach a death save, because its entry bears on the caster only and ends when the caster drops. Beacon of Hope's Advantage on death saves stays an agent clause.

Decisions and audit: [report](../assets/243-death-saves-honor-save-advantage-and-disadvantage-report.md).
