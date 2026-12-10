---
id: 060
title: Round durations after the source leaves initiative
type: task
mode: AFK
status: closed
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

Fixed. Each source tick in `tick_source_rounds` now also moves `started_round` on by one for the modifier or condition it ticks, so `started_round + remaining` stays the round it was applied plus its original N, and a source that leaves the order (live `bench remove`) no longer shortens it. No new field: `lapsed` is the only reader, and it ignores `started_round` while the source is in the order. A test reproduced the early end first (round 3 instead of 4). Batch never removes a source, so the regenerated curve, spell panel and spell lift table moved only in `engine_version`. Engine 0.1.73; ADR 0005 and CHANGELOG updated. Decision report: [../assets/060-round-durations-after-the-source-leaves-initiative-report.md](../assets/060-round-durations-after-the-source-leaves-initiative-report.md).

Timing: wall 38m, active 38m, user 0s, wait 0s, blocked 0s | implement 3m, audit 23m (2 rounds), implement-regen 11m | tools 57 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 134k | cost $1.60 sonnet-5-5 + $0.01 haiku-5-5
