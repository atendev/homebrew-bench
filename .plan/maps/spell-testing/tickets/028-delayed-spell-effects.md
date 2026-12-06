---
id: 028
title: Delayed spell effects
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

The engine never resolves an entry's `delayed` effects, so Acid Arrow and Vitriolic Sphere lift reads low. Do delayed effects get resolved, and on what clock?

Decide:

- Whether the engine resolves `delayed` effects, and whether it uses the source-anchored `rounds` count for their `delay`
- How a delayed effect interacts with concentration, a dead source and a countered cast
- Whether the committed spell baseline and curve move, and how the change is gated

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) and [Build rounds per round](020-build-rounds-per-round.md) (`settings.round_durations`).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
