---
id: 087
title: Build the no-action modifier and Stinking Cloud
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: false
---

## Question

Build the timed-modifier target `actions` with change `none` (no action, bonus action or extra action; movement, Reactions and concentration unaffected), the Condition `while` key (modifiers that apply only when the condition lands and end with it), the planner constant 0.75 (a condition and its `while` modifiers take the largest factor, not the sum), and the Stinking Cloud entry (`start_turn`, Poisoned until the end of the current turn with `while: [actions none]`). The loader refuses `none` on any other target.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
