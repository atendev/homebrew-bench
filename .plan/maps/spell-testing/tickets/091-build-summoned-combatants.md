---
id: 091
title: Build summoned combatants
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build creature summons from 081: a `summon` effect with an inline stat block template (numbers may name the cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus; the loader refuses any other reference or non-integer result), the 10-combatant cap checked at the largest input values, initiative slot directly after the summoner, `command: free | bonus_action`, the vanishing terminal state, the win check, no casualties, RNG order, live and batch control, per-cast diagnostic credit, CONTEXT.md terms and the ADR "Summoned combatants" at the next free number. Engine and live.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Baselines move only in version fields. No baseline regen.

## Resolution

Built. A `summon` effect holds an inline stat block template whose numbers may name cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus (`bench-core/src/summon.rs`); the loader refuses any other reference, a non-integer result, a count that can pass 10 at the largest inputs, a template under 1 HP, and a summon inside a `delayed` effect. A summon joins the summoner's side right after it in initiative with no roll and no RNG draw, `command: free | bonus_action` as 081 decided, and takes the terminal `Vanished` state (never Dead) at 0 HP, on concentration loss, or when its summoner dies, falls to death saves or is removed. An uncommanded `bonus_action` summon may only Dodge (not Disengage or Escape); any summon may still take a reaction. A side with only summons left loses, summons are never casualties, their damage credits the cast that made them, and live gives party summons to the user and monster summons to the agent. ADR 0026, CONTEXT terms and CHANGELOG written. The engine stays 0.1.78: no shipped entry uses `summon`, so no baseline moves. A no-summon fight draws RNG exactly as before (pinned test). Council: APPROVE at round 3 (claude 8, gemini 9, gpt skipped). Known limits: batch never plays `command` (ticket 092), and a non-concentration spell's own duration is not tracked (ADR 0026). Decision report: [../assets/091-build-summoned-combatants-report.md](../assets/091-build-summoned-combatants-report.md).

Timing: wall 15h07m, active 58m, user 0s, wait 13m, blocked 0s | setup 36s, implement 47m, audit 21m (3 rounds), record 2m | tools 284 (84 subagent) | limits 0, compactions 0, handoffs 3 | ctx peak 155k | cost $8.26 sonnet-5-5 + $0.04 haiku-5-5
