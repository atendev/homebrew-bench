---
id: 237
title: Let a new concentration spell replace one that holds no condition
type: task
mode: AFK
blocked_by: [140]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T13:29:37Z
---

## Question

The planner refuses a new concentration spell while an opponent has any condition this caster put on it, including one concentration does not hold (Blinded from Sunburst). Count only conditions that concentration holds. 140 fixed only the case where the held spell is an area damage blast.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [140 report](../assets/140-build-delayed-blast-fireball-as-a-folded-13d6-sphere-report.md).
- Changes outcomes: needs a rules vintage step and an epoch decision (ADR 0035, 0036). Treat as a regen ticket; never run beside another one.
