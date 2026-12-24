---
id: 193
title: Build the Dodge action
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the Dodge action as 171 decided: every Dodge gives the forced Dodge's benefit, any creature may take `action <actor> dodge [--extra]` in live, and batch chooses it only for an uncommanded summon.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [171 Dodge as an action any creature can take](171-dodge-as-an-action-any-creature-can-take.md) (decision in its Resolution; report: ../assets/171-dodge-as-an-action-any-creature-can-take-report.md).
- Add a `Dodge` vintage step and raise the `summons` epoch to 1. No `RULES_EPOCH` bump and no regen.
- Lands before [SRD summon entries](093-srd-summon-entries.md), so those rows are generated once.

## Resolution

<Filled in at close: the decision and the reason for it.>
