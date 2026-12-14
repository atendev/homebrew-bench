---
id: 084
title: Build zones
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `zone` effect variant from 080: the moments `appear`, `enter`, `start_turn` and `end_turn`, `spares: chosen`, the once-per-turn record keyed on creature, spell and turn, the aura reading (engaged opponents, size-class fill, `enter` rules), the placed roster and its leave rules, endings with the spell, the live `zone` command with its revert rule tested, log lines, loader checks, the JSON schema, CONTEXT.md terms (zone, aura, placed zone, zone member), and the ADR with the known limits and the live and batch split.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Engine version bump. No shipped entry, so no baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-zones-auto-mode-2`, wip commit 3e19125 (base ea78efe). Audit round 0. Engine 0.1.77 -> 0.1.78 not yet bumped (Cargo.toml; baselines hold `engine_version` 0.1.77 in data/baseline/{curve,spell-panel,spell-lift}.json: move only that field at the end, only if a test requires it; no `bench baseline generate`).

Done (compiles, no tests yet): `Effect::Zone(ZoneEffect)` + ZoneMoment/ZoneSpares/ZoneOrigin + `Area::feet/size_class_count` in effect.rs with recursion in the walkers; `EncounterState.zones` (ZoneInstance: members, fill, added, removed, rounds_left, by_source) and `zone_fired` in encounter.rs; new `bench-core/src/engine/zone.rs` (register/appear, fire with once-per-turn record and one-copy condition rule, read_aura with size-class fill, after_change with enter + override revert + placed-roster leave, fire_turn, tick_source/tick_round, end_concentration/held_by, `command` for live enter/leave); hooks in engine.rs (commit_cast, end_held, holds_by_concentration, move_combatant, forced move, teleport, finish_turn end_turn, start_next_turn start_turn/new_turn/ticks, `StepRequest::Zone`); tactics.rs values a Zone as default (planner is ticket 3a).

Left, in order:
1. Tests first for engine/zone.rs (new `engine/tests/zones.rs`, add `mod zones;` in the engine.rs tests module; helpers `slotted_caster`, `ember_bolt`, `act`, `test_encounter`, `test_combatant`): Spirit Guardians aura (enter, end_turn, once per turn, spares chosen, size-class fill, no fill at far/5 ft), Black Tentacles placed zone (appear, roster leave on move/forced move/teleport/death, already-Restrained log), endings (concentration, rounds by round clock and by source, aura bearer death), live revert rule, `zone` command errors.
2. Loader checks in spell.rs `parse` (non-empty `on`; inner effect only what an Area may hold; zone only top level of `effects`; no spell `target_count` with a zone; no duration needs spell `concentration: true`; none in stat blocks); update `has_own_target_count` users, spell.rs 209/293/358/539/584, pre_cast.rs 177/185, cast_card.rs 35/349/368/388 (Zone arms, only if needed).
3. live.rs: `Command::Zone {zone, creature, enter}` (name "zone"), dispatch to `StepRequest::Zone`, `Add --engaged-with` calls `zone::after_change_own` (make it pub(crate) or add a wrapper), bench/src/main.rs `zone enter|leave` subcommand; revert-rule test in live.
4. JSON schema regen (schema.rs / data schema files; check how schemas are generated), CONTEXT.md terms (zone, aura, placed zone, zone member), docs/adr/0025, CHANGELOG, engine_version bump.
5. Audit rounds with the council (none run yet), decision report `.plan/maps/spell-testing/assets/084-build-zones-report.md`, resolution in ticket, Timing close, push, PR against `wayfinder/spell-testing-master`.

Known limit to document: duration zones release no condition held by `concentration`; minutes/hours/days zones are untimed without `settings.long_durations`.

Read first: bench-core/src/engine/zone.rs (whole, ~400 lines), then engine.rs only at the `zone::` call sites.
