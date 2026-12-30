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

See Answer.

## Answer

A mark is now valued on whichever creature the caster's Action plan goes at, not only the top-ranked opponent. The plan read is the strike with the most expected damage this round; summon, zone and buff plans are not read because they sum later rounds. When no strike reaches anyone, the old top-ranked valuation applies. A mark still sits on one creature, so hits on other targets add nothing. A new `marks` feature epoch (1) stales the rows that use a mark; [223](223-regenerate-the-baselines-for-the-concentration-estimate.md) regenerates them. ADR 0031 drops the bias; ADR 0012 and 0036 are updated.

Excluded: summing hits across targets (the mark has one bearer), a `POLICY_VERSION` bump, a regen, and a rules vintage step. A `choose_one` Action still reads no rider hits, as before this ticket. Report: [assets](../assets/150-value-a-mark-across-every-target-the-action-plan-hits-report.md).
