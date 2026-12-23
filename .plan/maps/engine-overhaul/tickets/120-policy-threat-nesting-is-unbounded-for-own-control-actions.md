---
id: 120
title: "Policy: threat nesting is unbounded when a combatant's own Action holds a control effect"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

`threat_parts_fresh` (`bench-core/src/tactics/threat.rs`, around line 29) overflows the `u8` `threat_nesting` cell when a control effect (repeat damage, save count) sits in the caster's own `actions`, through the `ranked_opponents_keeping` -> `threat` path. 3 debuffs tests (the dread/repeat damage and save-count tests) overflow this way. Reproduce it, then bound the recursion.

## Notes

Same class as [113](113-rounds-left-recurses-without-a-nesting-guard.md), on a path its `rounds_left` guard misses. Source: ticket 119 report.

## Resolution

`threat_parts` writes zero into its cache slot before computing a value. A `threat` read that loops back to the same combatant at the shared top slot now reads zero instead of recursing. The loop was `threat` -> save value -> `concentration_keep` -> `ranked_opponents` -> `threat`, so only concentration-tied effects still hit it after ticket 113. Only computations that crashed before can read the zero, so outcomes do not move: no `RULES_EPOCH` bump, no regen, canary clean. Report: `assets/120-report.md`.

Timing: wall 16m, active 16m, user 0s, wait 0s, blocked 0s | setup 10m, implement 2m, audit 1m (2 rounds), fix 1m | tools 30 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 132k | cost $0.92 sonnet-5-6 + $0.01 haiku-5-5
