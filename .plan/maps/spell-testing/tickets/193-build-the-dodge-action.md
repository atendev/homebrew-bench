---
id: 193
title: Build the Dodge action
type: task
mode: AFK
status: closed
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

**Built as 171 decided** (engine 0.1.103). Every Dodge gives the Dodge's benefit, any creature may take `action <actor> dodge [--extra]` in live, and batch takes it only for an uncommanded summon. A new last vintage step `Dodge` keeps older saves on the old behaviour, and the `summons` epoch is 1. No `RULES_EPOCH` bump and no regen: `bench baseline status` shows 0 stale rows and `verify --sample 40` passed. Report: [../assets/193-build-the-dodge-action-report.md](../assets/193-build-the-dodge-action-report.md).

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | implement 16m, audit 32s (1 round) | tools 46 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 148k | cost $1.19 sonnet-5-6 + $0.01 haiku-5-5
