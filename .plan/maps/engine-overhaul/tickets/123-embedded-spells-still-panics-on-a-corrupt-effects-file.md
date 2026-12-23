---
id: 123
title: "embedded_spells still panics on a corrupt effects file"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`bench-core/src/baseline.rs` calls `expect("the embedded effects file parses")` in `embedded_spells`, so a corrupt effects file panics. Return an error instead.

## Notes

Source: ticket 121 report.
