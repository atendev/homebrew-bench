---
id: 268
title: Set must-see on the shipped spells
type: task
mode: AFK
blocked_by: [266, 267, 276]
---

## Question

Put the `must_see` keys on the shipped spells, with Misty Step's `needs_sight`, as 258 decided.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md), "Tickets to add" item 3 (report: ../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).
- Keep off `main` until [270](270-regen-after-the-must-see-keys.md) has regenerated the rows: the master merges them together.
- Also set Hypnotic Pattern's `target_sees: "effect"` and drop its sight clause, under the same `ShippedSight` step, as [272](272-effects-only-on-a-creature-that-can-see-them.md) decided. Needs its engine ticket, Build target sight on saving throws.
