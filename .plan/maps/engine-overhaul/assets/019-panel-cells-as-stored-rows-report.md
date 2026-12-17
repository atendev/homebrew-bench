# 019 Panel cells as stored rows: decision report

## Decisions

1. **Where cells live.** Options: (a) a top-level `cells` list; (b) `PanelLevel.cells`. Chose (b): a level keeps its own cells, `single`/`group` stay as the chosen members that lift rows read. Implementer.
2. **Cell shape.** `PanelCell { shape, member (flattened Member), fingerprint }`. A cell holds fights, wins, deaths, win rate, cr, seed, spellcaster flag and the `RowKey::Panel` fingerprint. 3,069 single and 2,535 group cells, 5,604 in all (file 16.7 KB to 2.0 MB).
3. **Selection.** `PanelLevel::from_cells` calls the unchanged `select` over the stored cells (members ordering is by distance then id, so cell order does not matter). Cells are stored in shape then id order.
4. **Staleness.** `level.fingerprint` and `level.pool` (tickets 014, 085) are removed. `PanelLevel::stale_reason` is stale when: no cells, wrong control spell level, a rated fixture has no or a stale single cell, a too-easy single has no or a stale group cell, a group cell is stored where the single is not too easy, or the counts differ. A non-member fixture edit stales only its own cells, and the level reads stale until they re-run.
5. **Generation.** A current level is kept whole. Otherwise only missing or stale cells are fought (single first, then groups for singles over 0.8), the rest are reused in incremental mode. `--full` runs every cell. `reused`/`ran` now count cells.
6. **Stamping.** `stamp_level` becomes `PanelLevel::stamp`, which gives every cell its current fingerprint without fighting.
7. **No panel version bump.** `PANEL_VERSION` stays 1: `cells` has `#[serde(default)]`, and an old file reads as stale ("stores no panel cells").
8. **Equality check.** After one panel pass at 100 fights (10 min 19 s wall at 4 threads), `jq -S` of the new file minus cells equals the old file minus its level `fingerprint` and `pool`: members, win rates and selection fingerprint are identical. No lift row moved: `bench baseline status --spells` reports 0 of 6820 rows stale, 0 of 453 lift rows stale, panel current.
9. **Edit to `spell_lift.rs`.** One test literal (`PanelLevel { ... }` at the panel test helper) changed for the new field; nothing in `batch_spec` or `member_fights`.

## Audit

Single-mode council (claude seat only; gemini and gpt out of quota). Round 1: DISAPPROVE 7. Blocking: the new staleness dropped the control-spell-level check. Fixed (check plus test). Rebutted the party/effects half: party, closure, policy, seed, fights, max rounds and control spell level are inputs of every cell's fingerprint (`row_fingerprint.rs` `RowKey::Panel`). Minor, rebutted: a single crossing 0.8 is caught by its own fingerprint. Round 2: APPROVE 8, no problems. Declined minor problems: 0.

## Tests

`cargo test --workspace` passes (1051 lib tests, 50 + 10 + 5 + 4 others). New or changed: `an_edit_reruns_only_the_edited_fixtures_cells` (a new fixture and an edited member each run only their own cells; unchanged runs zero), the stale-cell case in the `generate` test (one stale cell, one cell runs), `a_level_with_a_missing_or_stale_cell_reads_as_stale`.
