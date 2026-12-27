# 049 decision report: one score formula, one cast look-through, one area pick

Gate used: the repo's AGENTS.md and the wayfinder-master brief (commit with no question; no CI; no PR). Council ran in single-mode (claude seat only): round 1, APPROVE, score 8, one minor problem declined.

## Rows, old copies and the new implementation

Line numbers are from 1177f6e; the code now lives in `bench-core/src/tactics/*`.

| Row | Old copies | New |
|---|---|---|
| Score formula | summon plan, zone plan, attack plan, buff plan, buff-bearer plan, area plan, and `buff_score` | `Weights::value` and `Weights::score` in `tactics/constants.rs` |
| Cast look-through | `bonus_marks_first`, `heals`/`heals_others`, `ac_bonus`, `flatten_save_effects`, `area_of`, `walk_attacks` cast arm, `only_self_teleports`, `top_zone`, `top_summons`, `top_modifiers` | `through_casts` iterator and `CAST_DEPTH` in `tactics/cast.rs` |
| Area by size class | `area_plan`, `zone_repick`, the self-origin zone projection | `AreaCounts::of` in `tactics/constants.rs` |
| Area pick | `area_plan` and `zone_repick` | `Ctx::area_pick` returning `AreaPick`, in `tactics/area.rs` |

## Decisions

1. **Float order.** `Weights::score` is `ed*d + ctl*c + sv*s - rc*cost`, the order of the fullest copy. Copies that lacked terms (summon, buff-bearer) pass 0.0 for them: `x + 0.0` is exact, so the sums are bit-equal. The attack plan subtracts `disengage_cost` after the call, as before. The weights are fixed non-negative constants, so a zero term cannot flip a zero's sign. Made by: implementer. No two copies differed in order, so no second order is kept.
2. **Iterator shape.** One lazy `ThroughCasts` iterator yields each non-cast effect with its cast depth and top-level cast (with the concentration flag), plus `Unbound` (cast does not bind, or past the depth limit) and `Empty` (cast binds to no effects). `limit` is 4 where the old code capped at `depth < 4`, `usize::MAX` where it did not cap, and 1 for `top_zone` and `bonus_marks_first`, which only read one cast down. `Empty` keeps `only_self_teleports` and `top_summons` returning false/None for an empty cast, as the old per-level `is_empty` checks did. Made by: implementer.
3. **heals vs heals_others.** One `reaches_heal(min_depth)`: `heals` is 0, `heals_others` is 1 (a bare top-level Heal heals only its user). Made by: implementer.
4. **walk_attacks.** Its cast arm now comes from the iterator with limit `4 - depth`; the other recursions use the global depth plus the iterator depth, so each nested walk sees the same depth as before. Made by: implementer.
5. **Area pick.** `area_pick` takes the ally screen (`!barred` for the plan, none for the repick) and an ordering step (identity for the plan, current members first for the repick). The tie-break difference between `ranked_opponents` and `ranked_opponents_keeping` stays in the callers. The net comparison keeps the left-to-right order both copies used. Made by: implementer.
6. **Left alone on purpose.** Other `bound_cast_effects` users that compute values (`heal_amount`, `value.rs`, `reaction.rs`, `summon.rs` concentration check, `threat.rs` concentration check), the heal-only plan scores in `heal.rs` and the repeat plan in `summon.rs`. They are not in the ticket's ten or six, and `ability.id == "repeat"` stays for ticket 059. Made by: implementer.

## Proof

- Equality pass after each row, release binary, `--fights 1 --threads 4`, curve, panel and spells: byte-identical to the base binary every time (three rows, three tables).
- `cargo test -p bench-core`: 1059 lib tests and the integration tests pass. `--test movable_zone_repick`: 2 pass. No test file changed.
- `bench baseline verify --sample 8`: 24 rows verified.

## Audit

Single-mode council, claude seat: round 1, APPROVE, score 8.
Declined minor (1): `Weights::score` adds zero-weighted terms for copies that had none; values are identical (see decision 1), and the equality pass covers it.

## Files outside my ownership

None touched.
