---
id: 111
title: Build held and ally-only zones
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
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

## Handoff

Branch `t3/build-held-ally-only-zones`. Audit round so far: 0 (no council yet). Tag `wfm-spell-testing-111-1797223462`. Read files in small ranges.

**Done (committed):** `hold: Option<u32>` and `ZoneSpares::Opponents` in effect.rs; loader checks (`check_zones`), helpers `Effect::applies_condition` and `holds_for_ally`; loader tests in spell.rs pass; `spares_side()` helper in zone.rs used at register, repick and `command`.

**Done (uncommitted, in the wip commit):** `ConditionInstance.zone: Option<String>` (all literals patched with `zone: None`); zone.rs `holders()`, hold check in `fire_picked` (event kind `zone_hold`, message contains "holds N creature"), tagging of conditions a held zone applies, `note_repeat_save()`, `end_zone` clears tags. Engine tests appended at the end of `bench-core/src/engine/tests/zones.rs` (grip/mending tests) are written but NOT yet run.

**Left, in order:**
1. engine.rs `process_repeat_saves` (~line 2993) and `grouped_repeat_saves`: after a repeat save rolls for a condition with `zone: Some(id)`, call `zone::note_repeat_save(state, creature, &ids)` (success or fail). Only held zones write the record.
2. zone.rs `read_aura` (~line 38): for `spares: Opponents`, members are the bearer's engaged allies (not the bearer), no opponents, no fill. Test `an_ally_only_aura_reads...`.
3. tactics.rs `zone_repick` (~2308): for `Opponents`, return the current active members (planner for ally zones belongs to ticket 3, note as known limit).
4. Run `nice -n 19 cargo test -p bench-core --lib` (about 910 tests) and fix failures; also run `bench` crate tests if quick.
5. Docs: ADR 0025 subsection "Held zones and ally-only zones" (own subsection, after "Movable zones"), CONTEXT.md entries "Held zone" and "Ally-only zone" (own entries, near "Movable zone" line 282), one bullet in `.agents/skills/homebrew-bench/references/spell-intake.md` (line 24 area). Note: a repeat save writes the once-per-turn record only for a held zone; ally-only aura reads engaged allies; the planner for ally zones is ticket 3.
6. Council audit (`council-audit`), up to five rounds. Decision report to `.plan/maps/spell-testing/assets/111-build-held-and-ally-only-zones-report.md`, commit. Push branch (no force), open PR against `wayfinder/spell-testing-master`, link it. No CI.
7. Run the Timing close, fill the ticket Resolution (status closed, claimed false), delete this section, commit, return DONE. Leave map.md alone.

Files to read first: `bench-core/src/engine/zone.rs` (fire_picked, holders), `bench-core/src/engine.rs` 2993-3070, `bench-core/src/engine/tests/zones.rs` tail.
