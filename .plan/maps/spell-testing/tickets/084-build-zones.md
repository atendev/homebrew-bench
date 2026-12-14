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

Branch `t3/build-zones-auto-mode-4` (merged origin/wayfinder/spell-testing-master, includes 085 and 077; engine on main is 0.1.78). Audit round 0. SHA: see `git log -1`.

Done and committed, all passing: engine core (effect.rs, encounter.rs, engine/zone.rs, engine.rs hooks); `engine/tests/zones.rs` (21 tests); loader checks (`Effect::check_zones` in effect.rs, `SpellEffect::check_zones` in spell.rs, stat_block.rs refusal, tests in both); live `Command::Zone` (live.rs), `engine::zone_engagement_changed` called by `Add --engaged-with`, `bench zone enter|leave <zone> <creature>` (bench/src/main.rs), live test. cast_card.rs and pre_cast.rs Zone arms: not added, left for the audit to say if needed.

Left, in order:
1. Run the full `nice -n 19 cargo test --workspace` once; fix any breakage (a schema or version snapshot test may fail).
2. JSON schema regen: find how schemas are generated (bench-core/src/schema.rs, `grep -rn schemars data/ docs/`, maybe `bench schema`); regen the effect/spell schema files so `zone` appears.
3. CONTEXT.md terms (zone, aura, placed zone, zone member), `docs/adr/0025-zones.md` (decision from ticket 080 Resolution; known limits: duration zones release no condition held by `concentration`; minutes/hours/days zones untimed without `settings.long_durations`; live/batch split; once-per-turn record; aura fill), CHANGELOG entry, engine version bump 0.1.77 -> 0.1.78 only if a test needs it (Cargo.toml; `engine_version` field only in data/baseline/*.json, never `bench baseline generate`).
4. Council audit (none run yet), decision report `.plan/maps/spell-testing/assets/084-build-zones-report.md`, Timing close, resolution in ticket (delete this section), push branch, PR against `wayfinder/spell-testing-master`.

Read first: nothing broad. `git diff 5466a77..HEAD --stat`, then only the files in the step at hand. Do not read whole engine files.
