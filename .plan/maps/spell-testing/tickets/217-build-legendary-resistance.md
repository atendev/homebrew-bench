---
id: 217
title: Build Legendary Resistance
type: task
mode: AFK
status: closed
blocked_by: [216]
claimed: true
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

Built `legendary_resistance` as [188](188-legendary-resistance-and-magic-resistance.md) decided: the effect, the resistance window, the batch spend rule, the planner credit, ADR 0037, the intake rule and the tests. Engine 0.1.115, no epoch bump or vintage step, `baseline verify --sample 40` ok with 0 stale.

The audit changed three things: the spend rule reads a default footing so decider and planner agree, saves set off by an area's damage list no later target, and a damage-triggered repeat save completes no save count.

Measured against always spending (not tuned): the party wins a little more against the rule on the 3 and 4 use holders and about the same on the 6 use one. See [measurement](../assets/217-build-legendary-resistance-measurement.md).

Known limit: saves set off by `bench add` or `bench override` open no window. Report: [217 report](../assets/217-build-legendary-resistance-report.md).

Timing: wall 39m, active 38m, user 0s, wait 35s, blocked 0s | setup 17m, implement 6m, audit 12m (3 rounds), handoff 3m | tools 139 (10 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 195k | cost $3.89 sonnet-5-6 + $0.04 haiku-5-5
