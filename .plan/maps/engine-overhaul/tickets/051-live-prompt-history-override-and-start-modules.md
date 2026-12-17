---
id: 051
title: "live.rs: prompt, history, override and start modules"
type: task
mode: AFK
status: closed
blocked_by: [050]
---

## Question

Finish splitting `live.rs`, then remove two small wastes the audit found there.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Prompts and `run_engine` | 850-1080 | `live/prompt.rs` |
| History: execute, replay, undo, fold, `write_entry` | 496-687 | `live/history.rs` |
| Override arm | 741-817 | `live/overrides.rs` |
| `start` | 321-493 | `live/start.rs` |

## Done when

- [ ] `live.rs` is the root only: about 300 lines or fewer. The moves are their own commits.
- [ ] The loop that turns events into log lines exists once, as `Applied::push_events`. It has four copies today (812-815, 918-921, 1240-1243, 1268-1271).
- [ ] `run_engine` (897) calls `step_events` and no longer computes and discards `engine::step`'s full-state digest.
- [ ] The committed-save replay tests pass with unchanged hashes, and the verification skill's live journey passes with identical log text.

## Notes

- Skills: `tdd` for the two logic changes, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (live table and its "also" list).
- `override` is a reserved word in Rust, so the module cannot have that name. Hence `overrides.rs`.
- `start` already calls `encounter::build` after ticket 007.
- The `step_events` change must not alter any recorded hash. The replay tests prove it.
- Baseline: none. Live mode only.

## Resolution

`live.rs` now holds the root only (324 lines). The `start`, `history`, `overrides` and `prompt` modules moved out in four commits. `Applied::push_events` replaces the four event-to-log-line loops. `run_engine` calls `step_events`; a same-tree journey shows identical log text, state hashes and replay. All bench-core and bench tests pass. Council single-mode: APPROVE 8 in round 2. Report: `assets/051-live-prompt-history-override-and-start-modules-report.md`.


Timing: wall 13m, active 13m, user 0s, wait 0s, blocked 0s | setup 11m, audit 1m (1 round) | tools 54 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 123k | cost $1.54 sonnet-5-5 + $0.01 haiku-5-5
