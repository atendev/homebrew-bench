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

Branch `t3/build-sealed-off-enclosures`. Attempt 1 hit the context limit at ~150k while still reading the engine; audit round 0 (no council run yet).

Done (WIP commits): `Effect::Seal(Seal{size_max,duration,origin})` + `Seal::reaches` in effect.rs; `Size` is Ord; `SealInstance` + `state.seals` in encounter.rs; compile-clean placeholder arms (engine `resolve_effect` returns "seal is not built yet", tactics value default).

Left, in order (full design and file:line map in `.plan/maps/spell-testing/assets/098-design-notes.md`, read it first):
1. TDD new `engine/seal.rs` + `engine/tests/seal.rs` (resolve, across, refusal, release, end with concentration/duration, size_max skip).
2. Gate every path with `seal::across` (action_refusal, reactions, zones/auras, delayed, moves, live add/zone enter).
3. Batch: `Outcome::Draw`, `won_by_seal`, `decided`; planner `opponents()` filter.
4. Loader checks (spell.rs), schema check, live refusals via existing Illegal path.
5. ADR 0028, CONTEXT.md (sealed off), CHANGELOG, engine 0.1.81.
6. Council audit (up to 5 rounds), decision report to `assets/098-build-sealed-off-enclosures-report.md`, commit, push, open PR vs `wayfinder/spell-testing-master`, link it, record resolution, delete this section, Timing close.

Council: not started. Files to read first: the design notes, `bench-core/src/engine/zone.rs`, `engine/tests/summon.rs` (test harness), `docs/adr/0026-summoned-combatants.md`.
Read engine files in small ranges; hand off at ~120k.
