---
id: 040
title: Live pre-cast at start
type: task
mode: AFK
status: closed
blocked_by: [039]
claimed: true
---

## Question

Build the live pre-cast decided in [Casts before an encounter](024-casts-before-an-encounter.md): a pre-cast at `bench start` for `long` spells. Blocked by Batch pre-cast for long spells. Until this ships, the `bench start` refusal of `long` casts stays.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Matches the batch pre-cast in [Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md): the spell finishes just before initiative and its lasting effects start at round 1.
- Settle two things the source ticket deferred: the monster declaration format, and how PC targets are picked.
- The live build amends ADR 0022.
- Decision report of the source ticket: [../assets/024-casts-before-an-encounter-report.md](../assets/024-casts-before-an-encounter-report.md).

## Resolution

`bench start --pre-cast <caster>:<spell>[@<slot>][:<target>,<target>]`, repeatable, casts a `long` spell once initiative is rolled, so its lasting effects are up at round 1, as in batch (engine 0.1.59, ADR 0022 and 0024).

- **Monsters** declare with the same flag as PCs. There is no stat block field, because having time to prepare is a fact about the encounter.
- **Targets** are named by the user, on the caster's side, with no repeats and within the count. A self-only entry takes none, and an entry that carries no effect needs none.

Decision report: [../assets/040-live-pre-cast-at-start-report.md](../assets/040-live-pre-cast-at-start-report.md). Skill docs are ticket 041.

Timing: wall 1h00m, active 55m, user 0s, wait 4m, blocked 0s | setup 36s, implement 41m, audit 11m (4 rounds), fix 5m | tools 239 (9 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 156k | cost $5.17 sonnet-5-5 + $0.02 haiku-5-5
