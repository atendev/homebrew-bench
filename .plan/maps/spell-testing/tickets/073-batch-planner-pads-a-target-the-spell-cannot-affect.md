---
id: 073
title: Batch planner pads a target the spell cannot affect
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
