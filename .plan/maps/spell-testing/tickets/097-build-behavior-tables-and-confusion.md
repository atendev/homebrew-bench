---
id: 097
title: Build behavior tables and Confusion
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the behavior table from 083: `ModifierTarget::BehaviorTable { die, rows: [{from, to, behavior}] }` with behaviors `nothing`, `move_away`, `attack_random` and `normal`, the new `bonus_actions` target beside the existing `reactions`, the turn-start table roll in `start_next_turn` (after recharge and death saves, one stream, ask-mode prompt), `digest.turn_behavior`, enforcement with refusal reasons, batch tactics that obey the rolled behavior, the planner factor 0.70 for Confusion, live-mode and spell-intake reference text, a Confusion entry in `data/spells/effects.json` written from SRD 5.2.1 (the bundled text is cut short), a CONTEXT.md term "Behavior table", an ADR 0005 consequence line and the turn-start draw rule in ADR 0007.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [083 Confusion random behavior](083-confusion-random-behavior.md) (decision and build notes in its Resolution). Its Build notes list the tests.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Spell baseline only; the monster curve does not move.

## Resolution

Built as 083 decided (engine 0.1.108, policy v19, no epoch or vintage bump). `behavior_table` and `bonus_actions` modifier targets, the turn-start roll, refusals, `digest.turn_behavior`, batch tactics at factor 0.70 and the `confusion` entry are in. The spell baseline was regenerated: Confusion's level 4 headline win lift is +0.018; its upcast rows are not measured (radius clause). Group-shape lift is exactly 0, not investigated. Decision report: [../assets/097-build-behavior-tables-and-confusion-report.md](../assets/097-build-behavior-tables-and-confusion-report.md). Council: APPROVE in round 3 (claude 9, single mode).

Timing: wall 1h23m, active 1h23m, user 0s, wait 0s, blocked 0s | implement 46m, audit 36m (3 rounds) | tools 99 (8 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 189k | cost $2.87 sonnet-5-6 + $0.03 haiku-5-5
