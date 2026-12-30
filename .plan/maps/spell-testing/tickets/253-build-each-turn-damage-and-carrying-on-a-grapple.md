---
id: 253
title: Build each-turn damage and carrying on a grapple
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T20:06:39Z
---

## Question

Build `each_turn` and `carries` on `grapple` as 232 decided, with the tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [232](232-swallowed-creatures.md), "Tickets to add" item 1 (report: ../assets/232-swallowed-creatures-report.md).
- No regen.

## Answer

**`grapple` takes `each_turn: {at, damage}` and `carries`, as 232 decided.** A tick is one `damage` effect at the grappler's turn start or end, or the held creature's turn start, the latter also for a skipped dying or Stable creature. With `carries`, a move or push of the grappler brings the held creature along at its new bands. The planner counts the ticks while the target has not escaped, and an escape counts the damage it stops over two rounds. No shipped entry has the new keys, so no epoch or regen: `bench baseline verify --sample 40 --threads 4` verified all 120 sampled rows. No new test runs over 10 s.

Excluded: the swallow effect (its own ticket), suffocation, and switching the SRD stat blocks to the new keys (the SRD switch ticket).

Report: [253 report](../assets/253-build-each-turn-damage-and-carrying-on-a-grapple-report.md).
