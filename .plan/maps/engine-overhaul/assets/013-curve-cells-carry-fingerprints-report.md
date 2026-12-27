# 013 Curve cells carry fingerprints and status names stale rows: decision report

Branch `t3/curve-cell-fingerprints-stale-rows-2` (from `acf717d`, fork point `8f2df56`). Third attempt in total: two builders hit the context limit, this one finished.

## Decisions

1. **Adopt, don't regenerate (ADR 0033 scope change).** Options: stamp from current inputs by hand; regenerate the whole curve (about 3 CPU-hours); adopt rows from the last generation commit (7b0bfff) on differential evidence. Chose adoption through a hidden dev command, `bench baseline stamp-curve --old-effects --adopted-from --engine-version`. It refuses any row whose reachable spell entries differ between the old effects file and the current one. Made by: implementer. Evidence: 341 fixtures, 6820 rows adopted, none exposed; `jq` diff of the committed curve ignoring the new fields is empty; the refusal path was checked on a mutated fireball. A fresh `--fights 1` curve from the 7b0bfff release binary and from this branch gives identical rows (341 fixtures, 6820 cells) after stripping fingerprint, provenance, fixture and inputs fields. engine.rs, tactics.rs, effect.rs, data/fixtures and data/party are byte-identical since 7b0bfff.
2. **Provenance per row.** Options: file-level flag; per-row. Chose per row (`fought` or `adopted`), plus `inputs.adopted_from`. Engine version is provenance only and never read for staleness, so a version bump stales nothing (test).
3. **Staleness is the row fingerprint, nothing else.** `row_status` compares each committed cell's fingerprint with the one its inputs give now. File-level facts (`inputs`: epoch, policy, party hashes per level, knobs) only name which input moved. A missing row and an orphan row count as stale.
4. **Typed status.** The 45-line nested `json!` became `CurveStatus`, `PanelStatus`, `SpellStatus`, `RowCounts`. Curve status reports `rows {total, stale}` and `stale_rows`; the old `current` fields still answer, so the verify skill's doctor works. Skill docs updated (`inputs` replaces `fingerprints`).
5. **Pooled CR cells.** Rebuilt from rows by `Baseline::assemble` (`build_cells`), never carried over; a test shows the committed cells equal `build_cells(fixtures)`.
6. **Journal.** The curve journal digest is keyed by row name from the row fingerprints (`curve_journal_digest(&CurveNow)`).
7. **Rewritten callers.** `calibration.rs:40`, `:218` and `cli.rs:712` run on the per-row check; the regen test ignores `provenance`.
8. **`baseline check` time.** 127 ms on the fast build, against 60 ms before, because `current_curve()` hashes all 6820 rows. Accepted and surfaced as a follow-up (hash only the rows asked for), not fixed here.

## Tests

18 baseline unit tests pass, including: a fixture edit stales only its rows; a party edit at one level stales exactly one row; an engine version bump stales nothing; an epoch bump stales all and orphans the journal; the committed curve is stamped from current inputs and its cells equal `build_cells`. `cargo test --workspace --no-fail-fast`: green except the two known spell-table failures on main (`baseline_check_with_spells_compares_the_embedded_spell_table`, `committed_spell_baseline_is_current_and_covers_every_srd_spell_row`; engine 0.1.86 against spell table 0.1.85, ticket 008).

## Audit (council, two seats: claude and gemini; gpt skipped, Copilot credits 18 <= 20)

- Round 1: claude DISAPPROVE 7, gemini APPROVE 8.
  - Fixed (claude, blocking): nested single quotes in the `bl-fingerprints` journey in `features/baselines.md` broke the shell command. Now uses the `'\''` idiom.
  - Fixed (claude, minor): `RowStatus::summary` took its reasons from the first stale row only. Now the deduplicated union across stale rows.
  - Rebutted (claude, minor): policy id and version are not compared in `moved_inputs`. `inputs.policy` is `tactics::fingerprint`, which hashes id, version and constants (`tactics.rs:117`).
  - Declined (gemini, minor): no test for stale rows at read against unread levels; `stamp_curve` trusts current inputs (dev-only, verified for the 7b0bfff adoption); `row_status` hashes parts directly instead of via `Rows::fingerprint`.
- Round 2: claude APPROVE 9, gemini APPROVE 9. APPROVE.
- Declined, round 2 (claude, minor): no test for the cross-row reason union.

## Surfaced

- Stale reasons stay in the file, per row (file-level epoch, policy and party hashes move per row for mixed-epoch rows). Already known, ticket 016 territory.
- Cut `baseline check` back toward 60 ms by hashing only the rows asked for. Already known.
