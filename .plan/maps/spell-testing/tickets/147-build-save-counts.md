---
id: 147
title: Build save counts
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build 116's `saving_throw.save_count { successes, failures, conditions }`: loader rules (the one-group rule shared with 141 as one function), engine tally on group instances, the `save_count` event and tally strings in live mode, the planner DP over (s, f) states, an ADR 0005 subsection and a CONTEXT term **Save count**. No entries and no regen. Follow 116's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [116 Flesh to Stone three-save count](116-flesh-to-stone-save-count.md) (report: ../assets/116-flesh-to-stone-save-count-report.md) (Build 1).
- Blocked by 141 because both edit `grouped_repeat_saves` and the one-group loader rule.

## Resolution

Built as 116's Resolution describes: `saving_throw.save_count` with loader rules, the engine tally (`EncounterState.save_tallies`), the `save_count` event and tally strings, the planner walk over (successes, failures), an ADR 0005 subsection and the CONTEXT term **Save count**. No entries, no regen; planner policy stays v18. Council approved in round 3 (claude 9, gemini 9, gpt skipped). Report: [../assets/147-build-save-counts-report.md](../assets/147-build-save-counts-report.md).

Timing: wall 43m, active 36m, user 0s, wait 45s, blocked 0s | setup 30s, implement 8m, audit 19m (3 rounds), fix 8m | tools 118 (13 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 159k | cost $4.26 sonnet-5-5 + $1.24 opus-5-5
