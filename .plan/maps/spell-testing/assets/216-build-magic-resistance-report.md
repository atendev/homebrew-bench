# 216 Build Magic Resistance: decision report

Built to the Resolution of ticket 188. Engine 0.1.114. No fixture changes, no vintage step, no epoch bump.

## Decisions while building

| Question | Options | Choice | Who |
|---|---|---|---|
| How does a repeated spell read as a spell? | tag the synthetic entry `magical_effect`; add a field; match the repeat ability id | `Magic::of` maps `REPEAT_ABILITY_ID` to Spell. `magical_effect` alone would give Other and miss `spell_attacks_miss` | implementer, after gemini round 1 (blocking) |
| Do spell `on_end` effects read as a spell? | fix; decline | fixed: the modifier keeps `source_spell` when it has `on_end` | implementer, after gemini round 1 |
| How is a multiattack's cast step priced? | special-case `ability_magic`; pass the footing | `roll_value` takes the scoring `Footing`, its Cast branch sets Spell, `ability_magic` is gone | implementer, after gemini round 2 |
| Does `zone_repick` need the zone's own origin? | read it; keep hard-coded Spell | kept: repick runs only for movable zones, and trait auras refuse `move` and `hold` | main thread, rebutting claude round 1 |

## Checks

- `cargo test` passes (1421 bench-core lib tests).
- `scripts/slow-tests.sh`: no test over 10 s.
- `bench baseline verify --sample 40 --threads 4`: ok, 120 rows verified.

## Audit

APPROVE in round 4: claude 8, gemini 10. gpt skipped by auto mode (Copilot credits 17 <= 20).

Declined, one seat, minor:
- claude round 4: `Footing::of` might set `moves` or `action_cast`. It sets only `ability` and `magic` over the default (`bench-core/src/tactics.rs`, `Footing::of`).

## Skipped gates

No confirmation was asked before building. The commit gate was auto-committed as the master's brief directs.
