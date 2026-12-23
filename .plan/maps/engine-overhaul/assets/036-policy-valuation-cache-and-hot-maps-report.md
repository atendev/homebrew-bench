# Ticket 036: policy valuation cache and hot maps

## Result
`threat_parts` is cached inside `Ctx`, and the `Ctx` maps use `rustc-hash`. Bane 5 fights at 1 thread went from 19.0 s to about 3.0 s. Curve, panel and spell-lift tables are byte-identical at `--fights 1`. No policy version bump, no `RULES_EPOCH` bump, no regen.

## Decisions
1. **Where the cache lives.** Options: a cache on `Ctx`, or a cache on the state. Chosen: `Ctx.threats` (main thread). A `Ctx` is built per `choose` call and borrows one immutable `EncounterState`, so an engine step (`&mut`) cannot happen while it lives and no entry survives a step. The ticket's "dropped at every engine step" holds by construction.
2. **Key.** Ticket said (bearer, modifier set). The profile shows the cost is `threat` (694k calls) and the `rider_value` calls under it, and `threat` depends on the combatant and the threat-nesting level, not on a modifier set. Key: nesting level (clamped to `MAX_THREAT_NESTING`, since every level from there up values the same), then combatant id. The array of per-level maps avoids a `String` clone per lookup.
3. **`revived_threat`.** It values a clone of a downed ally under the same id, so it calls `threat_parts_fresh` and neither reads nor writes the cache. A test covers it.
4. **Hasher.** `rustc-hash` 2.1.0 (`FxBuildHasher`): small, no dependencies, already in the local registry cache, the standard fast hasher for short string keys. Applied to the `Ctx` maps only (`disengages`, `summon_damage`, `commanded`, `threats`); none is iterated, so order cannot matter. Not applied to `Combatant.ranges`, `Resources` or the stat-block maps: they are public serde types, and the cache alone beat the 1.5x target by 4x. Left for the re-profile ticket if it still shows.
5. **Pre-parsed dice, integer indices, allocations.** Out of scope (035 showed dice parsing at 2.5 to 3.3%); allocations per fight not measured (not cheap without a counting allocator).

## Evidence
- Equality pass, release binary before and after, `--fights 1 --threads 4`: curve, panel, spells `cmp` identical. Bane 3-fight `bench batch` output folder identical.
- `bench baseline verify --sample 20`: 60 rows verified.
- `cargo test --workspace`: 1,232 pass (3 new, `tactics/tests/valuation_cache.rs`).
- Timings in `timings.md`.

## Audit
See the ticket's Resolution.
