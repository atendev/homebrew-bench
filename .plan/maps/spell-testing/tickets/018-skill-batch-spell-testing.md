---
id: 018
title: "Skill: batch spell testing"
type: task
mode: AFK
status: closed
blocked_by: [010, 017]
claimed: false
---

## Question

Write the agent steps for testing a homebrew spell in batch ([ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md), [ADR 0021](../../../../docs/adr/0021-homebrew-spell-entries-written-by-the-agent.md)) into the `homebrew-bench` skill.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`.
- After intake: resolve clauses through the assumptions file, run `bench batch --test-spell <id> --spell <file>`, and read the report: placement, neighbours, "level with", thin data, "never cast", "not measured", stale baseline.
- Honest output rules from `SKILL.md` apply. Never turn placement into a pass or fail.
- Point `SKILL.md` at the new steps for a pasted spell, beside the monster flow.

## Resolution

The `homebrew-bench` skill now tests a pasted homebrew spell in batch. A new `references/spell-batch.md` starts from an entry the user confirmed through spell intake and works three steps: settle every clause through the assumptions file, run `bench batch --test-spell <id> --spell <file>`, and report. The report step covers warnings and what the numbers leave out, scope, each row's lift and casualty change with intervals, placement, neighbours, "level with", "reads like level N", thin data, "never cast", "not measured", stale baseline and panel, and samples. Placement ranks and never passes or fails. `SKILL.md` routes a pasted spell to intake then spell batch, and `spell-intake.md` points on to it. Docs only, no engine change or version bump.

Council APPROVE at round 3 (claude 9, gemini 9, gpt 9). Decisions: [report](../assets/018-skill-batch-spell-testing-report.md).

Timing: wall 11m, active 8m, user 0s, wait 2m, blocked 0s | implement 4m, audit 5m (3 rounds) | tools 100 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 162k | cost $2.97 sonnet-5-5 + $0.01 haiku-5-5
