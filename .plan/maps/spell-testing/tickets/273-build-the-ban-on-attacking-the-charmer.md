---
id: 273
title: Build the ban on attacking the charmer
type: task
mode: AFK
blocked_by: [260]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T05:19:49Z
---

## Question

Build the ban on a Charmed creature attacking or harming its charmer, and `ends_on_damage` on the two Charm spells, as 262 decided, with the tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [262](262-should-charmed-stop-its-bearer-attacking-the-charmer.md), "Tickets to add" item 1 (report: ../assets/262-should-charmed-stop-its-bearer-attacking-the-charmer-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

Built as [262](262-should-charmed-stop-its-bearer-attacking-the-charmer.md) decided. A Charmed creature can't attack its charmer or aim a harmful effect at it, live and in batch (rules vintage `CharmerBan`, feature `charmed` at 1). Charm Person and Charm Monster end on damage, and Charm Person only takes Humanoids.

One case 262 did not name: a new harmful aura follows its caster, so it can't be placed clear. It is cast and leaves the charmer out.

Regen (stale rows only): the curve and panel values did not move. 13 lift rows moved, all Charm Person or Charm Monster; several Charm Person rows now read `never_cast`. `baseline verify --sample 40` passed 120 of 120. All tests pass and no test takes over 10 s.

Audit and build decisions: [report](../assets/273-build-the-ban-on-attacking-the-charmer-report.md).
