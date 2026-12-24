---
id: 143
title: Build action and area repeats
type: task
mode: AFK
status: closed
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

Built as 090 decided (engine 0.1.91). `repeat` is `"bonus_action"` or `"action"`, may repeat an `area`, and an action repeat is an action plan whose gain is netted against the best slot-free action. `call-lightning` is new and Sunbeam repeats as an action. Policy version, `RULES_EPOCH` and rules vintage are unchanged; curve, panel and spell tables were regenerated for stale rows. Audit: single mode, claude APPROVE 8 in round 2. Report: [../assets/143-build-action-and-area-repeats-report.md](../assets/143-build-action-and-area-repeats-report.md).

Timing: wall 1h38m, active 1h38m, user 0s, wait 0s, blocked 0s | setup 7m, audit 44s (1 round), fix 1h30m | tools 65 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 191k | cost $1.83 sonnet-5-6 + $0.02 haiku-5-5
