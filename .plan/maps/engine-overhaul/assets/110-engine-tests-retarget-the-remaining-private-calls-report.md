# Report: Engine tests retarget the remaining private calls (ticket 110)

## What changed

Tests only. `bench-core/src/testing.rs` gains `end_turn_of`, `start_turn_of`, `strike` and `engage`. No production code changed; no baseline regen; no `RULES_EPOCH` bump.

Lib tests: 1147 before, 1147 after, all passing.

## Retargeted through the interface

| Private call | Now goes through | Files |
|---|---|---|
| `roll_recharge` | `end_turn_step` (a lone creature starts its next turn) | `combat_basics.rs` |
| `break_concentration` (5), `end_held` (1) | public `end_concentration` | `tests.rs` (`drop_concentration`), `zones.rs`, `summon.rs`, `repeat.rs`, `delayed_effects.rs`, `dying_and_movement.rs` |
| `apply_damage` (5 of 7) | `strike`, a flat force damage effect run by `cast_effect` | `summon.rs`, `modifiers_and_haste.rs`, `repeat.rs`, `concentration_repeat_saves.rs`, `dying_and_movement.rs` |
| `process_repeat_saves` (5), `fire_ended` (2) | `repeat_saves_turn` in `tests.rs`: `end_turn_of` with the `EndOfTurnRepeatSaves` vintage, `start_turn_of` before it; turn-framing events filtered out | `tests.rs`, `save_rolls_and_teleport.rs`, `attack_and_save_dice.rs` |
| `spend_usage` (4) | `act` on a limited-use action | `cast_windows.rs` |
| `set_band` (2) | `engage` setup helper | `tests.rs`, `shield_parry_and_windows.rs` |
| `pre_cast_spell` | `pre_cast::at_start` with a long `blade` | `repeat.rs` |
| `resolve_spell_effect` | `swing(.., by_spell = true)` (a cast homebrew spell) and a delayed spell attack through `act` | `riders.rs`, `delayed_effects.rs` |

## Decisions

1. **Strike through `cast_effect`, not a new request.** Made by the implementer: same reason as ticket 076. `1d1` draws one die, so the stream is one draw further than the old direct call. Tests that pin the stream position keep `apply_damage` (see exceptions).
2. **Repeat saves wait for the turn the vintage names.** At or after `EndOfTurnRepeatSaves` the save comes at the bearer's turn end, before it at its turn start. `repeat_saves_turn` picks the right one and drops the `end_turn` and `start_turn` frame events, so existing event assertions hold.
3. **Deleted test `an_attack_a_spell_makes_outside_its_cast_never_carries_a_weapon_rider`, replaced by `a_delayed_spell_attack_never_carries_a_weapon_rider`** (`delayed_effects.rs`). The old test called `resolve_spell_effect` directly, the path a delayed effect or zone uses. The new test queues a delayed attack through `act` and two turn ends, and checks no rider fires and `by_spell` is put back; flipping the rider filter to `Any` makes it fail. The `by_spell` assertion also joined `a_weapon_rider_skips_a_spell_attack...`, which covers a spell attack made inside a cast.
4. **`can_spend` / `spend_usage` tests** now use real actions with `Usage::PerDay` (the reaction entries became action entries, since `act` drives actions). `can_spend` stays a direct call: a pure predicate.
5. **`a_pre_cast_grant_is_ready...`** uses a `long` copy of `blade`, because `at_start` refuses non-long spells.

## Finding: `roll_death_saves` is unreachable through `step_events`

`start_next_turn` skips every Unconscious creature before `roll_death_saves` runs, and `roll_death_saves` returns at once unless the creature is Unconscious. So no real turn rolls a death save. A retarget attempt through `start_turn_of` found no `death_save` event. The 4 direct calls stay as exceptions and the dead path is surfaced as a follow-up ticket.

## Exceptions: private calls kept, with the reason

- **`roll_death_saves` (4):** the finding above.
- **`apply_damage` (2):** `four_saves` in `tests.rs` and the sunlight concentration test in `lighting.rs` compare the save's total and the stream position against other save kinds from the same seed. A cast draws a die first and moves every position by one.
- **Pure predicates and calculations, tested for their answer:** `disposition` (25), `combined_disposition` (7), `disposition_with` (5), `save_disposition` (4), `unseen_reason` (6), `sees` (4), `opportunity_eligible` (5), `opportunity_eligibility` (2), `ac_modifier` (2), `save_modifier` (2), `escape_modifier` (5), `attack_modifier`, `walk_speed`, `scaled_effects` (4), `can_react` (2), `can_spend` (2), `reaction_refusal`. A fight per assertion would hide which rule failed.
- **Pure effect transforms:** `bind_effect` (6), `tag_summon` (3).
- **Plumbing with no game path:** `on_stream` and `on_stream_ok` (3, stream rollback), `roll_dice` (2, dice parser), `player_roll` (1), `opportunity_attack_action` (5, action choice rules; error text).

## Test count change, file by file

`riders.rs` -1 and `delayed_effects.rs` +1 (decision 3), net 0. Every other file keeps its tests.

## Slow tests

`scripts/slow-tests.sh`: no test over 10 s, no new entry.
