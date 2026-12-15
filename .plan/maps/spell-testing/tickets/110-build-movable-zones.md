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

## Handoff

Branch t3/movable-zones-auto-mode, last build commit 4f76a1e. Audit round so far: 0 (no council run yet). Tag wfm-spell-testing-110-1797223462.

Done (4 commits, 868 lib tests pass):
- effect.rs: ZoneMove enum, ZoneEffect.move_ (JSON key "move"), loader refuses it off a placed zone; spell.rs test.
- engine/zone.rs: movable() (source_turn >= 2, walk_speed > 0, can_act) and repick() (drop = zone_leave, keeps held conditions; join = zone_enter + fire Enter under once-per-turn; one zone_move line on change); pub wrappers movable_zones, repick_zone in engine.rs.
- tactics.rs: zone_repick() (area_plan's pick, ties keep current members via ranked_opponents_keeping); batch.rs: move_zones() at start of take_turn.
- Tests in engine/tests/zones.rs. Docs: ADR 0025 "Movable zones" section, CONTEXT.md "Movable zone", spell-intake.md bullet (the skill had no zone section, so one bullet added).

Left, in order:
1. Optional: add a batch.rs test for move_zones; run nice -n 19 cargo clippy -p bench-core and cargo fmt --check (match repo style).
2. Council audit (council-audit skill), up to 5 rounds, judge against the ticket Question and map Notes.
3. Write decision report to .plan/maps/spell-testing/assets/110-build-movable-zones-report.md (no unslop), commit.
4. Push branch (no force), open PR against wayfinder/spell-testing-master. No CI.
5. Run Timing close (wf-time.py close --slug spell-testing --ticket 110 ...), fill ## Resolution, delete this Handoff section, commit, return DONE with Decisions line and Surfaced.

Decisions to record: pick lives in tactics (engine has no threat); re-pick per zone, not per cast (known limit); zone_move log kind; no mid-turn move.
Files to read first: bench-core/src/engine/zone.rs (movable, repick), bench-core/src/tactics.rs (zone_repick), bench-core/src/batch.rs (move_zones).
