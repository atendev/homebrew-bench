# 042 engine.rs: action and turn modules: decision report

1. **Line numbers.** The ticket's ranges are from 1177f6e, and `engine.rs` had already shrunk to 1,264 lines. Choice: resolve every range to function names and move by name. Action: `ActionSection`, `resolve_action` through `spend_usage`, and `check_action_caps` through `per_day_group_left`. Turn: `roll_initiative`, `initiative_order`, and `end_turn_events` through `respond`. Made by the implementer.
2. **Stays in the root.** `StepRequest` and the other API types, `step`, `step_events`, `book_of`, and the kernel (`player_roll`, `player_roll_in`, `roll_dice`, `can_act`, `STOPS_ACTING`, `incapacitates`, `index_of`, `stat_block`, `event`, `response`). `open_first_turn` no longer lives in `engine.rs` (an earlier ticket moved it), so nothing of it moved.
3. **Whole-text move.** A script cut the line ranges, walking up over doc comments and attributes and down to the closing brace. Nothing was retyped. Only top-level `fn`, `enum` and `const` lines got `pub(super)`. Each new file starts with a `//!` line and `use super::*;`. The root gained `mod action;`, `mod turn;`, `pub use action::*;` and `pub use turn::*;`, so `engine::finish_turn` and the other outside paths stay. The multiset of removed lines against the new files differs only by the 2 headers, 2 `use super::*;` and 26 `pub(super)` words (24 fns, `ActionSection`, `MOVEMENT_UNAFFORDABLE`).
4. **One commit.** The move commit holds no other edit. The build had no warnings, so no import needed a tidy.
5. **Verification.**
   - `cargo test --workspace`: 1,159 passed, 0 failed, 6 ignored. `tests.rs` and `tests/` are untouched, so test names are unchanged.
   - Equality pass: curve, panel and spells generated at `--fights 1 --threads 4` into a scratch folder with the release binary before and after. All three are byte-identical under `cmp`.
   - Live encounter journey through `vb` on the release binary: every check PASS (start, attack, state, undo, end-turn, replay, log, files, end).
   - `bench baseline verify --sample 8 --seed 1`: 24 rows verified.
   - `git diff --color-moved=zebra` was replaced by the multiset check in decision 3, which is stricter.
6. **Deslop.** Nothing to remove: the diff is moved text.
7. **Audit.** Single-mode, Claude seat (haiku), round 1: APPROVE 9. Quota check showed Gemini available, but the Gemini seat was not started, as in earlier move tickets. Three minor problems declined: the seat did not run `--color-moved=zebra` (decision 5), did not re-run the tests and tables, and miscounted `pub(super)` (the seat's own count of 26 is the right one and is used above).
8. **Slow tests.** No simulation test was added or changed, so `scripts/slow-tests.sh` was not run.

## Engine files after the ticket

| File | Lines |
|---|---|
| engine.rs | 293 |
| engine/action.rs | 542 |
| engine/attack.rs | 33 |
| engine/cast.rs | 209 |
| engine/concentration.rs | 98 |
| engine/damage.rs | 148 |
| engine/delayed.rs | 183 |
| engine/duration.rs | 268 |
| engine/movement.rs | 244 |
| engine/reaction.rs | 332 |
| engine/repeat_save.rs | 200 |
| engine/resolve.rs | 522 |
| engine/rolls.rs | 390 |
| engine/scaling.rs | 366 |
| engine/summoned.rs | 172 |
| engine/turn.rs | 439 |
| engine/zone.rs | 637 |
| engine/tests.rs | 1,208 |
| engine/tests/*.rs | 7,437 (total of tests.rs and tests/ is 8,645) |
