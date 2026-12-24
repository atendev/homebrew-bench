---
id: 097
title: Build behavior tables and Confusion
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the behavior table from 083: `ModifierTarget::BehaviorTable { die, rows: [{from, to, behavior}] }` with behaviors `nothing`, `move_away`, `attack_random` and `normal`, the new `bonus_actions` target beside the existing `reactions`, the turn-start table roll in `start_next_turn` (after recharge and death saves, one stream, ask-mode prompt), `digest.turn_behavior`, enforcement with refusal reasons, batch tactics that obey the rolled behavior, the planner factor 0.70 for Confusion, live-mode and spell-intake reference text, a Confusion entry in `data/spells/effects.json` written from SRD 5.2.1 (the bundled text is cut short), a CONTEXT.md term "Behavior table", an ADR 0005 consequence line and the turn-start draw rule in ADR 0007.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [083 Confusion random behavior](083-confusion-random-behavior.md) (decision and build notes in its Resolution). Its Build notes list the tests.
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Spell baseline only; the monster curve does not move.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-behavior-tables-confusion`, WIP commits on top of `wayfinder/spell-testing-master`. Handed off at 187k context. No audit round yet (next is round 1).

**Done.** `BonusActions` and `BehaviorTable` targets (effect.rs), `state.turn_behavior`, roll and refusals (`engine/behavior.rs`), digest, tactics (`tactics/behavior.rs`, `table_control` in hold.rs, `follow_behavior` in batch/fight.rs), Confusion in `data/spells/effects.json`, CONTEXT.md, ADR 0005/0007, live-mode and spell-intake text. `engine/tests/behavior.rs`: 10 pass. `cargo build --all-targets` passed before the tests were added.

**Left, in order.**
1. Missing tests: reaction and extra-action refusals; row 1 opens Opportunity Attack windows; speed 0 no-op; flag off start-of-turn save skips the die; shared repeat save ends all three; PC in ask mode gets a d10 prompt (and an off-row face makes no target draw); history without a table refolds to the same hash; tactics factor 0.70 and batch obeys the roll.
2. Full `nice -n 19 cargo test` under the heavy-job lock; `bench baseline status` (monster curve must not move); schema files if any are committed.
3. Version bump and CHANGELOG entry (workspace is 0.1.107; see the existing "The engine is ..." lines).
4. `scripts/slow-tests.sh`, then deslop, then council audit (base `wayfinder/spell-testing-master`).
5. `scripts/regen.sh generate --spells` once, commit the table.
6. Report to `assets/097-build-behavior-tables-and-confusion-report.md`, Resolution, timing close, push, PR.

**Judgment calls for the report.** Behavior lives on the encounter state, not the combatant; the die rolls after turn-start effects (zones too); Confusion's upcast radius is `upcast_clause` text (no radius scaling rule exists); no epoch or vintage bump (no existing input can reach a table).

**Read first.** `engine/behavior.rs`, `engine/tests/behavior.rs`, ticket 083 Resolution.
