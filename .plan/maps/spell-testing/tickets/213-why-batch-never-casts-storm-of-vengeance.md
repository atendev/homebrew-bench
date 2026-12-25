---
id: 213
title: Why batch never casts Storm of Vengeance and gets no lift from Earthquake
type: research
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Why is Storm of Vengeance `never_cast` in the spell baseline, and why does Earthquake's one cast give 0 win lift?

## Notes

- Source: [101](101-build-earthquake-and-storm-of-vengeance.md) (report: ../assets/101-build-earthquake-and-storm-of-vengeance-report.md).

## Resolution

Both are offered and outscored: `pick_best` takes the highest score and neither spell ever has it. Storm of Vengeance's score counts caster turns 1 and 2 only (`BUFF_HORIZON`), so the turn-3 bolts never count. Lifting the horizon alone makes it cast 137 times with a -5.6% win lift. Earthquake is worth only its Prone. Its one cast (at `08ab99ed`, a round-12 cast on a lone dragon turtle in a fight the control also won) is gone since the panel re-picked after Death Ward; the row now reads `never_cast`.

Evidence: [research](../assets/213-why-batch-never-casts-research.md). Report: [report](../assets/213-why-batch-never-casts-storm-of-vengeance-report.md).

Timing: wall 18m, active 14m, user 0s, wait 3m, blocked 0s | research 12m, audit 4m (2 rounds), record 41s | tools 157 (98 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 160k | cost $1.44 sonnet-5-6 + $0.13 haiku-5-5
