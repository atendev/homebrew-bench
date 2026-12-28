---
id: 112
title: Build Conjure Animals and Conjure Celestial
type: task
mode: AFK
blocked_by: [110, 111, 086]
---

## Question

Build the planner values and both entries from 096. Planner: movable zones are valued as placed zones (080: the cast pick, the net per-round trigger value over the buff horizon, times the chance concentration holds), with no value for the re-pick's upside (a known undervalue); Celestial's net counts healing on caught allies at the existing heal value; bump the policy version. Conjure Animals: a placed zone, Cube 30 (size class 4), `move: with_caster`, `on: [enter, end_turn]`, `spares: chosen`, Dex save, 3d10 Slashing on a failure, nothing on a success (`no_damage_on_success`), no `appear`; the caster's Advantage on Strength saves near the pack is an agent clause; the 10-ft ring around a Large pack is a little smaller than a 30-ft cube, so the pick slightly over-catches (known limit). Conjure Celestial: two zones in one entry on one shared roster (100), both placed, Cylinder radius 10 height 40 (size class 2), `move: with_caster`, `on: [appear, enter, end_turn]`; Searing Light: Dex save, 6d12 Radiant, half on a success, `spares: chosen`; Healing Light: Heal 4d12 plus the spellcasting modifier, `spares: opponents`; batch shines searing on opponents and healing on allies, never the reverse, and never moves the pillar only to heal (known limit); Bright Light is an agent clause. Upcast through entry-level `extra_dice`: Animals +1d10, Celestial +1d12 on both the heal and the damage; check that `extra_dice` reaches a Heal inside a zone and extend it if not. Hand checks: Animals across two caster turns (re-pick fires `enter` on a new member and not on a kept one, once per turn holds, and a re-pick that keeps every member fires nothing); Celestial's split (searing only on opponents, healing only on allies).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- 110 left one known limit: with `move` and `pick` together a newcomer can let another opponent in mid-pass (`zone::repick` takes `pick` per entering creature). Fold the once-per-pass fix into this build if Celestial combines them.

## After the engine overhaul

- Already works: `move`, `spares`, `no_damage_on_success`, shared rosters and `extra_dice` on a zone heal. The 110 `pick` plus `move` limit in the Notes does not apply here.
- The planner needs more than the Question says. `zone_plan` (`tactics/zone.rs`) sums damage and control but no healing, and counts allies in a placed zone's roster as harm even under `spares: chosen`. `top_zones` (`tactics/read.rs`) skips `spares: opponents`, and Celestial's shared roster must include allies for Healing Light.

## Resolution

<Filled in at close: the decision and the reason for it.>
