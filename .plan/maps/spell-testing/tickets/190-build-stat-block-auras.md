---
id: 190
title: Build stat block auras
type: task
mode: AFK
status: open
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
