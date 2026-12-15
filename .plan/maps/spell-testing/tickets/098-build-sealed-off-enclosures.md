---
id: 098
title: Build sealed-off enclosures
type: task
mode: AFK
status: open
blocked_by: [084, 091]
claimed: true
---

## Question

Build the `seal` effect from 082: `size_max` with its seal-reach predicate (used by engine and planner), the shared "is this across a seal?" predicate on every targeting, area, zone, aura, delayed-effect and reaction path, clearing engagement and dropping zone membership, release placement (near, engaged with nobody), ending with the spell, the win-by-seal and draw results (`won_by_seal`), live refusals, loader checks, schema, CONTEXT.md terms (sealed off) and the ADR "Barrier and terrain spells without geometry" at the next free number.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Blocked by 084 (zones) and 091 (summons) because the seal drops zone membership and gates zone triggers, leaves summons out of the win check and lets the summon command cross.
- Engine version bump. No shipped entry, so no baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-sealed-off-enclosures-2` (from `t3/build-sealed-off-enclosures` at bffe582), SHA after this commit (see `git log -1`). Thread 2 ended at ~105k context; audit round 0 (no council run yet). Master note: ADR number is 0029 (086 takes 0028), engine version 0.1.82; the master reconciles at merge.

Done (committed, 9 tests pass in `engine/tests/seal.rs`):
- `bench-core/src/engine/seal.rs`: `across(state,a,b)`, `is_sealed`, `refusal(state,actor,other)` -> "X is sealed off by Y's <spell>; nothing crosses the seal", `refuse_any(state,actor,&[ids])`, `resolve` (size_max skip with `seal_skip`, one instance per cast via `Seal.origin.cast`, cuts engagement with outsiders after the whole target list joins, drops the member from outside zone rosters), `end_seal` (members Near to opposing sides both ways, engagement cleared), `prune`, `end_concentration`, `held_by`, `tick_round`, `tick_source`, `top_cast`.
- engine.rs: `mod seal`, resolve arm, `tag_nested`/`tag_seal` stamp `SealOrigin` in commit_cast, tick hooks next to zone ticks, `end_held` and `holds_by_concentration` call seal. zone.rs: `rounds_of` is pub(super); `next_cast` also counts seals.

Left, in order:
1. Call `seal::prune` where `zone::prune` runs (engine.rs; grep `zone::prune`).
2. Gate paths with `seal::across` / `refuse_any` (tdd each): `action_refusal` (engine.rs ~:1851, add target ids), `reaction_refusal` ~:1870, `spell_cast_windows` ~:1411, `opportunity_eligibility`, `hit_window`, counterspell, `move_combatant`/`set_band` of a sealed creature (refuse), zone roster adds + `fire` + `read_aura` (zone.rs :48, :227, :348: aura reads no outside members; joins across a seal never happen), delayed.rs reach/fire/resolve, live.rs add/zone enter/override. Do not gate the summon command.
3. batch.rs: `Outcome::Draw`, `FightResult.won_by_seal`, `decided()` (~:920), sealed creatures not casualties, summons not counted; update Outcome matches in batch.rs and spell_lift.rs. Planner `tactics.rs` `opponents()` (~:623) filters sealed targets via `across`; Area seal picks never catch an ally and use `Seal::reaches`.
4. Loader (spell.rs near check_zones ~:203): seal only top-level or inside on_failure/area/on_hit; refuse in delayed; refuse no-duration seal on a non-concentration spell. Schema is derived. Live refusals ride the existing Illegal path.
5. ADR `docs/adr/0029-barrier-and-terrain-spells-without-geometry.md`, CONTEXT.md (sealed off, wall zone), CHANGELOG, engine 0.1.82 (Cargo.toml + Cargo.lock). Keep your own sections.
6. Council audit (up to 5 rounds), report to `assets/098-build-sealed-off-enclosures-report.md`, commit, push, PR vs `wayfinder/spell-testing-master` and link, record resolution, delete this section, Timing close.

Files to read first: `assets/098-design-notes.md`, `engine/seal.rs`, `engine/tests/seal.rs`. Read engine ranges of at most 120 lines. Hand off at ~110k.
