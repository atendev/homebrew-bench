---
id: 098
title: Build sealed-off enclosures
type: task
mode: AFK
blocked_by: [084, 091]
---

## Question

Build the `seal` effect from 082: `size_max` with its seal-reach predicate (used by engine and planner), the shared "is this across a seal?" predicate on every targeting, area, zone, aura, delayed-effect and reaction path, clearing engagement and dropping zone membership, release placement (near, engaged with nobody), ending with the spell, the win-by-seal and draw results (`won_by_seal`), live refusals, loader checks, schema, CONTEXT.md terms (sealed off) and the ADR "Barrier and terrain spells without geometry" as ADR 0029 (free on main, reserved by the draft).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Blocked by 084 (zones) and 091 (summons) because the seal drops zone membership and gates zone triggers, leaves summons out of the win check and lets the summon command cross.
- Engine version bump (`Cargo.toml` and `CHANGELOG.md` only, stales nothing). No shipped entry, so no vintage step, epoch bump or regen is expected; check with `bench baseline check --spells`.
- From [232](232-swallowed-creatures.md): the sealed-off predicate must be directed ("can an effect of A reach B?") and must not assume that a creature cut off from outsiders is cut off from everyone.

**Note for 098** (from 119): `end_held` and `holds_by_concentration` (`engine/concentration.rs`) must both cover seals.

## After the engine overhaul

The draft is on `t3/build-sealed-off-enclosures-4` (`6e76125c`; `-1` to `-3` are earlier states). **Rebuild on main, do not rebase:** `engine.rs`, `batch.rs` and `tactics.rs` have all been split into submodules since.

- Copy nearly as is: `engine/seal.rs` (resolve, across, refusal, release, cutting engagement, dropping zone membership, expiry, concentration end), `engine/tests/seal.rs`, `sealed_result` / `won_by_seal` / `Outcome::Draw` with their four batch tests, the loader check in `spell.rs`, the ADR 0029 text, the `CONTEXT.md` terms and the decision table in the draft's report.
- Redo: the gates, now in `engine/{action,reaction,movement,delayed,zone,resolve}.rs`; seal ticks as entries in the turn hook lists (`engine/hooks.rs`); `tag_nested` / `tag_seal`, replaced by the effect walker; the planner filter through `engine::query`; batch edits in `batch/fight.rs`.
- Throw away: the hand edits of `data/baseline/*.json` engine versions.
- Gate the paths added since the draft: stat block auras, spell repeats, on-hit riders, behaviour tables, resistance windows and `vanishes` (156: a vanishing creature drops out of its seal).
- The draft's audit never passed: round 1 disapproved, the fixes landed, round 2 never ran.
- The short-seal rule from 156 belongs to 163, so the 098 ADR keeps it as a known limit.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A29f906af-5675-405e-8bd4-8625a85fac6c%3Adelegate-task%3A835f7c36-5d65-46de-a27b-7d7b00e90406 | branch t3/build-sealed-off-enclosures-4 (copy from it, do not rebase it)
