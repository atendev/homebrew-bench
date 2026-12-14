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

Branch `t3/build-zones-auto-mode`, base c6d749d, no code written yet. Audit round 0. Engine 0.1.77 -> 0.1.78 (Cargo.toml; baselines hold `engine_version` 0.1.77 in data/baseline/{curve,spell-panel,spell-lift}.json, so move only that field at the end, check a test requires it; ticket 077 regenerates baselines elsewhere).

Read first (small ranges): bench-core/src/effect.rs (Area 148, Effect 695, Effect impl 731+, check_* walkers), spell.rs (parse 150, check_* below it, `checked_effects`), engine.rs: resolve_effect 546 (Area branch 807), commit_cast 1053 (scaled+bound effects, has spell, level), bind_effect 1707, add_dice 1333, set_band 2141, move_combatant 1748, finish_turn 2186, start_next_turn 2311, end_held/holds_by_concentration 3481, apply_damage 2872 (death calls break_concentration), forced move 2992, teleport 771; encounter.rs EncounterState 355; live.rs engagement edit ~1177 and 1253, command table.

Design decided:
- `Effect::Zone(ZoneEffect{area, origin: self_|target_point, on: Vec<ZoneMoment{appear,enter,start_turn,end_turn}>, effect: Box<Effect>, spares: Option<chosen>, duration: Option<Duration>})`. No duration means concentration only (spell needs `concentration: true`); else rounds/minutes/hours/days (long ones need `settings.long_durations`; rounds use the source's turn ticks under `round_durations`, else round clock). Loader (spell.rs): non-empty `on`, origin only self_/target_point, inner effect any an Area may hold, zone only at top level of `effects`, no spell `target_count`, none in stat blocks. Treat as `has_own_target_count`. add_dice/add_modifier/bind_effect recurse like Area.
- `EncounterState.zones: Vec<ZoneInstance>` (serde default, skip empty) with id, spell_id, source, level, bound effect, members, started_round; plus once-per-turn record keyed creature+spell, cleared in start_next_turn when the active turn changes.
- `commit_cast` registers the zone and fires `appear` on given targets (spares skips caster's side). Zones end in end_held (concentration), on duration, on aura bearer death; applied conditions end with them.
- Aura members: engaged opponents, then size-class fill (small 2, medium 3, large 4; only at 10 ft or more, only while bearer band is engaged/near), then allies engaged with a member unless spares; cap never drops an engaged opponent; recompute after set_band, forced move, teleport, live engagement edit, `zone` command; newly engaged fires `enter`, fill never does. Placed zone roster set at cast, leaves on move, forced move, teleport, death.
- Live `zone enter|leave <creature>` command with revert rule test; log lines; JSON schema; CONTEXT.md terms; ADR 0025; CHANGELOG.
