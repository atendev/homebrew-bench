---
id: 124
title: Add an end-to-end batch test of the movable-zone re-pick
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
