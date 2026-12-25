---
id: 207
title: Check summon effects written in a monster stat block
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

A `summon` effect written directly in a monster's stat block gets none of the `Summon::check` rules, because only the spell loader calls `check_summons` (read from the code, not run). Make the stat block loader apply them, or refuse such an effect.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [203 Refuse or ask assumptions for unmodeled abilities in a summon template](203-refuse-or-ask-assumptions-for-unmodeled-summon-template-abilities.md) (report: ../assets/203-refuse-or-ask-assumptions-for-unmodeled-summon-template-abilities-report.md), "Surfaced".

## Resolution

The stat block loader applies the summon rules to a `summon` written in any ability, at any depth, and refuses a `{calc}` formula there, since no cast gives it numbers. Applying beats refusing because the engine and batch already play a direct monster summon. Engine 0.1.110, no epoch or vintage bump, no stale rows. Report: [207 report](../assets/207-check-summon-effects-written-in-a-monster-stat-block-report.md).

Timing: wall 14m, active 13m, user 0s, wait 1m, blocked 0s | implement 12m, audit 1m (1 round) | tools 44 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 136k | cost $0.95 sonnet-5-6 + $0.01 haiku-5-5
