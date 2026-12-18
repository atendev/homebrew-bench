# 053 batch.rs: fight loop, log and assumptions behind three interfaces

## What changed

`batch.rs` went from 1,515 to 694 lines. Three modules took the clusters, moved as they were:

| Module | Holds | Interface |
|---|---|---|
| `batch/fight.rs` (356 lines, `pub mod`) | `run_fights`, `FightChunks`, `replay_fight`, `fight_index`, `level_of`, `play`, `templates`, `start_spec`, `fight`, `decided`, the turn loop (`take_turn`, `end_turn`, `legendary_window`, `execute`) | `run_fights`, `FightChunks`, `replay_fight`, `fight_index`, `level_of` are `pub`; the rest `pub(super)` |
| `batch/log.rs` (241 lines) | `Log`, `tally_casts`, `failure_labels`, `replace_ids`, `heal_amount`, `ZONE_EFFECT_KINDS` | all `pub(super)`; only `fight.rs` builds a `Log` |
| `batch/assumptions.rs` (221 lines) | `resolve_assumptions`, `prepare`, spell-clause checks, `unresolved*`, `findings`, lighting rows | same visibility as before; `batch.rs` re-exports what callers used |

`baseline.rs`, `spell_panel.rs` and `spell_lift.rs` now import `run_fights`, `replay_fight`, `FightChunks` and `fight_index` from `batch::fight`. They changed only `use` lines and the call sites those names are called from (`batch::run_fights(` became `run_fights(`). `bench/src/main.rs` is untouched; the `batch::` re-exports it uses still exist.

## Decisions

1. **Where `prepare`, `fight_index`, `level_of` go.** `prepare` is assumptions (it validates them); the two index helpers sit with the loop that numbers fights. `replay_command`, `log_file_name`, `invocation_tail` and `shell_quote` stay in `batch.rs`: they build CLI text for the report, not fights. Chosen by the main thread.
2. **How the report reaches the loop.** `run_with_threads` imports `fight`, `play`, `templates` and `prepare` from the new modules. The report calls the loop; the loop imports nothing from the report (`fight.rs` imports `BatchSpec`, `FightResult`, `Outcome`, `BatchError` and `MONSTER_SIDE`, which are shared data in the root).
3. **`batch::cell`, `unresolved` and shared types stay in `batch.rs`.** The three generators still call `batch::cell`, `batch::unresolved`, `resolve_assumptions` and use `Band`, `Cell`, `Spread`, `FightResult`. These are data types and assumption checks, not report code (`render_html`, `Summary`, `findings`, `BatchReport`). A grep finds none of the report names in the three files. The ticket's wording ("nothing from the report module") is met on that reading; moving `cell` and the types into their own module is a possible later ticket.
4. **Test access.** Tests still reach `Log`, `take_turn`, `decided`, `end_turn`, `execute`, `start_spec`, `failure_labels` and `replace_ids` through `use super::*`. `batch.rs` imports them under one `#[cfg(test)] use { ... }` block so no test file changed. Ticket 078 retargets them and can delete the block.
5. **Visibility.** Items private to `batch.rs` became `pub(super)`. The three `pub(crate)` spell-clause helpers stay `pub(crate)` (re-exported with `pub(crate) use`) after the audit caught a widening to `pub`.

## Evidence

- `cargo check --workspace --tests`: no warnings.
- `cargo test -p bench-core --lib`: 1,061 passed; the sorted test-name list equals the list at the starting commit (1,061 names). `batch::` alone: 66 passed.
- Sorted-unique line comparison of the old `batch.rs` against the four new files: the only old-only lines are three `use` lines; new-only lines are `use`, `mod`, `pub use` lines and module docs.
- Pre-change binary built from a scratch worktree at the starting commit. `bench batch ogre --levels 5 --fights 20 --seed 7 --fight 103` gives byte-identical JSON (the log included) from both binaries. `bench batch ogre --levels 3-5 --fights 20 --seed 7 --threads 2 --out ...` gives an identical output directory (`report.html`, logs) and identical JSON.
- `bench baseline verify --sample 4 --table curve|panel|spells` on the new binary: status ok each. No data file touched, no regen.

## Audit

Council single-mode (Claude seat on haiku; gemini and gpt out of quota). Round 1: APPROVE, 8, three minor problems. Round 2: APPROVE, 8, two minor notes.

- Fixed: re-export widened three `pub(crate)` helpers to `pub`.
- Declined: the line-set comparison ignores order. The new files were cut with contiguous line ranges from the original, and the byte-identical outputs cover behavior.
- Declined: "report change not shown". The report code was not changed; it already consumed `FightResult`s.
- Declined (round 2): confirm `unresolved_spell_clauses` needs `pub` (it was `pub`, and `spell_lift.rs` calls it), and `spell_clause_path` is unreferenced outside (it is used only inside `assumptions.rs`).

Minor problems declined: 4.

## Batch-only side channels on `EncounterState` (fog note)

What the loop sets on a started state, outside `StartSpec`:

- `state.reactions.decider = ReactionDecider::Policy(constants.clone())` in `fight()`: the tactics policy is injected after `start`, per fight, as a runtime field.
- `state.player_dice.retarget_downed = true` in `fight()`: a batch-only flag (`encounter.rs:547`, "Batch mode") set after start; the engine reads it in `engine.rs:1815`.
- `state.player_dice.picks`: multiattack picks "supplied by the batch tactics policy; never stored" (`encounter.rs:544`).
- `state.reactions.fault` (`reaction.rs:119`): the engine writes it (`engine.rs:1800-1803`) and `Log::plan_failed` takes it, so plan-failure warnings depend on a field the engine sets for the log's sake.
- `StartSpec` carries about ten always-true flags (`reaction_windows`, `spell_cast_windows`, `teleport_near`, `long_durations`, `round_durations`, `flat_save_bonuses`, `repeat_saves`, `end_of_turn_repeat_saves`, `delayed_effects`) that only `bench start` and batch set; saved live encounters leave them off.

These channels are why `fight.rs` and `log.rs` still reach into engine state directly. A follow-up could fold the two post-start assignments into `StartSpec` or a `BatchMode` value, and give `fault` an explicit return instead of a side field.
