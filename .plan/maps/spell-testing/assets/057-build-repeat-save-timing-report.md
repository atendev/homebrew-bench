# Decision report: Build repeat save timing

Auto mode. The design questions were already settled by [Repeat save timing](../tickets/054-repeat-save-timing.md) (its report: [054-repeat-save-timing-report.md](054-repeat-save-timing-report.md)). This build followed its ten decisions and build notes. No grilling ran here.

## What was built

- `settings.end_of_turn_repeat_saves`, default off and skipped from serialization when false. `bench start`, the live start spec and batch encounters set it.
- `finish_turn` runs the repeat-save pass for an Active bearer after `end_of_turn` and `decrement_durations`, before the one `fire_on_end` batch. `start_next_turn` runs the pass only with the flag off.
- CONTEXT.md "Repeat save", ADR 0005, the live-mode and spell-intake references and the CHANGELOG.
- Engine 0.1.58. The three baselines were regenerated. Only `engine_version` changed, and no cell moved, as forecast.
- `cargo test --workspace`: 723 pass, 0 fail.

## Build decisions

### 1. How the turn-end pass hands over the modifiers it ends

- Question: `process_repeat_saves` fired `on_end` itself, but decision 4 of 054 needs one batch at turn end.
- Options: pass the expired list into the function; return the ended modifiers and let each caller fire them.
- Choice: return them. Callers fire through a new `fire_ended`, which also replaced two identical blocks in `start_next_turn`.
- Made by: implementer.

### 2. Older live tests

- Question: the test `spec()` sets the new flag, so two older live tests no longer reached their save.
- Options: leave the flag off in `spec()`; add a second end-turn to the two tests.
- Choice: a second end-turn, so the live tests run with the settings `bench start` uses.
- Made by: implementer.

### 3. A test beyond the build notes

- Question: does an `until_save` instance landed by an expiry's `on_end` at the bearer's turn end roll in that same turn end?
- Choice: no, it waits for the next turn end. This is decision 5 of 054 (expiries, then saves, then landings), now covered by a test.
- Made by: implementer.

## Audit

Council audit, auto mode with all three seats.

APPROVE in round 1: Claude 8, Gemini 8, GPT 9. No blocking problem, and no problem was raised by two seats.

### Minor problems declined

- Gemini seat: the DC 10 test uses one condition, so it does not itself show conditions-only or one roll per instance at turn end. Declined. The flag only picks the hook. Both hooks call the same `process_repeat_saves`.
- Gemini seat: the ordering test's `on_end` rolls no dice, so it shows event order and not draw order. Declined. The save pass writes the stream back to `state.rng` before `fire_ended` reads it (`engine.rs:2489`, `engine.rs:2544`), so the draws follow the call order in `finish_turn`.

- Claude seat: the ordering test asserts a `recharge` event without checking whose it is. Declined. The only `recharge` event comes from the recharge roll of the creature starting its turn. In the fixture the turn passes from `pc` to `dragon`, which holds the `wing` action that recharges, so the event is the next creature's.
- Claude seat: the baseline and lockfile changes were outside the diff it was given. Declined. `git diff -U0 2e2b262 -- data/baseline` shows one changed line per file, `engine_version` 0.1.57 to 0.1.58, and `Cargo.lock` has two changed lines.

## Gates

- Commit gate: skipped, as the master directed. The work was committed without asking; the master merges.
- CI: skipped, as the master directed.
