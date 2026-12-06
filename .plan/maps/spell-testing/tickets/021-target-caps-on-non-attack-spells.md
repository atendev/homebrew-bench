---
id: 021
title: Target caps on non-attack spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Bless, Bane and similar spells take every target passed, so `extra_targets` on them is documentary. Who enforces a spell's target count: the engine, or the agent that builds the cast?

Decide:

- Whether the engine refuses a cast that passes more targets than the spell allows at its cast level, for live casts, batch swaps and stat block actions alike
- How the count scales with upcasting, and where the cap is written in the entry
- What happens to existing SRD and homebrew entries, and whether any replay fingerprint moves

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: the map's old fog item, carried from the [archived map](../../../archive/homebrew-bench-map.md) (Target caps on non-attack effects).
- Related: [Cast card](009-cast-card.md) already refuses a wrong target count for live `bench action`; check how far that goes.
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md) and [ADR 0022](../../../../docs/adr/0022-live-spell-casts-reuse-bench-action.md).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
