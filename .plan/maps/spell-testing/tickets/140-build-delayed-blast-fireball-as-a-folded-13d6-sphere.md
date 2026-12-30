---
id: 140
title: Build Delayed Blast Fireball as a folded 13d6 sphere
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T10:31:45Z
---

## Question

Build 107's decision: add `delayed-blast-fireball` as one 20-foot sphere with 13d6 fire, `concentration: true`, its agent clauses, the new tests, the ADR 0005 "Folded mechanics" section and the intake fold rule in the homebrew-bench skill.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [107 Delayed Blast Fireball growth](107-delayed-blast-fireball-growth.md) (report: ../assets/107-delayed-blast-fireball-growth-report.md) (Build).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Answer

Built as 107 decided: a level-7 concentration sphere, 13d6 fire, with the ADR 0005 section and intake rule (engine 0.1.128). The empty hold moved one planner read, so on the user's choice a concentration spell that is only an area damage blast is free to replace. Three new lift rows; level with Fire Storm and Finger of Death. Report: [140 report](../assets/140-build-delayed-blast-fireball-as-a-folded-13d6-sphere-report.md).
