---
id: 230
title: Build the grapple effect
type: task
mode: AFK
blocked_by: [182]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T10:31:45Z
---

## Question

Build the `grapple` effect as 182 decided: the effect, the loader checks, the instance mark, landing and ending, the Escape step's Disadvantage, the planner, the `Grapples` feature, the ADR 0005 bullets and the skill's intake text. No fixture changes and no regen.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [182 Grapples landed by attacks](182-grapples-landed-by-attacks.md) (Answer; report: ../assets/182-grapples-landed-by-attacks-report.md).

## Answer

The `grapple` effect is built as [182](182-grapples-landed-by-attacks.md) decided: the effect, loader checks, instance mark, landing and ending, the Escape step's Disadvantage, the planner, the `Grapples` feature, the ADR 0005 bullets and the skill's intake text. No shipped entry uses it yet, so there is no fixture change, regen, epoch or vintage step. [231](231-switch-the-srd-grapplers.md) switches the SRD grapplers.

Known limits are in ADR 0005. One matters for 231: the planner values a multi-target save with `holds` as grappling every target, and the Water Elemental's Whelm will have `holds: 2`. The engine still lands no more than `holds`.

Excluded: swallowed creatures ([232](232-swallowed-creatures.md)) and ability check Disadvantage on Escape ([233](233-ability-check-disadvantage-on-escape.md)).

Report: [230 report](../assets/230-build-the-grapple-effect-report.md).
