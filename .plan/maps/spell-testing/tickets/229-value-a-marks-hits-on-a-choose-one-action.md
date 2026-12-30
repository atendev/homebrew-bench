---
id: 229
title: Value a mark's hits on a choose_one Action
type: task
mode: AFK
blocked_by: [150]
---

## Question

The batch valuation of a Hex or Hunter's Mark reads no rider hits from a `choose_one` Action, so the mark is undervalued for a creature whose attacks sit behind a choice. Count the hits of the option the Action plan picks.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [150 Value a mark across every target the Action plan hits](150-value-a-mark-across-every-target-the-action-plan-hits.md) (report: ../assets/150-value-a-mark-across-every-target-the-action-plan-hits-report.md, decision 6). The behaviour is older than 150.
- Prefer the `marks` feature epoch over a `POLICY_VERSION` bump.
