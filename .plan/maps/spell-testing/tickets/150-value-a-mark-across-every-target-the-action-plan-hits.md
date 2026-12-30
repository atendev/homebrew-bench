---
id: 150
title: Value a mark across every target the Action plan hits
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T08:18:26Z
---

## Question

Change the batch valuation of a Hex or Hunter's Mark so the mark's rider is valued across every target the Action plan hits, not only the top-ranked opponent. 133 builds the top-opponent-only valuation and records it as a known bias in ADR 0031. Remove that bias and update ADR 0031's known biases.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [133 Build on-hit damage riders](133-build-on-hit-damage-riders.md) (report: ../assets/133-build-on-hit-damage-riders-report.md) (Surfaced).
- Prefer a marks feature epoch over a `POLICY_VERSION` bump. This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md).
- 133 also surfaced "move a mark after its target drops"; that is [135 Move a Hex or Hunter's Mark mark](135-move-a-hex-or-hunters-mark-mark.md), already open.

## After the engine overhaul

The regen moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). A marks feature epoch is enough if the change stays inside marks (ADR 0036).

## Resolution

<Filled in at close: the decision and the reason for it.>
