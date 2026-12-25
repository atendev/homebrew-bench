---
id: 209
title: Build save immunity on stat block abilities
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build `immunity_after_success: true` on stat block abilities as decided in [161](161-save-immunity-after-a-success-on-monster-actions.md), "Tickets to add" item 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- No regen. This and [159](159-build-eyebite-entry.md) both change `check_immunity`: not in the same batch, and the second to merge keeps both exceptions.

## Resolution

Stat block abilities take `immunity_after_success: true` on one save (direct, area effect or attack `on_hit`). A success bars that creature from that monster's ability for the rest of the encounter, in the engine, the live refusal and the batch planner, behind the new `SaveImmunity` rules vintage step. No regen. Report: [209 report](../assets/209-build-save-immunity-on-stat-block-abilities-report.md).

Timing: wall 16m, active 15m, user 0s, wait 1m, blocked 0s | implement 13m, audit 3m (1 round) | tools 62 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 196k | cost $1.88 sonnet-5-6 + $0.02 haiku-5-5
