---
id: 057
title: Build repeat save timing
type: task
mode: AFK
status: open
blocked_by: [053]
claimed: true
---

## Question

Build the end-of-turn repeat saves decided in [Repeat save timing](054-repeat-save-timing.md), behind a new `settings.end_of_turn_repeat_saves`. Blocked by Build repeat saves, because both edit the repeat-save path and the `on_end` batch.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The ten decisions and the build notes are in the Resolution of [Repeat save timing](054-repeat-save-timing.md). Follow them.
- Regenerate only what the engine version and settings change require, with `--threads 4` or lower, and diff every cell. The forecast is that no baseline cell moves. If one moves, name it.
- Decision report of the source ticket: [../assets/054-repeat-save-timing-report.md](../assets/054-repeat-save-timing-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-repeat-save-timing-auto-mode`, base `2e2b262`, code at `6db9b20` (`wip: engine 0.1.58 baselines`, on top of `f04bb7c`).

**Done.** All of the 054 build notes: the flag, `finish_turn` hook, tests, CONTEXT.md, ADR 0005, both skill references, CHANGELOG, engine 0.1.58, three baselines regenerated (only `engine_version` changed, no cell moved). `cargo test --workspace`: 723 pass, 0 fail.

**Choices to put in the report.** `process_repeat_saves` now returns the ended modifiers and callers fire them through a new `fire_ended`, which also replaced two identical blocks in `start_next_turn`. Two older live tests need a second end-turn because the test `spec()` sets the flag. One extra test: an `until_save` instance landed by an expiry's `on_end` waits for the next turn end.

**Left, in order.**
1. Council audit (0 rounds run; five available).
2. Report at `../assets/057-build-repeat-save-timing-report.md`.
3. Resolution, `status: closed`, `claimed: false`, delete this section, `wf-time.py close`, commit, push, return DONE with the Decision line and Surfaced list. Leave map.md to the master.

**Read first.** The 054 ticket Resolution, then `git diff 2e2b262 -- bench-core/src docs CONTEXT.md .agents`.

context-check last read OK 143k; handed off before the audit because it would not fit.
