---
id: 190
title: Build stat block auras
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Let a trait carry the `zone` effect as an always-on aura, per 180's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [180 Stat block auras that act at the start of a turn](180-stat-block-auras-that-act-at-the-start-of-a-turn.md) (report: ../assets/180-stat-block-auras-that-act-at-the-start-of-a-turn-report.md); see its Resolution.
- Scope: the loader rules, registration when a creature joins, the per-bearer record, the `until_start_of_next_turn` duration, aura immunity, `while_able` and `needs_sight`, the ADR 0025 section and ADR 0005 bullet, and the monster intake text with the moment table. No fixture changes. The tests are listed under "Tickets to add" in the Resolution.
- No regen, vintage step or epoch bump. Check with `bench baseline status` and `bench baseline verify --sample 40 --threads 4`.

## Resolution

Built as 180 settled it: a `zone` effect on a `traits` entry is an always-on aura, raised when its bearer joins (start, `bench add`, summon), with a per-bearer once-per-turn record, `until_start_of_next_turn`, aura immunity, `while_able` and `needs_sight`. ADR 0025 and ADR 0005 and the intake text are updated. No fixture changes and no regen; the SRD entries switch in 191. `immunity_after_success: true` is now refused outside an aura's direct save, so 159 must widen it for repeating spells. Report: ../assets/190-build-stat-block-auras-report.md.

Timing: wall 39m, active 38m, user 0s, wait 0s, blocked 0s | setup 33m, audit 3m (2 rounds), fix 1m | tools 84 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 186k | cost $2.24 sonnet-5-6 + $0.02 haiku-5-5
