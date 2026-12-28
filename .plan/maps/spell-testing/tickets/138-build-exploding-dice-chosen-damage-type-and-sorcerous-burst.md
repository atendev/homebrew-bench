---
id: 138
title: Build exploding dice, chosen damage type and Sorcerous Burst
type: task
mode: AFK
blocked_by: []
---

## Question

Build 105's decision: `Damage.explode` (cap `spellcasting_modifier` or N), `Damage.type` widened to accept `{"choose": [types]}`, the chosen type taken through the existing `--choose` flag (or say why a `--damage-type` flag is needed), the planner's type pick and exact exploding mean, and the Sorcerous Burst entry.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [105 Sorcerous Burst exploding dice](105-sorcerous-burst-exploding-dice.md) (report: ../assets/105-sorcerous-burst-exploding-dice-report.md) (Surfaced: build ticket).
- Runs alone: a regen ticket, blocked by nothing open.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## After the engine overhaul

105 predates `choose_one` and `bench action --choose` (`bench/src/cli.rs`). Reuse `--choose` instead of adding `--damage-type`, or say why not. The `type: {choose}` union is still reasonable.

## Resolution

<Filled in at close: the decision and the reason for it.>
