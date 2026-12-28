---
id: 114
title: Build Conjure Minor Elementals
type: task
mode: AFK
blocked_by: []
---

## Question

Build the Conjure Minor Elementals entry from 096. It is not a zone: it is a damage rider, built by 133. Every hit of any attack the caster makes deals an extra 2d8 when the target is inside a `within: <Area>` gate (Emanation 15) that reads 080's aura member reading around the caster. The entry holds no zone, which avoids a zone with an empty `on` (the loader refuses one). Fixed Acid, the least resisted of its four types (21 of 341), with the per-attack choice as an agent clause; Difficult Terrain for enemies is an agent clause. Add the `within` gate to 133's rider; none exists. Requirements on the rider: it applies to every hit, a critical hit doubles its dice, upcast `extra_dice` (+1d8) reaches it, and it accepts the `within` gate. Planner: write a bearer-rider valuation (none exists) and count the expected caster hits on aura members. Hand check: the rider doubles on a crit and takes upcast dice. Rejected: a `source_hit` zone moment and an empty-`on` aura.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Blocked by [133 Build on-hit damage riders](133-build-on-hit-damage-riders.md) (from 125): it builds the `from: bearer` rider; this ticket adds its own `within` gate.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## After the engine overhaul

- Ticket 133, not 079, built the rider. Crit doubling and `extra_dice` work.
- The planner matches only `RiderFrom::Source` (`tactics/value.rs`), so it does not value bearer riders at all.
- No `within` gate exists. `engine::zone::aura_reading` takes a whole zone and needs adapting.

## Resolution

<Filled in at close: the decision and the reason for it.>
