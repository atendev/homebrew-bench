---
id: 111
title: Build held and ally-only zones
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
