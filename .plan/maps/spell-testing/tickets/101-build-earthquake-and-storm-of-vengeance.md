---
id: 101
title: Build Earthquake and Storm of Vengeance
type: task
mode: AFK
status: closed
blocked_by: [100, 086]
claimed: false
---

## Question

Build the planner value of caster-turn moments from 082 (expected net value on caster turns within `BUFF_HORIZON`, weighted by the chance concentration holds; `pick: N` valued on the smaller of N and the opponents in the cast pick; `break_concentration` valued at zero as a known bias), a policy bump, and the Earthquake entry (placed zone, sphere 100, `appear` and `source_end_turn`, Dex save, Prone plus `break_concentration`) and Storm of Vengeance entry (five zones on one roster, turns 2 to 10 as listed in 082). Entry notes record that area picks read both as large (4) and that the turn-3 Lightning past the horizon is a known undervalue.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

Built. Batch now sums a cast's zones over one roster, counts `appear` and caster-turn moments once per caster turn within the buff horizon (weighted by concentration keep), and values a `pick: N` zone on the first N opponents; `break_concentration` stays at zero. Policy v20, engine 0.1.112, Earthquake and Storm of Vengeance added, ADR 0025 and 0028 updated. All three baselines regenerated once: apart from stamps, every existing curve cell, panel level and spell row is unchanged. New rows: Earthquake reads 0 win lift from one cast, and Storm of Vengeance reads `never_cast`. 1459 tests pass. Council (two-seat): approve in round 2, claude 8, gemini 8. Report: [../assets/101-build-earthquake-and-storm-of-vengeance-report.md](../assets/101-build-earthquake-and-storm-of-vengeance-report.md).

Timing: wall 58m, active 58m, user 0s, wait 30s, blocked 0s | setup 1m, implement 48m, audit 3m (2 rounds), gate 5m | tools 80 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 195k | cost $1.96 sonnet-5-6 + $0.02 haiku-5-5
