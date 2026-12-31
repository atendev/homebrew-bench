---
id: 269
title: Set must-see on the stat blocks
type: task
mode: AFK
blocked_by: [266, 267, 276]
---

## Question

Put the `must_see` keys on the stat blocks through the importer and fixtures, as 258 decided.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md), "Tickets to add" item 4 (report: ../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).
- Keep off `main` until [270](270-regen-after-the-must-see-keys.md) has regenerated the rows: the master merges them together.
- Also set the ghost's `target_sees: "user"` if 210 didn't, and model the doppelganger's Unsettling Visage if that needs no engine work, as [272](272-effects-only-on-a-creature-that-can-see-them.md) decided. Needs its engine ticket, Build target sight on saving throws.
