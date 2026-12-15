---
id: 110
title: Build movable zones
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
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

Built. A zone's new `move: with_caster` key (JSON `move`) is allowed only on a placed zone (`target_point`); the loader refuses it on an aura. In batch, `move_zones` (batch.rs) runs at the start of the caster's turn before its action: for each movable zone it holds, from the caster's second turn of the spell on and only while the caster can move (`walk_speed` above 0 and `can_act`), `tactics::zone_repick` re-runs the cast's area pick (opponents by threat and the zone effect's expected damage up to the area's size-class count, then allies in melee with them unless the zone spares the caster's side), ties keeping current members. The engine's `zone::repick` applies it: a dropped member leaves under 080's leave rule and keeps any until-the-spell-ends condition, a newcomer joins and fires `enter` under the once-per-turn record, a kept member fires nothing, and a roster change logs one `zone_move` event. Live mode adds no command (`zone enter|leave` moves a zone). ADR 0025 "Movable zones", CONTEXT.md "Movable zone", and one bullet in `spell-intake.md` (the skill had no zone section). Not a regen ticket. 901 lib tests pass; council round 1 APPROVE (claude 8, gemini 8, gpt skipped); six minor problems declined (report: ../assets/110-build-movable-zones-report.md). PR 48.

Known limits: the re-pick picks each movable zone of one cast on its own, not once per cast (for the Celestial build); the pick is retaken per newcomer for a zone with both `move` and `pick`, so a newcomer downed mid-pass can let another opponent in (no shipped entry combines them); the batch planner values a zone cast at nothing until ticket 086, so no batch fight exercises `move_zones` and it is covered by engine and tactics tests only.

Timing: wall 18m, active 16m, user 0s, wait 1m, blocked 0s | implement 14m, audit 3m (1 round) | tools 112 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 141k | cost $3.61 sonnet-5-5 + $0.01 haiku-5-5
