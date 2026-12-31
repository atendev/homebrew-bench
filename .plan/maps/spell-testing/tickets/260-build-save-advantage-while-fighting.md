---
id: 260
title: Build save Advantage while fighting
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-31T03:52:31Z
---

## Question

Add `advantage: "fighting"` to saving throws as 206 decided and put it on the two Charm spells and on Dominate Person and Dominate Monster.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [206](206-caster-directed-control-spells.md), "Tickets to add" item 2 (report: ../assets/206-caster-directed-control-spells-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

**Built.** A saving throw can say `advantage: "fighting"`, as [206](206-caster-directed-control-spells.md) decided. The target then rolls with Advantage when it is on another side than the caster, on the first save only. Charm Person, Charm Monster, Dominate Person and Dominate Monster use it, and their clause is gone.

- **Read by.** The roll, the planner (including a zone's save) and the cast card, which prints it with the effect. A source that left the fight gives no Advantage.
- **Live.** `bench override` can't change a side, so for a target nobody is fighting yet the live skill adds a temporary Disadvantage to cancel it.
- **Versions.** Engine 0.1.142, a `save advantage` feature epoch at 0, no vintage step or policy change.
- **Tables.** The four entries and the standard casters' blocks (levels 13 to 20 lose the clause) staled curve, panel and spell rows; all were regenerated without `--full`.
- **Proof.** Workspace tests pass, no stale rows, `bench baseline verify --sample 40` reproduced 120 of 120, no test over 10 s, and a live fight showed the Advantage and its cancel.
- **Excluded.** Dominate Beast (206's ticket 3), Advantage on the repeat save, and a new override path for sides.

Report: [260 report](../assets/260-build-save-advantage-while-fighting-report.md).
