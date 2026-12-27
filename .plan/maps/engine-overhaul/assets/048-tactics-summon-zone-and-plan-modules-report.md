# 048 tactics.rs: summon, zone and plan modules: decision report

Branch t3/tactics-summon-zone-plan-modules. Two code commits: a pure move, then the `strike_plan` extraction.

## Decisions

1. **Which methods go where.** Summon: `commanded_damage`, `summon_round_damage`, `summon_round_damage_uncached`, `summon_rounds`, `summon_plan`, the repeat methods (`repeat_rounds`, `repeat_value`, `repeat_plan`, `repeat_gain`) and the command methods (`commanded_damage_of`, `commanded_damage_uncached`, `command_plan`) to `tactics/summon.rs`. Zone: `zone_plan` to `tactics/zone.rs`. Dispatch: `plan_for`, `plan_for_inner` to `tactics/plan.rs`. Main thread.
2. **`zone_repick` stays in `area.rs`.** The ticket lists it under zone, but ticket 047 already moved it to `tactics/area.rs` and the root re-exports it. Moving it again gains nothing. Main thread.
3. **`dismissal_cost` goes to `summon.rs`.** It prices the summons and repeat a concentration cast would dismiss, and only `plan_for` calls it. Alternatives were `plan.rs` or `zone.rs`. Main thread.
4. **Helpers stay.** `heals`, `consumable_allowed` and `type_barred` stay in the root: other modules call them and no cluster owns them. The `zone_pass_chance` stub is untouched (ticket 108). Main thread.
5. **`strike_plan` signature.** `strike_plan(&self, actor, block, ability, section, resource: Option<String>, own: &BearerValue) -> Option<Plan>`. It takes the loop from `let repeating` to the final `None`. `own` is computed before the area dispatch in `plan_for_inner`, so it is passed by reference. `resource` moves in. Main thread.
6. **Visibility.** Moved methods became `pub(super)`. `strike_plan` is private to `plan.rs`.
7. **Deslop.** No-op: the diff moves code verbatim. The audit's two blank-line nits (a double blank where `zone_plan` left, a blank before the closing `}` of the root impl) were fixed.

## Evidence

- `git diff --color-moved=zebra` and a whitespace- and `pub(super)`-normalised text diff (council seat): moved bodies match the old text.
- `cargo test -p bench-core --lib`: 1059 passed, 2 ignored, same as before. `--test movable_zone_repick`: passes.
- `bench baseline verify --sample 15` on curve, panel and spells with the fast binary: all verified, no row moved. No regen, no `RULES_EPOCH` bump.
- Audit, single-mode (Claude seat): round 1, APPROVE 9/10. Two minor nits, both fixed.

## Tactics files

| File | Lines |
|---|---|
| `tactics.rs` | 630 |
| `tactics/area.rs` | 150 |
| `tactics/buff.rs` | 133 |
| `tactics/constants.rs` | 103 |
| `tactics/heal.rs` | 129 |
| `tactics/plan.rs` | 174 |
| `tactics/reaction.rs` | 415 |
| `tactics/read.rs` | 422 |
| `tactics/summon.rs` | 216 |
| `tactics/tests.rs` | 797 |
| `tactics/threat.rs` | 152 |
| `tactics/value.rs` | 522 |
| `tactics/zone.rs` | 106 |
