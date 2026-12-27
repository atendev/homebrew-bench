# 043 decision report: one helper per repeated step

Every helper keeps the draw order and the commit behavior of the code it replaced. The three baseline tables (curve, panel, spells; `--fights 1 --threads 4 --full`) matched the pristine `fad13e5` rows byte for byte after each commit, and again with the release binary. All tests pass (lib 1127, plus the cli and integration tiers).

## Helpers

| Step | Old copies (at fad13e5) | New helper |
|---|---|---|
| Roll, adjust, apply damage | attack hit dice and riders (`resolve.rs`), the three arms of `resolve_save`, `deal_repeat_damage` (`repeat_save.rs`) | `adjusted_damage_roll` and `deal_damage_list` in `engine/damage.rs`. The half-on-success arm passes `half`. |
| Save roll | `save_succeeds`, `roll_repeat_save`, the concentration save in `apply_damage` | `roll_save` and `SaveRoll` in `engine/rolls.rs`. Callers compute the modifier first and keep their own event kind and message. |
| Take a reaction | spell-cast window (`reaction.rs`), hit window (`resolve.rs`) | `take_reaction` and `push_agent_clauses` in `engine/reaction.rs`. The stream resync stays after `blame_reaction?`. The hit path passes no `casting`, so it never touches `casting` or `countered`. |
| Twin duration match | modifier and condition blocks of `decrement_durations` | `counts_down` in `engine/duration.rs` |
| RNG stream | 16 hand-rolled `Stream::from_state` sites | `on_stream_ok` (new) and `on_stream` (moved from `zone.rs` to `engine.rs`) |

`Effect::Damage` is not converted: it rolls once and applies to many targets, so a per-target roll helper would change the draw order. It keeps `roll_dice` once plus per-target adjust and apply.

## The 16 stream sites

Before: hand-rolled, state committed only when the closure returned Ok. After: `on_stream_ok`, same behavior. `zone.rs` already used `on_stream` (commit even on error) and is unchanged.

| # | Site | Before | After |
|---|---|---|---|
| 1-2 | concentration.rs (two) | commit on Ok only | `on_stream_ok`, same |
| 3 | duration.rs `fire_ended` | commit on Ok only | same |
| 4-5 | cast.rs (two) | commit on Ok only | same |
| 6-7 | action.rs `resolve_action`, escape roll | commit on Ok only | same |
| 8 | movement.rs | commit on Ok only | same |
| 9 | delayed.rs `fire` | commit on Ok only | same |
| 10-14 | turn.rs: initiative, recharge, death save, its `vanish_summons`, legendary | commit on Ok only | same |
| 15-16 | repeat_save.rs: `process_repeat_saves`, grouped | commit on Ok only | same |

The resync pair in `take_reaction` is not a closure site. It copies the stream back from `state.rng` after the reaction and keeps its old order. `live.rs`, `live/roster.rs` and `encounter.rs` hold three further sites outside `engine/`; they were left alone. New tests: `engine/tests/streams.rs` (commit on Ok, no commit on error, `on_stream` commits on error).

## Decisions

| Question | Options | Choice | By |
|---|---|---|---|
| One stream helper or one with a flag | two helpers, or one with a flag | two helpers, `on_stream` and `on_stream_ok` | main thread (ticket Notes allow either) |
| Convert `Effect::Damage`? | convert, or keep | keep: one roll shared by many targets | main thread |
| Reaction option-lookup message | keep two messages or one with `what` | one, with `what` = "cast" or "hit"; both texts come out the same as before | main thread |
| Hit reactor id | use `target_id` or `window.reactor_id` | `window.reactor_id`; `hit_window` sets it to `state.combatants[target].id`, the same combatant | main thread, raised by the Claude seat |

## Audit

Round 1. Claude seat (haiku): APPROVE, 8. Gemini seat started and cancelled after 10 minutes with no reply; GPT seat skipped (Copilot credits at 17). One minor problem, the hit reactor id, rebutted with the evidence above; the equality passes also cover it. 0 minor problems declined.

## Surfaced

None.
