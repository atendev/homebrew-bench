---
id: 170
title: Build Bestow Curse entry
type: task
mode: AFK
status: closed
blocked_by: [158, 169]
claimed: false
---

## Question

Add the Bestow Curse entry with all nine options per 120's Resolution, and take `bestow-curse` out of the absence test in `bench-core/src/spell/tests.rs`.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [120 Bestow Curse choice](120-bestow-curse-choice-of-curses.md), Resolution.
- Regen ticket: regenerate only the Bestow Curse rows. Never run beside another regen ticket.
- From [169](169-build-turn-start-modifiers-and-the-forced-dodge.md): check whether turn-start damage needs `source_spell` for tallies.

## Resolution

Added in engine 0.1.103: the `bestow-curse` entry with all nine curses per 120, and only its rows regenerated. Turn-start damage needs no `source_spell` for this entry, since its turn-start list holds only a save and a forced Dodge. The level 3 row measures a win lift of about zero (31 casts); upcast rows are not measured. Report: [170 report](../assets/170-build-bestow-curse-entry-report.md).

Timing: wall 28m, active 28m, user 0s, wait 0s, blocked 0s | setup 27m, audit 1m (3 rounds) | tools 55 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 140k | cost $1.12 sonnet-5-6 + $0.02 haiku-5-5
