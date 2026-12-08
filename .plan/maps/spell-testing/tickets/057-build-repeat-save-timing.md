---
id: 057
title: Build repeat save timing
type: task
mode: AFK
status: closed
blocked_by: [053]
claimed: false
---

## Question

Build the end-of-turn repeat saves decided in [Repeat save timing](054-repeat-save-timing.md), behind a new `settings.end_of_turn_repeat_saves`. Blocked by Build repeat saves, because both edit the repeat-save path and the `on_end` batch.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The ten decisions and the build notes are in the Resolution of [Repeat save timing](054-repeat-save-timing.md). Follow them.
- Regenerate only what the engine version and settings change require, with `--threads 4` or lower, and diff every cell. The forecast is that no baseline cell moves. If one moves, name it.
- Decision report of the source ticket: [../assets/054-repeat-save-timing-report.md](../assets/054-repeat-save-timing-report.md).

## Resolution

Built as decided. With `settings.end_of_turn_repeat_saves`, an Active bearer rolls its `until_save` repeat saves in `finish_turn`, after that turn's expiries and before the one `on_end` batch. With the flag off, the roll stays at the start of the turn. `bench start`, the live start spec and batch encounters set the flag. Engine 0.1.58; the regenerated baselines changed only `engine_version`, so no cell moved. `cargo test --workspace`: 723 pass.

Decision report: [../assets/057-build-repeat-save-timing-report.md](../assets/057-build-repeat-save-timing-report.md).

Timing: wall 51m, active 50m, user 0s, wait 1m, blocked 0s | implement 45m, audit 3m (1 round), record 2m | tools 128 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 147k | cost $2.79 sonnet-5-5 + $0.01 haiku-5-5
