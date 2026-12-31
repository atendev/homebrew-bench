---
id: 247
title: Credit repeat-save damage to its spell
type: task
mode: AFK
blocked_by: [142]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T21:46:31Z
---

## Question

`damage_per_cast` leaves out repeat-save damage (Weird, Phantasmal Killer). Credit it to its spell, and get those rows regenerated, for example with a feature epoch bump. Treat as a regen ticket; never run beside another one.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [142](142-build-weird-and-phantasmal-killer-entries.md) (report: ../assets/142-build-weird-and-phantasmal-killer-entries-report.md).

## Answer

A batch tally now credits repeat-save damage to the spell that left it. `RepeatDamage` records the spell id, and each tick's events carry it. Fight outcomes are unchanged.

The 7 Phantasmal Killer and Weird rows were regenerated. A new `repeat_damage` feature epoch staled only those; bumping `repeat_saves` would have staled every row with a repeat save. Only `damage_per_cast` and the fingerprints changed. `baseline verify --sample 40` matched all 120 rows.

Report: [../assets/247-credit-repeat-save-damage-to-its-spell-report.md](../assets/247-credit-repeat-save-damage-to-its-spell-report.md).
