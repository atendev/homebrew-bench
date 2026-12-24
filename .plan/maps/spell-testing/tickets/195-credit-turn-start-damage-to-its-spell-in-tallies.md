---
id: 195
title: Credit turn-start damage to its spell in tallies
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Credit turn-start damage to the spell that caused it in tallies (`source_spell`). Only homebrew can reach this; no SRD entry deals turn-start damage.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [170 Build Bestow Curse entry](170-build-bestow-curse-entry.md) (report: ../assets/170-build-bestow-curse-entry-report.md).

## Resolution

A spell's turn-start damage and healing now tally to that spell (engine 0.1.105). The modifier stores the spell id that made it, and each firing marks the source's events with it, so `tally_casts` credits them like a zone's. No shipped entry deals turn-start damage, so no row moved and there is no epoch or vintage step. Report: [195 report](../assets/195-credit-turn-start-damage-to-its-spell-in-tallies-report.md).

Timing: wall 25m, active 25m, user 0s, wait 0s, blocked 0s | setup 25m | tools 49 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 159k | cost $1.20 sonnet-5-6 + $0.01 haiku-5-5
