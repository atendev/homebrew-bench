---
id: 280
title: Keep an ally buff the planner would drop for another concentration spell
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T21:14:00Z
---

## Question

The planner can drop an Invisibility held on an ally to cast another concentration spell. Make the recast check count what concentration holds on allies too.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [237](237-let-a-new-concentration-spell-replace-one-that-holds-no-condition.md) (report: ../assets/237-let-a-new-concentration-spell-replace-one-that-holds-no-condition-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

The planner now refuses a new concentration spell while its concentration holds an Invisibility on the standing caster or an ally (`breaks_own_concentration`). Modifiers already counted on anyone, and conditions on opponents are unchanged. Engine 0.1.157. Decided in super-auto.

**Only Invisible.** It is the one modeled condition that helps its bearer. Any other condition on an ally came from friendly fire, so it is no reason to keep concentrating.

**Reach.** No stored fight can meet this today. The planner aims condition spells at opponents only, Invisibility and Greater Invisibility are actions so they can't be pre-cast, and the fixtures' own Invisibility abilities are unmodeled. It can arise from a homebrew spell with a long casting time that gives Invisibility, through a pre-cast.

**No epoch, no vintage step.** No stored row can move, so no epoch. Live mode never asks the planner to choose an action, so no save can replay differently (as in 237 and 265).

**Checks.** `cargo test` passes and clippy reports nothing in the touched files. `bench baseline status` names no stale rows and `bench baseline verify --sample 40` passed on 120 rows. `scripts/slow-tests.sh` not run: the one new test takes under a second.

Report: [assets](../assets/280-keep-an-ally-buff-the-planner-would-drop-for-concentration-report.md).
