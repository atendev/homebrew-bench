---
id: 284
title: A spell with action id command is taken as the summon order
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T13:50:00Z
---

## Question

A spell action with id `command` is taken as the built-in summon order when the caster holds `bonus_action` summons (`bench-core/src/engine/summoned.rs`), so the Command spell is never cast. Fix it. If the fix changes fight outcomes, it needs a rules vintage step and an epoch decision (ADR 0035, 0036) and counts as a regen ticket.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [259](259-build-the-command-and-compulsion-entries.md) (report: ../assets/259-build-the-command-and-compulsion-entries-report.md).
