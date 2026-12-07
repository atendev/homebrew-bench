---
id: 032
title: Batch targets up to a spell's cap
type: grilling
mode: HITL
status: open
blocked_by: [031]
claimed: false
---

## Question

Should batch fill a spell's targets up to its cap, and how? Surfaced by [Target caps on non-attack spells](021-target-caps-on-non-attack-spells.md), which left batch plans at one id per open-effect spell. Blocked by Build spell target caps.

## Notes

- Skills: `domain-modeling`, `grilling`.
- Today `plan_for`, `modifier_plan` and `heal_plan` each put one id in `targets`, so a capped spell such as Bless or Haste is measured on one creature in batch. [Build spell target caps](031-build-spell-target-caps.md) enforces the cap but leaves that alone, so it changes no batch number.
- Filling targets up to the cap is a policy decision: who gets the extra targets, whether the best-valued ally comes first, and whether it moves the curve, the panel and the spell baseline. It needs its own gate and regeneration.
- Decision report of the source ticket: [../assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
