---
id: 023
title: Flat save bonuses on concentration and repeat saves
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Concentration and repeat saves add a die but no flat timed save modifier. Do spell saves read flat bonuses, and how are old saves gated?

Decide:

- Which flat bonuses count (a timed save bonus, a Bless-style die plus a flat number, proficiency) and where they are stored
- Whether concentration saves and repeat saves read them
- How saves recorded before the change are gated, so replays and the committed baselines stay valid

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: the map's old fog item, carried from the [archived map](../../../archive/homebrew-bench-map.md) (Flat save bonuses on concentration and repeat saves).
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md) governs the effect vocabulary; [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) shows how a behaviour change was gated behind a setting.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
