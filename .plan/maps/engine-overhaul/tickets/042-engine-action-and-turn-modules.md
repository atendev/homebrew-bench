---
id: 042
title: "engine.rs: action and turn modules"
type: task
mode: AFK
status: closed
blocked_by: [041]
---

## Question

Move the last two clusters out of `engine.rs`, leaving only the API facade and the kernel in the root. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Action entry | 340-720, 1899-2046 | `engine/action.rs` |
| Turn lifecycle | 181-246, 1314-1330, 2632-2673, 2750-2862, 3022-3105, 3274-3397 | `engine/turn.rs` |
| API facade (`step`, `step_events`) | 1-287 | stays |
| Kernel, plus `book_of` at 1793 | 4130-4176 | stays |

## Done when

- [x] `engine.rs` holds only the facade, the kernel and the `mod` lines: about 600 lines or fewer.
- [x] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [x] Test names and pass count are unchanged.
- [x] Equality pass on all three tables, and the verification skill's live journey passes.
- [x] The report lists every engine file with its line count.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table, last steps).
- `resolve_action` (340-452) moves whole. Ticket 044 splits it.
- After this ticket the engine's files are stable enough for the seam tickets that touch them (059, 061, 062, 064, 065).
- Baseline: moves no numbers. No regen.

## Resolution

Action and turn clusters moved whole into `engine/action.rs` (542 lines) and `engine/turn.rs` (439 lines). `engine.rs` went from 1,264 to 293 lines and keeps the facade, `book_of` and the kernel. Only visibility words, headers and `mod`/`use` lines changed. 1,159 tests pass, all three tables are byte-identical at `--fights 1`, and the live journey passes. Report: [042 report](../assets/042-engine-action-and-turn-modules-report.md).

Timing: wall 16m, active 16m, user 0s, wait 0s, blocked 0s | setup 16m | tools 36 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.95 sonnet-5-5 + $0.01 haiku-5-5
