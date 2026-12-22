# Report: Engine tests go through step (ticket 076)

## What changed

- `bench-core/src/testing.rs` gets an `// engine tests` block at its end: `cast_effect`, `move_step`, `end_turn_step`, `combatant_index`, `block_of`.
- No production code changed. No test was added or deleted: 506 engine lib tests before and after, all passing.
- The audit's counts (51 `resolve_effect`, 29 `move_combatant`, 72 `index_of`) had shrunk by earlier tickets. At this commit the tests held 29 `resolve_effect` calls, 28 `move_combatant` calls and 31 `index_of` calls. A grep over `engine/tests.rs` and `engine/tests/` now finds none of the three.

## Decisions

1. **How to reach `resolve_effect` through the interface.** Options: (a) a new `StepRequest` variant (production change); (b) build a spell or monster action per test; (c) one helper, `cast_effect`, that puts a one-effect probe action on the actor's stat block and runs `step_events(Action)`. Chose (c), made by the implementer: no production change, and the real slot, target-count, turn and action-economy path runs. Cost: the helper sets the active turn and clears the actor's action economy so one test can cast several effects in a row. A test of a turn or economy refusal calls `step_events` itself (the existing `act` helper does).
2. **RNG.** `cast_effect` continues from `state.rng`. A test that needs a seed writes `state.rng = RngState::new(seed)` first. This replaced `Stream::from_seed(seed)` plus a write-back; the draws are identical (the tests pass with the same seeds).
3. **`by_spell` rider test.** The old test set `state.by_spell = true` by hand. The real path sets it when a spell is cast, so the test now registers a one-attack homebrew spell and casts it (`Effect::Cast`). That is a replacement in substance: the old setup was deleted, not kept beside it.
4. **Moves and end of turn.** `move_combatant` and `end_turn_events` calls became `move_step` and `end_turn_step`, thin wrappers over `step_events`. The `Move` request carries the same arguments, so no test changed meaning.
5. **Lookups.** `index_of(..).unwrap()` became `combatant_index` (panics with the id), and `stat_block(state, &state.combatants[0])` became `block_of`. Both live in `testing.rs`, so tests no longer call engine lookups.
6. **Two tests needed edits beyond the call.** `a_bearer_dropped_and_healed_back_during_its_turn_saves_at_its_end` restores `active_turn` after the knight's cast, because the real path moves the turn. The riders spell case is decision 3.

## Spot-checks (break the behavior once, see a test fail)

- `resolve.rs` `by_spell` set to false in a cast: `riders::an_attack_a_spell_makes_outside_its_cast_never_carries_a_weapon_rider` fails.
- `action.rs` action frame `by_spell` forced false: `repeat::a_repeat_is_a_spell_attack_so_a_weapon_rider_skips_it` fails.
- `engine.rs` `Move` passes `feet + 1000`: a move test fails.
Each break was reverted.

## Exceptions: private functions still called (about 130 calls)

Done when asks for `resolve_effect`, `move_combatant` and `index_of`-style lookups. The calls left are of two kinds, each kept for a reason:

- **Pure predicates and calculations with no state change**, tested for their answer: `disposition` (25), `combined_disposition`, `disposition_with`, `save_disposition`, `unseen_reason`, `sees`, `opportunity_eligible`, `opportunity_eligibility`, `ac_modifier`, `save_modifier`, `escape_modifier`, `attack_modifier`, `walk_speed`, `scaled_effects`, `can_react`, `can_spend`, `reaction_refusal`. Heaviest files: `attack_dispositions.rs` (23), `lighting.rs` (16), `tests.rs` (17), `combat_basics.rs` (14). Driving each through a whole action would need a fight per assertion and would hide which rule failed.
- **Step-reachable, deferred to the follow-up ticket**: `apply_damage` (7), `break_concentration` (5), `process_repeat_saves` (5), `roll_death_saves` (4, reachable through EndTurn), `spend_usage` (4), `bind_effect` (6), `set_band` (2), `roll_recharge` (2), `on_hit`, `fire_ended`, `end_held`, `tag_summon`, `resolve_spell_effect`, `pre_cast_spell`, `player_roll`, `roll_dice`, `on_stream`, `on_stream_ok`, `opportunity_attack_action` (5). Each can be reached through `step_events` by arranging a hit or a turn end. They are not retargeted here on purpose: that is a separate, larger job, surfaced as the follow-up ticket "Engine tests: retarget the remaining private calls". `resolve_save` is no longer called by any test: it goes through `cast_effect`.

## Test count change, file by file

None. Every touched file keeps its tests (24 files, +176 -113 lines, the added lines being the helpers and the replaced setups).

## Slow tests

`scripts/slow-tests.sh` result is in the ticket's resolution.

## Audit

Round 1: claude seat DISAPPROVE 6 (exceptions unrecorded, grep evidence, by_spell replacement unstated). This report and a grep answer those. See the ticket for later rounds.
