# 100 Break the row, spell_report::Placement and table loop

Council: single-mode (Claude seat only), briefed by the master. Jev audit, CI and the commit question skipped as briefed.

## Decisions

1. **Where `Placement` lives.** Options: (a) a new `spell_lift/placement.rs`; (b) `spell_lift/row.rs`; (c) keep it in `spell_report` and move `Row.placement` out. Chose (b) (implementer). `Placement` holds `Estimate` (through `Neighbour`), and `Row` holds `Placement`, so a separate module would make a new loop between `row` and `placement`. `row.rs` already holds the data a lift row is made of.
2. **What moved.** `Relation`, `Neighbour`, `Range`, `ReadsLike`, `Placement`, verbatim, into `spell_lift/row.rs`. `impl Relation` (`word`, `opposite`), `relation()`, `place()`, `THIN_PEERS` and the text rendering stay in `spell_report`, which imports the types from `spell_lift::row`. No outside path named the moved types, so nothing is re-exported.
3. **Result.** `row` imports no `spell_report`. `spell_report` -> `table` -> `row`. No loop.

## Evidence

- `baseline generate --spells --fights 1 --threads 4` (release) before and after, scratch `--out`: `cmp` identical, 394,320 bytes.
- `cargo test --workspace`: 1,159 passed, 0 failed. No regen.
