---
id: 124
title: Add an end-to-end batch test of the movable-zone re-pick
type: task
mode: AFK
status: closed
blocked_by: [086]
claimed: false
---

## Question

Add an end-to-end batch test of the movable-zone re-pick once zone planning (086) lands. Until then the batch planner values a zone cast at nothing, so no batch fight exercises `move_zones` and 110 covers the re-pick by engine and tactics tests only. The test should run a batch fight where the caster casts a `move: with_caster` zone, then check that from the caster's second turn the roster re-picks at turn start, ties keep current members, and a roster change logs `zone_move`.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [110 Build movable zones](110-build-movable-zones.md); its report, [../assets/110-build-movable-zones-report.md](../assets/110-build-movable-zones-report.md), lists the gap under Known limits.
- Test only; no baseline regen.

## Resolution

Added `bench-core/tests/movable_zone_repick.rs`: two `replay_fight` tests where an ogre casts a `move: with_caster` zone. The re-pick runs at the caster's turn start, never on the cast turn, logs `zone_move` plus `zone_leave`/`enter` on a roster change, and a stable roster logs no `zone_move`. The explicit keep-current tie-break cannot be reached through a fight (the hit-point fraction already favours wounded members), so a unit test in `engine/tests/zones.rs` pins it. No engine defect found. Report: [../assets/124-add-an-end-to-end-batch-test-of-the-movable-zone-re-pick-report.md](../assets/124-add-an-end-to-end-batch-test-of-the-movable-zone-re-pick-report.md).

Timing: wall 9m, active 8m, user 0s, wait 46s, blocked 0s | implement 6m, audit 2m (1 round) | tools 55 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 144k | cost $1.82 sonnet-5-5 + $0.01 haiku-5-5
