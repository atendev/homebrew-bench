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

Branch `t3/build-sealed-off-enclosures-3` (from `-2` at b96164d), SHA: see `git log -1` (this commit). Thread 3 ended at ~115k context; audit round 0 (no council run yet). Master note: ADR number 0029 (086 takes 0028), engine version 0.1.82; the master reconciles at merge. All 955 lib tests pass.

Done (all committed, tests in `engine/tests/seal.rs` 18, plus one in live.rs):
- seal module (see earlier): across/refusal/refuse_any/resolve/end_seal/prune/expiry/concentration.
- `seal::prune` runs at the end of `step_events`.
- `action_refusal` takes `&[String]` targets and refuses across a seal; `reaction_refusal` rides it.
- `spell_cast_windows` (counterspell) and `opportunity_eligibility` refuse across a seal. `hit_window` left alone on purpose (the attack that opens it is already gated).
- `move_combatant`: targeted move across a seal refused; untargeted skips across creatures. `set_band` is only reached through it.
- zone.rs: `read_aura` excludes across creatures, `fire_picked` skips across, `command` enter refuses across. `read_aura` and `fire` are now `pub(super)` for tests.
- delayed.rs: `reach` excludes across; `resolve` logs `seal_skip` and does nothing across a seal.
- live.rs `add_combatant`: engaging a sealed creature is refused. Override left ungated (DM authority); say so in the ADR.

Left, in order:
1. batch.rs: `Outcome::Draw`, `FightResult.won_by_seal`, `decided()` (~:920): a side with no standing non-summon creature outside seals loses/draws (both sides fully sealed -> Draw); sealed creatures are not casualties (check `pc_deaths` ~:908); update every `Outcome` match in batch.rs and spell_lift.rs. Test first.
2. Planner `tactics.rs` `opponents()` (~:623): filter sealed targets via `across` (needs a `pub(crate)` wrapper in engine.rs for `seal::across`); Area seal picks never catch an ally and use `Seal::reaches`.
3. Loader (spell.rs near check_zones ~:203): seal only top-level or in on_failure/area/on_hit; refuse in delayed; refuse no-duration seal on a non-concentration spell. Schema is derived.
4. ADR `docs/adr/0029-barrier-and-terrain-spells-without-geometry.md`, CONTEXT.md (sealed off, wall zone), CHANGELOG, engine 0.1.82 (Cargo.toml + Cargo.lock). Keep own sections.
5. Council audit (up to 5 rounds), report to `assets/098-build-sealed-off-enclosures-report.md`, commit, push, PR vs `wayfinder/spell-testing-master` and link, record resolution, delete this section, Timing close.

Files to read first: `assets/098-design-notes.md`, `engine/seal.rs`, `engine/tests/seal.rs`. Read engine ranges of at most 120 lines. Prefix cargo with `nice -n 19`.
