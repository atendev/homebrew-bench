---
id: 142
title: Build Weird and Phantasmal Killer entries
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T14:22:15Z
---

## Question

Add the Weird and Phantasmal Killer entries per 106, give Weird's area `spares: "chosen"` and add it to the spare-allies test, remove the absence pins (`bench-core/src/spell/tests.rs`), and regenerate the spell baseline once. Conjure Elemental (113) does not join this regen: its blockers are resolved, but it is not built.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [106 Weird fear plus repeating damage](106-weird-fear-plus-repeating-damage.md) (report: ../assets/106-weird-fear-plus-repeating-damage-report.md) (Build 2).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## After the engine overhaul

Weird says "each creature of your choice", so it spares allies. The absence pins moved from `spell.rs` to `spell/tests.rs`.

## Answer

Added both entries per 106. Weird's area has `spares: "chosen"` and is in the spare-allies test, the two absence pins are gone, and the spell baseline was regenerated once (7 new rows, no existing row changed). Neither entry has agent clauses: the spare rule and the engine's Frightened already cover what 106 wanted written down. Left out: Conjure Elemental (113), not built.

Known gap: repeat-save damage is not credited to its spell, so `damage_per_cast` reads low for both. Win lift is unaffected. Report: [../assets/142-build-weird-and-phantasmal-killer-entries-report.md](../assets/142-build-weird-and-phantasmal-killer-entries-report.md).
