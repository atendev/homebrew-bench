---
id: 137
title: Build split casts and cantrip tier scaling
type: task
mode: AFK
blocked_by: []
---

## Question

Build 104's decision: `per_tier` on `ScalingRule` for level-0 entries, `split: true` casts (effect i resolves against its own target id), caster-aware count checks, cast card tier table, the planner's greedy spread, and the Eldritch Blast, Scorching Ray and Magic Missile entries (the last two become split casts). Add a new ADR and the CONTEXT terms.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [104 Eldritch Blast multi-beam targeting](104-eldritch-blast-multi-beam-targeting.md) (report: ../assets/104-eldritch-blast-multi-beam-targeting-report.md) (Build).
- Regen ticket: the regen is wide (curve, panel and lift rows, see below), so get the user's OK first. Run curve, then panel, then spells. Never run beside another regen ticket.

## After the engine overhaul

- The standard caster casts Magic Missile and Scorching Ray (`data/party/standard-spells.json`), so changing them stales curve, panel and lift rows widely.
- 104's "damage effects never carry riders" is no longer true for `spell_damage` marks.

## Resolution

<Filled in at close: the decision and the reason for it.>
