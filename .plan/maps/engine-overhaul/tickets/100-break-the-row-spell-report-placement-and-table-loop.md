---
id: 100
title: "Break the row, spell_report::Placement and table loop"
type: task
mode: AFK
status: closed
blocked_by: []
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

Timing: wall 12m, active 12m, user 0s, wait 0s, blocked 0s | setup 12m | tools 24 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 77k | cost $0.70 sonnet-5-5

`Placement`, `Relation`, `Neighbour`, `Range` and `ReadsLike` moved verbatim into `spell_lift/row.rs`, next to `Estimate`, which they hold. `row` imports no `spell_report`, so the loop is gone (`spell_report` -> `table` -> `row`). Spells table at `--fights 1 --threads 4`: byte-identical before and after (394,320 bytes). 1,159 tests pass, no regen. Council (Claude seat) APPROVE 9/10 in round 1, 0 blocking, 2 minor declined (import order, a doc mention of `THIN_PEERS`). Report: [assets/100-break-the-row-spell-report-placement-and-table-loop-report.md](../assets/100-break-the-row-spell-report-placement-and-table-loop-report.md)
