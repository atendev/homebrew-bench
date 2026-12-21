---
id: 087
title: Build the no-action modifier and Stinking Cloud
type: task
mode: AFK
status: closed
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

Built as ticket 080 chose (ADR 0034, engine 0.1.87): the `actions: none` timed modifier, the condition's `while` key, the 0.75 planner value and the `stinking-cloud` entry. The council approved at round 3 (claude 8, gemini 8). Decision report: [../assets/087-build-the-no-action-modifier-and-stinking-cloud-report.md](../assets/087-build-the-no-action-modifier-and-stinking-cloud-report.md).

Timing: wall 53m, active 41m, user 8m, wait 2m, blocked 0s | implement 37m, audit 8m (3 rounds), fix 6m | tools 143 (12 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 154k | cost $5.17 sonnet-5-5 + $0.79 opus-5-5
