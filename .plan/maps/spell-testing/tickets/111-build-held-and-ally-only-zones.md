---
id: 111
title: Build held and ally-only zones
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the `hold: N` key and the `spares: opponents` value from 096. A held zone's moments do nothing while at least N living creatures carry a condition this zone applied, wherever they are, including one force-moved off the roster. A creature stops counting when that condition ends, when it dies, or when the zone ends with concentration. Same-turn order: a Restrained creature's repeat save resolves first and counts as the spell affecting it that turn under 080's once-per-turn record, so a creature that breaks free is not saved again by the zone's `start_turn` that turn; the hold reopens for the other members from then on. `spares: opponents` makes the zone affect only the caster's side; a zone has at most one `spares` value. Loader checks: refuse `hold` below 1, on an aura, and on a zone whose effect cannot apply a condition; refuse `spares: opponents` on a zone whose effect holds nothing for an ally (a Heal, temporary HP or a beneficial modifier). Add the schema, an ADR 0025 section, the CONTEXT.md term "held zone", and the intake skill section.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- No shipped entry uses it, so this is not a regen ticket.
- Write your own ADR 0025 subsection and CONTEXT.md entries so this merges cleanly beside 110.

## Resolution

Built. `hold: N` and `spares: opponents` are in the zone schema. Held zones tag each condition they apply with the zone id (`ConditionInstance.zone`); a held zone's moments do nothing and log `zone_hold` while at least N living creatures carry a tagged condition, wherever they are. A tag stops counting on condition end, death, or zone end (`end_zone` clears the tags). A repeat save for a tagged condition writes the once-per-turn record, pass or fail, but only for a held zone, so a breaker-free creature is not saved again by `start_turn` and the hold reopens for the others. A held creature that fails its save logs `zone_hold`, not `zone_skip`. `spares: opponents` filters placed zones to the caster's side at cast, repick and the `zone` command; an ally-only aura reads the bearer's engaged allies (never the bearer), capped by the area, no fill. The loader refuses `hold` below 1, on an aura, and on an effect that applies no condition, and `spares: opponents` on an effect that holds nothing for an ally (`holds_for_ally`: heal, temp HP, beneficial modifier; `none` counts only on extra_action and see_invisible, `set` only on armor_class). The ally planner is a later ticket: `zone_repick` keeps the roster for an ally-only zone. ADR 0025 "Held zones and ally-only zones", CONTEXT.md "Held zone" and "Ally-only zone", and one intake bullet written. No shipped entry uses it: not a regen ticket. 917 bench-core tests pass. Audit: council round 2, claude APPROVE 8 (gemini seat hung and was cancelled). Report: ../assets/111-build-held-and-ally-only-zones-report.md.

Timing: wall 22m, active 20m, user 0s, wait 2m, blocked 0s | setup 6m, implement 4m, audit 10m (2 rounds) | tools 112 (13 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 156k | cost $3.24 sonnet-5-5 + $0.03 haiku-5-5
