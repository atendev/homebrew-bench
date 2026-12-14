---
id: 097
title: Build behavior tables and Confusion
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
