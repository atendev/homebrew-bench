---
id: 284
title: A spell with action id command is taken as the summon order
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T13:50:00Z
---

## Question

A spell action with id `command` is taken as the built-in summon order when the caster holds `bonus_action` summons (`bench-core/src/engine/summoned.rs`), so the Command spell is never cast. Fix it. If the fix changes fight outcomes, it needs a rules vintage step and an epoch decision (ADR 0035, 0036) and counts as a regen ticket.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [259](259-build-the-command-and-compulsion-entries.md) (report: ../assets/259-build-the-command-and-compulsion-entries-report.md).

## Answer

Fixed in engine 0.1.154. The summon order takes no target, so a `command` that names a target now uses the creature's own `command` ability (the Command spell), and a `command` with no target still orders its summons. A creature with no `command` ability of its own behaves as before.

- **Rules vintage:** new `CommandSpell` step (ADR 0035). Older saves replay as they did.
- **Epoch:** no bump and no regen. No stat block under `data/` has its own `command` ability, and the only `bonus_action` summon is Animate Objects, so no stored row can move. `bench baseline check` reports 0 stale rows.
- **Excluded:** renaming the built-in order, which would break the live command and saved logs. Preferring the creature's own ability every time, which would leave a Command caster unable to order its summons.
- **Limit:** a homebrew ability with id `command` that takes no target is still taken as the order while its user holds `bonus_action` summons.

Report: [284 report](../assets/284-a-spell-named-command-is-taken-as-the-summon-order-report.md).
