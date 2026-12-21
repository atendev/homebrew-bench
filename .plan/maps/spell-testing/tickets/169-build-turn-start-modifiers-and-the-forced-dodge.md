---
id: 169
title: Build turn-start modifiers and the forced Dodge
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
