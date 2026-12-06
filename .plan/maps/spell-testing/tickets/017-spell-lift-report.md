---
id: 017
title: Spell lift report
type: task
mode: AFK
status: closed
blocked_by: [011, 016]
claimed: false
---

## Question

Build the batch report for a tested spell from [Spell value metric](001-spell-value-metric.md) ([ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md)): placement among same-level SRD spells, row by row.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Per row: the spell's percentile among same-level SRD spells by mean lift, its nearest neighbours by name, and the single-monster and group columns. Neighbours whose intervals overlap read "level with". No pass or fail.
- A row with fewer than three modeled SRD spells is thin data and gets no percentile.
- "Reads like level N" appears only when the spell falls outside its own level's SRD range.
- Damage or healing per cast is shown ungraded.
- The report says batch measures the spell as a party tool only, and that monster testing and live mode cover the other side.
- Stale spell baseline flagged. Homebrew entry fingerprints and clause resolutions shown, as from [Batch homebrew clause resolution](../../../tickets/011-batch-homebrew-clause-resolution.md).
- Both the JSON envelope and the text report.

## Resolution

`bench batch --test-spell` now writes the batch report as JSON and `report.txt` (engine 0.1.48).

- Each measured row is placed against the spell baseline's same-level SRD spells at the same party and cast level: mid-rank percentile by mean lift, up to two nearest neighbours a side read above, level with (95% intervals overlap) or below, with single-monster and group columns. No pass or fail.
- Fewer than three measured peers is thin data with no percentile.
- "Reads like level N" appears only on a headline or cantrip row outside its own level's SRD range; the search goes one direction and the report says when no higher or lower level holds it.
- Per-cast damage and healing are ungraded. The report states the party-tool-only scope, flags a stale spell baseline, and shows homebrew fingerprints and clause resolutions.
- Details in ADR 0020 "Report, as built" and the [decision report](../assets/017-spell-lift-report-report.md). Skill docs are [Skill: batch spell testing](018-skill-batch-spell-testing.md).
- Audit: council APPROVE in round 1 (claude 8, gemini 9, gpt 9). 654 tests pass, 1 ignored.

Timing: wall 1h23m, active 1h20m, user 0s, wait 1m, blocked 0s | setup 41s, implement 1h17m, audit 3m (1 round), handoff 1m | tools 151 (30 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 162k | cost $5.44 sonnet-5-5 + $0.02 haiku-5-5
