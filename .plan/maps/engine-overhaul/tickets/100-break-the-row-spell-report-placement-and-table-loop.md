---
id: 100
title: "Break the row, spell_report::Placement and table loop"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`spell_lift::row::Row.placement` names `spell_report::Placement`, and `spell_report` reads the spell table, so `row`, `spell_report` and `table` import each other in a loop. Move `Placement` (or the type it needs) so the row module does not depend on `spell_report`.

## Done when

- [ ] No import loop between `row.rs`, `spell_report.rs` and `table.rs`.
- [ ] Spells equality pass is byte-identical.
- [ ] Tests pass. No regen.

## Notes

- Source: surfaced by [Fold spell_baseline into the lift generator and collapse the digest wrappers](063-fold-spell-baseline-and-collapse-the-digest-wrappers.md).
- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.

## Resolution
