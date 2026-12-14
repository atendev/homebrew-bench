---
id: 100
title: Build caster-turn zone moments
type: task
mode: AFK
status: open
blocked_by: [084]
claimed: false
---

## Question

Build the caster-turn zone pieces from 082: the moments `source_start_turn` and `source_end_turn` (fire on the zone caster's turn), `turns: [N...]` (the caster's Nth turn of the spell, cast turn is 1), `pick: N` (at most N members, opponents only), one shared roster per cast for several zones in one entry, the `break_concentration` effect (allowed in `on_failure` and in zones, through the existing concentration-end path), loader checks and schema.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Not a regen ticket: no shipped entry uses it yet.

## Resolution

<Filled in at close: the decision and the reason for it.>
