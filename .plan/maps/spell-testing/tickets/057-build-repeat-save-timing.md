---
id: 057
title: Build repeat save timing
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
