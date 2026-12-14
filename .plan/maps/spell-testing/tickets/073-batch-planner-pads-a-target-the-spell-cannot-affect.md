---
id: 073
title: Batch planner pads a target the spell cannot affect
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Make the batch target fill skip a target a spell's creature-type limit rules out. Hold Person affects only humanoids, but the planner does not read that limit, so after [Build batch target fill](050-build-batch-target-fill.md) it can pad an undead foe into the target list.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Found by the build of 050. Read the "known limits" and the test-coverage row in its decision report first: [../assets/050-build-batch-target-fill-report.md](../assets/050-build-batch-target-fill-report.md). Condition immunity is already read; the creature-type limit is not.
- Reproduce it with a test first: a Hold Person plan against a party-vs-undead cell must not list the undead target.
- Regenerate baselines only if a cell moves. The engine version moves; check whether the policy version must too (a change in which targets a plan lists can move numbers). Diff every moved cell and report win changes with real up and down counts.
- Regen ticket: do not batch it with another regen ticket. Use `nice -n 19` and `--threads 4` or lower.

## Resolution

The planner now reads a saving throw's `creature_type_gate`, the field the data already carried and nothing read. `SavingThrow::reaches(creature_type)` (case ignored) is the one predicate. The engine skips the save on a creature of another type and logs a `no_effect` event, and `plan_for` drops a target when every effect of the ability (a cast's own counted) is a save that leaves the target's type out, so a plan never starts with or pads in a target the cast would skip. `hold-person` carries `["humanoid"]` in place of its prose clause. Policy v12, engine 0.1.76; baselines regenerated.

Regen: curve 620 cells, 77 moved, party wins up 11, down 57, equal 9, 0 band changes (largest CR 7 level 4, 0.3017 to 0.2317); panel membership changed at levels 5 and 7, 51 kept members, 1 up, 1 down, 49 equal; spell lift 355 rows, 106 moved, measured 230 to 229, never_cast 78 to 79, of 225 rows measured both times lift up 15, down 33, same 177. Known limit: only `plan_for` filters its target list; Area, modifier and heal plans do not, though no data entry carries a gate there (ADR 0023).

Council auto two-seat, `COUNCIL APPROVE | round 2 | claude 8 | gemini 9 | gpt skipped`. Report: [../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md](../assets/073-batch-planner-pads-a-target-the-spell-cannot-affect-report.md).

Timing: wall 1h34m, active 1h29m, user 0s, wait 5m, blocked 0s | implement 1h20m, audit 13m (2 rounds) | tools 142 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 144k | cost $3.87 sonnet-5-5 + $0.01 haiku-5-5
