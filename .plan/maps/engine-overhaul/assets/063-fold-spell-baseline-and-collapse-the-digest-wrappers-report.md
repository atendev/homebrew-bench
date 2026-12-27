# 063 Fold spell_baseline into the lift generator and collapse the digest wrappers

Council: single-mode (claude seat only; gemini and gpt out of quota). Round 1 DISAPPROVE 6, round 2 APPROVE 8. Used the master's brief (commit always, no question), not the runner's commit gate. Jev audit and CI skipped as briefed.

## Decisions

1. **Where `spell_baseline.rs` goes.** Options: (a) keep a data-only `spell_baseline.rs` and move only `generate`; (b) fold everything into `spell_lift.rs` (would make it over 2,000 lines); (c) make `spell_lift` a directory module with children. Chose (c) (implementer): `spell_lift/generate.rs` (`GenerateSpec`, `plan`, `generate`, journal digest, and the five generate tests, names unchanged; git tracks it as a rename of `spell_baseline.rs`), `spell_lift/table.rs` (`SpellBaseline`, `SpellRows`, status types, `rows`, `control_fingerprints`, `stale_panel_levels`, `read_rows_status`, `table_status`, stamping, `embedded`). `spell_baseline` is no longer a module.
2. **The cycle.** Round 1 council (blocking): `table` imported `Row` and `ControlRow` from the `spell_lift` root while the root used the table. Fixed in a second commit: the row data types (`Row`, `ControlRow` with `key()`, `RowKind`, `RowPlan`, `Estimate`, `MemberLift`, `RowStatus`) moved to `spell_lift/row.rs` and are re-exported from the root. `ControlRow::of` and `fights` stay in the root as a second `impl`. Now `row` <- `table` <- root, and `generate` reads root and table. The table module imports nothing from the root.
3. **What stays.** The seat noted a longer loop that predates this ticket: `row` -> `spell_report::Placement` -> `spell_report` -> `table`. It runs through `spell_report`, not through `spell_lift` and the table. Left alone; surfaced as a new ticket.
4. **Digest.** `digest::digest(state, public)` is the old private `build`. `public_digest` and `live::digest_of` are gone. Callers: `live/history.rs`, five live tests, `bench/src/main.rs` (`state`). A boolean parameter reads worse at call sites; declined as a minor (the ticket asks for one function).
5. **Callers outside my files.** `bench/src` took import-line fixes only: `main.rs` line 26 and line 1061, `verify.rs` line 8, `generate.rs` line 11 plus four use sites (`spell_generate::GenerateSpec`, `plan`, `generate`). `table as spell_baseline` aliases in `main.rs` and `verify.rs` keep every other line untouched; council minor, declined because bench/src belongs to ticket 054. `bench-core/tests/*`, `spell_report.rs`, `verify.rs` import lines, the fingerprint test's source list (`include_str!("../spell_lift/generate.rs")`) and the KNOBS names (`spell_lift::generate::GenerateSpec.*`) follow the move.

## Evidence

- `baseline generate --spells --fights 1 --threads 4` (fast profile, scratch `--out`) from the base (8b998b5) and the final build: `cmp` identical, 453 rows each. Rerun after the second commit: identical.
- `bench baseline status --spells` output and `bench batch --test-spell sleep --fights 2 --threads 1` stdout: byte-identical before and after.
- `cargo test --workspace`: 1,153 passed, 2 ignored, 0 failed; `cargo check --all-targets` has no new warning.

## Declined minors

Two: the boolean parameter on `digest`, and the `table as spell_baseline` aliases in `bench/src`. The double blank line was fixed.
