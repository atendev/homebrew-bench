---
id: 120
title: "Policy: threat nesting is unbounded when a combatant's own Action holds a control effect"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`threat_parts_fresh` (`bench-core/src/tactics/threat.rs`, around line 29) overflows the `u8` `threat_nesting` cell when a control effect (repeat damage, save count) sits in the caster's own `actions`, through the `ranked_opponents_keeping` -> `threat` path. 3 debuffs tests (the dread/repeat damage and save-count tests) overflow this way. Reproduce it, then bound the recursion.

## Notes

Same class as [113](113-rounds-left-recurses-without-a-nesting-guard.md), on a path its `rounds_left` guard misses. Source: ticket 119 report.

## Resolution

<Filled in at close: the decision and the reason for it.>
