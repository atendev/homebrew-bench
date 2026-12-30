---
id: 148
title: Build Flesh to Stone entry
type: task
mode: AFK
blocked_by: [147]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T16:45:24Z
---

## Question

Add the Flesh to Stone entry from 116's Resolution (level 6, concentration, Con save, `save_count` 3 successes and 3 failures, Restrained then Petrified, construct exclusion, two agent clauses). Take `flesh-to-stone` out of the absence pin at `bench-core/src/spell.rs:1093` and update that test. Regenerate the spell baseline once.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [116 Flesh to Stone three-save count](116-flesh-to-stone-save-count.md) (report: ../assets/116-flesh-to-stone-save-count-report.md) (Build 2).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Answer

Built. The `flesh-to-stone` entry is in `data/spells/effects.json` as 116 describes it, and it is out of the absence pin in `bench-core/src/spell/tests.rs`. A new test there asserts the `save_count` shape. The engine is 0.1.133. The spell baseline regen ran the Flesh to Stone row and reused the other 527, so no existing row changed. Report: [../assets/148-build-flesh-to-stone-entry-report.md](../assets/148-build-flesh-to-stone-entry-report.md).
