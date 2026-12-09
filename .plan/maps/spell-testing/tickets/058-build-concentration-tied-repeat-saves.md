---
id: 058
title: Build concentration-tied repeat saves
type: task
mode: AFK
status: closed
blocked_by: [053]
claimed: true
---

## Question

Build the `concentration` flag on `until_save` decided in [Durations that end on concentration loss or a repeat save](055-durations-that-end-on-concentration-loss-or-a-repeat-save.md).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The decisions and build notes are in the Resolution of [Durations that end on concentration loss or a repeat save](055-durations-that-end-on-concentration-loss-or-a-repeat-save.md). Follow them.
- Regenerate baselines with `--threads 4` or lower and diff every cell.
- Decision report of the source ticket: [../assets/055-durations-end-on-concentration-or-repeat-save-report.md](../assets/055-durations-end-on-concentration-or-repeat-save-report.md).

## Resolution

Built as decided in the source ticket. `until_save` gains `concentration: bool` (default false, skipped when false). `Duration::held_by_concentration()` is the one predicate at every site that asks whether concentration holds an instance; tactics' opponent-condition test is unchanged. A spell entry with `concentration: false` that holds the flag anywhere in its effects (nested lists, `on_end`, `delayed`) is refused at load, and stat block actions may use it. 15 tests cover each build note. Engine 0.1.64. All three baselines moved only in `engine_version`: no cell moved, as forecast. Full `cargo test`: 788 pass. Council round 1 APPROVE (claude 9, gemini 8, gpt 9; 2 minor problems declined). Decision report: [../assets/058-build-concentration-tied-repeat-saves-report.md](../assets/058-build-concentration-tied-repeat-saves-report.md).

Timing: wall 1h16m, active 52m, user 0s, wait 0s, blocked 0s | setup 33s, implement 48m, audit 2m (1 round) | tools 130 (3 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 154k | cost $3.05 sonnet-5-5 + $0.01 haiku-5-5
