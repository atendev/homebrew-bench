---
id: 121
title: "A corrupt fixture file panics instead of returning an error"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`bench-core/src/baseline.rs` (around line 225) calls `expect("embedded fixtures parse")`, so a corrupt fixture file panics. Return an error instead. `current_curve` in the same file has the same `expect`; check it too.

## Notes

Source: ticket 080 report.

## Resolution

<Filled in at close: the decision and the reason for it.>
