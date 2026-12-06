---
id: 024
title: Casts before an encounter
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

A spell with `casting_time: long` reads "not measured" in batch, and live mode refuses it at start (ADR 0022). Can batch cast one before initiative, and how does that read against the buff horizon?

Decide:

- Whether a pre-encounter cast exists at all, or the refusal stays
- If it does: how the batch declares it, which spell effects carry into round 1, and for how long
- How the report reads a pre-cast buff against same-level spells that are cast in the fight

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Homebrew spell intake rules](002-homebrew-spell-intake-rules.md) (ADR 0021), [Live spell casting prompts](003-live-spell-casting-prompts.md) (ADR 0022) and [Spell lift report](017-spell-lift-report.md).
- [ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md): the spell lift metric and its rows.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
