---
id: 169
title: Build turn-start modifiers and the forced Dodge
type: task
mode: AFK
status: closed
blocked_by: [158, 168]
claimed: false
---

## Question

Build the `turn_start` modifier with `on_turn_start` and the `forced_dodge` effect, per 120's Resolution. Test turn-start spell damage against a `spell_damage` mark.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [120 Bestow Curse choice](120-bestow-curse-choice-of-curses.md), Resolution.
- No regen: edits no entry and leaves `POLICY_VERSION` and `RULES_EPOCH` alone. Check with `bench baseline status` and `bench baseline verify --sample N`; stop and ask if either shows a moved row.

## Resolution

Built per 120's Resolution in engine 0.1.100: the `turn_start` modifier with `on_turn_start`, and `forced_dodge`, with their checks, resolution and worth. Turn-start spell damage carries a `spell_damage` mark once a firing. No row moved, so no regen. A flyer with no walk speed keeps the Dodge benefit, and a skipped turn ends the Dodge. Turn-start damage is not credited to its spell in tallies; 170 should check whether it needs `source_spell`. Decision report: [../assets/169-build-turn-start-modifiers-and-the-forced-dodge-report.md](../assets/169-build-turn-start-modifiers-and-the-forced-dodge-report.md).

Timing: wall 39m, active 39m, user 0s, wait 0s, blocked 0s | setup 32m, audit 2m (2 rounds), fix 4m | tools 92 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 187k | cost $2.33 sonnet-5-6 + $0.02 haiku-5-5
