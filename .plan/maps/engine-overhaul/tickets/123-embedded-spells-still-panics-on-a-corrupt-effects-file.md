---
id: 123
title: "embedded_spells still panics on a corrupt effects file"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

`bench-core/src/baseline.rs` calls `expect("the embedded effects file parses")` in `embedded_spells`, so a corrupt effects file panics. Return an error instead.

## Notes

Source: ticket 121 report.

## Resolution

`embedded_spells` and `spell_panel::effects_hash` (same file, same `expect`) return `BatchError::Invalid` on a corrupt effects file. No number moved. Report: `assets/123-report.md`.

Timing: wall 11m, active 10m, user 0s, wait 20s, blocked 0s | setup 8m, audit 2m (1 round) | tools 29 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 140k | cost $0.77 sonnet-5-6 + $0.01 haiku-5-5
