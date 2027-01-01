---
id: 261
title: Build the controlled modifier and the Dominates
type: task
mode: AFK
blocked_by: [260, 273, 277]
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T13:50:00Z
---

## Question

Build the `controlled` modifier target and the three Dominates as 206 decided, points 1 to 10, with the tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [206](206-caster-directed-control-spells.md), "Tickets to add" item 3 (report: ../assets/206-caster-directed-control-spells-report.md).
- Regen ticket: never run beside another regen ticket. Monster curve rows at party levels 13 and up go stale too.
- From 259: update the `controlled` intake line in `spell-intake.md`.

## Answer

**Built.** `controlled` is a modifier target written in a Charmed condition's `while`, and all three Dominates use it (206 points 1 to 10; [ADR 0038](../../../../docs/adr/0038-the-controlled-modifier-and-the-acting-side.md), CONTEXT.md term **Controlled**, engine 0.1.154). The tests are in `bench-core/src/batch/tests/control.rs`. Dominate Beast is new; Beast and Person carry their creature type limits. The intake and live skill lines are updated.

**Results.** All three Dominate headline rows (party levels 7, 9, 15) read `never_cast`. Legal panel targets: Beast 1 of 12, Person 0 of 12, Monster 8 of 8. That is under 5% cast wherever a legal target exists, so the planner is left alone, and the tables give no batch measure of `controlled`.

**Excluded.** No rules vintage step, no policy version bump, no planner tuning. Dominate Beast is not on the standard casters' spell list. Known limit: an action already resolving (a Multiattack) finishes even if control ends during it.

Report: [decision report](../assets/261-build-the-controlled-modifier-and-the-dominates-report.md).
