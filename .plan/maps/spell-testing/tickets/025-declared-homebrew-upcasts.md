---
id: 025
title: Declared homebrew upcasts
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

A stat block cast may declare `slot_level` above a homebrew entry's level with `upcast: false`, and it runs scaled because only `--slot` checks the flag. Does `bench start` refuse it?

Decide:

- Whether `bench start` refuses a stat block cast that declares a higher slot on a spell with `upcast: false`, and with what message
- Whether SRD spells follow the same rule
- Whether anything already in the committed fixtures or baselines relies on the loophole

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Cast card](009-cast-card.md) and [Live start with homebrew spells](007-live-start-with-homebrew-spells.md) (engine 0.1.38 refuses `--slot` for monsters and needs `upcast: true` above a homebrew level).
- [ADR 0022](../../../../docs/adr/0022-live-spell-casts-reuse-bench-action.md).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
