---
id: 110
title: Build movable zones
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `move: with_caster` key from 096: allowed only on a placed zone (`target_point`), refused on an aura. In batch, from the caster's second turn of the spell on, at the start of the caster's turn and before its action, if the caster can move (082's check: `walk_speed` above 0 and `can_act`), the cast's area pick runs again. Ties keep current members. A member the new pick drops leaves the roster under 080's leave rule, keeping any condition that lasts until the spell ends. A newly picked creature joins and fires `enter`, subject to the once-per-turn record, so a kept member never fires `enter` again. Add the loader checks, the schema, an ADR 0025 section, the CONTEXT.md term "movable zone", and the intake skill's zone section. Live mode adds no command: the DM moves the zone with the existing `zone enter|leave`.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- No shipped entry uses it, so this is not a regen ticket.
- Ticket 090 should reuse `move` for Moonbeam's action-gated move rather than build a second mechanism.
- Write your own ADR 0025 subsection and CONTEXT.md entries so this merges cleanly beside 111.

## Resolution

<Filled in at close: the decision and the reason for it.>
