---
id: 029
title: Caster-anchored end-of-turn durations
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

"Until the end of your next turn" on another creature has no unit, so intake writes `rounds: 1` and flags it as one turn short. Does the duration vocabulary gain the unit?

Decide:

- Whether the vocabulary gains a caster-anchored end-of-turn unit, and its name
- How it relates to the source-anchored `rounds: N` and `until_end_of_next_turn`
- Which existing entries (SRD and intake guidance) switch to it

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) and [Build rounds per round](020-build-rounds-per-round.md).
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md): the vocabulary is closed, so a new unit is a deliberate change.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
