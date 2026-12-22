---
id: 106
title: "Last repeat and summon touches outside hooks"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Ticket 068 moved the repeat and summon feature logic behind hooks but left three touches outside them: the summon vanish in `die_outright`, the turn-start arm in `repeat_save.rs` (about line 313), and the `pre_cast_spell` repeat touch in `cast.rs` (about line 53). Move each behind the matching hook, or say in the report why one must stay.

## Done when

- [x] The three touches sit behind hooks in `engine/hooks.rs`, or the report names why not.
- [x] Equality pass on all three tables and a canary sample passes.
- [x] Tests unchanged and pass.
- [x] Live journey passes.

## Notes

Skills: tdd, deslop, verify-homebrew-bench. Source: [068 report](../assets/068-feature-hooks-for-casts-and-damage-report.md). Baseline moves no numbers, no regen.

## Resolution

All three touches now sit behind hooks: the summon vanish behind `ON_DIES_OUTRIGHT`, the pre-cast arming behind `ON_PRE_CAST`, and the turn-end arming moved into `repeat::on_turn_end` (it was already in a turn hook, in `repeat_save.rs`). Hook order is unchanged. Equality on panel, curve and lift is byte-identical, the canary sample and 1148 tests pass, and the live journey replays clean. Report: [106 report](../assets/106-last-repeat-and-summon-touches-outside-hooks-report.md).

Timing: wall 13m, active 12m, user 0s, wait 41s, blocked 0s | implement 11m, audit 1m (1 round) | tools 28 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 98k | cost $0.81 sonnet-5-5 + $0.01 haiku-5-5
