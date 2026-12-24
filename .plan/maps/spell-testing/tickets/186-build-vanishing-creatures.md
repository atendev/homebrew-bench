---
id: 186
title: Build vanishing creatures
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Add the `vanishes {creature_types?}` effect, so a creature that cannot come back leaves the fight without dying.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [156 Creatures that leave the fight](156-creatures-that-leave-the-fight.md) (report: ../assets/156-creatures-that-leave-the-fight-report.md); see its Resolution.
- Scope: the effect with its loader and schema rules, the widened `Vanished` state, the `prune` fix with its rules vintage step, the planner rule, log and digest text, a heal test, the ADR 0005 bullet, the ADR 0026 amendment line, `CONTEXT.md`, and the intake rule in the homebrew-bench skill.
- No shipped entry uses it, so no regen. Repeat the search for `summon` templates with a self-origin zone first; if one exists, bump `RULES_EPOCH`. Check with `bench baseline verify --sample 40 --threads 4`.
