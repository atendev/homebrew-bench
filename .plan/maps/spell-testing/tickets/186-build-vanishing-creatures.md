---
id: 186
title: Build vanishing creatures
type: task
mode: AFK
status: closed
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

## Resolution

Built. `{"vanishes": {"creature_types": [...]}}` sends a creature out of the fight as `Vanished`, ending what a death ends. It loads only where `dies` may sit, and the planner values a list that removes the target at its Hit Points once. The `prune` fix and the heal rule for vanished summons take the new `Departures` rules vintage. Engine 0.1.96; no epoch bump and no regen. Report: [186 report](../assets/186-build-vanishing-creatures-report.md).

Note for Build Divine Word (153): order `on_failure` as the bands, then `vanishes`.

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | implement 16m, audit 1m (1 round) | tools 57 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 157k | cost $1.40 sonnet-5-6 + $0.01 haiku-5-5
