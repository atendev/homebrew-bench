---
id: 208
title: Build Death Ward
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Build the `death_ward` modifier and the Death Ward entry as decided in [157 Death Ward](157-death-ward.md): the engine check, load rules, batch price and pricing against a warded creature.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of 157 (report: ../assets/157-death-ward-report.md).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

**Death Ward is a `death_ward` timed modifier, built as ticket 157 decided.** The engine spends it on the next drop to 0 or instant kill, the planner prices it and prices kills against a warded creature, and the `death-ward` entry has no clauses left. The standard healer blocks (levels 7 to 20) and the baseline tables were regenerated. No epoch or version bump; `baseline verify --sample 40` passed. The row measures no clear lift (-0.012, interval -0.040 to 0.017).

Report: [208 report](../assets/208-build-death-ward-report.md).

Timing: wall 1h09m, active 1h06m, user 0s, wait 2m, blocked 0s | setup 13m, implement 49m, audit 5m (5 rounds) | tools 121 (7 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 195k | cost $3.20 sonnet-5-6 + $0.02 haiku-5-5
