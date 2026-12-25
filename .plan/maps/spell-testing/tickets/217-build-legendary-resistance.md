---
id: 217
title: Build Legendary Resistance
type: task
mode: AFK
status: open
blocked_by: [216]
claimed: false
---

## Question

Build the `legendary_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, the resistance window, the batch spend rule, the planner credit, the ADR and the intake rule.

Tests:

- each kind of save in the decision, and a Counterspell against a holder;
- two holders in one area;
- a 3-use creature that keeps its uses against three cantrips;
- a condition the holder is immune to;
- a repeat-save group where one of two conditions stops it acting;
- an automatic failure;
- the same dice before the window whichever way it is answered;
- replay and undo across a window, and the public view.

Measure the rule against always spending on three holders with different use counts (3, 4 and 6), built in a scratch folder, and report the result without tuning.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- Blocked by 216 because both change the save path.
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>
