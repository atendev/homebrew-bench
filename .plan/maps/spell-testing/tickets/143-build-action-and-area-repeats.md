---
id: 143
title: Build action and area repeats
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build 090's action and area repeats: the `repeat: "bonus_action" | "action"` values and the migration of the four `repeat: true` entries and `engine/tests/repeat.rs`, area repeats (an `area` effect repeated with a fresh pick each time), the action-plan `repeat_plan`, the netted `repeat_gain`, the live `repeat` command with an area, a new `call-lightning` entry, and Sunbeam moved to `repeat: "action"` with its agent clause dropped. Amends ADR 0030 and CONTEXT Repeat grant. Follow 090's Resolution for the loader refusals, arming and planning rules.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [090 Actions a spell grants while it lasts](090-actions-a-spell-grants-while-it-lasts.md) (report: ../assets/090-actions-a-spell-grants-while-it-lasts-report.md) (Build 1).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Re-blocks [128 Build Vampiric Touch lifesteal](128-build-vampiric-touch-lifesteal.md), which uses `repeat: "action"`.

## Resolution

<Filled in at close: the decision and the reason for it.>
