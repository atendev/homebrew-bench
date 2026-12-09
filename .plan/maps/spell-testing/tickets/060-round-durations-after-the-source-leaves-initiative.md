---
id: 060
title: Round durations after the source leaves initiative
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Fix `rounds: N` durations on modifiers and conditions so that, when the source leaves initiative, they end at `started_round` plus N as ADR 0005 says, not earlier.

## Notes

- Skills: `tdd`, `code-review`.
- Found while building [Build delayed spell effects](030-build-delayed-spell-effects.md). Read from the code, not reproduced: `tick_source_rounds` lowers the count, and `expire_long_durations` adds what is left to `started_round`, so a duration ends early once its source has counted a turn and then left the order. Reproduce it with a test first.
- Delayed effects had the same shape and now store `PendingDelayed.fallback_round`.
- If the fix changes how fights play out, regenerate the baseline tables.

## Resolution

<Filled in at close: the decision and the reason for it.>
