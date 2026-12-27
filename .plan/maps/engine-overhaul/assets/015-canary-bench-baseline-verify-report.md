# 015 Canary: bench baseline verify, decision report

| Decision | Options | Choice | By | Audit |
|---|---|---|---|---|
| Where the logic lives | all in `bench` / pick, compare and run in `bench-core::verify`, CLI shell in `bench/src/verify.rs` | core module plus thin CLI | implementer | approved |
| Reuse of the generators | new simulation path / call `Job::measure`, `spell_lift::run_shared` per row | reuse; `Job`, `Job::new`, `measure` became `pub(crate)` (only change to `spell_panel.rs`) | implementer | approved |
| Comparison | tolerance / bit equality after dropping stamps (`members`, `fingerprint`, `provenance`, `placement`) | bit equality | implementer | approved |
| Row naming | ad hoc / the status-line text `RowKey` already prints, parsed back by `parse_key` | status-line text | implementer | approved |
| Sampling | N total / N per table, seeded; clock seed printed | N per table | implementer | approved |
| Table loading for `--rows` | load all three / load the tables the keys name | keys name them (round 2 fix) | main thread | gemini 9 |
| Debug build | allow / `refuse_debug_build` above 5 fights, `--allow-debug` | refuse | implementer | approved |
| Lift row cost in `--dry-run` | exact / upper bound | upper bound | main thread | declined, minor |

Audit: round 1 claude 7 (blocking: timings.md lacked the 100-fights-per-member basis, fixed), gemini 8. Round 2 claude 8, gemini 9, both APPROVE. Gpt seat skipped (Copilot credits 18).

Declined minors (one line each):
- No lift integration test: a real lift row costs about 6 s in release and 60 s in debug; the manual fast-binary run of a doctored lift row failed with rc 3.
- Early return in release for the debug-refusal test: the test needs a debug build to exercise it.
- `default_threads` is the project helper, kept.
- `--dry-run` overstates fights for NotMeasured lift rows: it is an upper bound.
- `--sample` is only tested with `--dry-run` in the integration tests: a real sample is covered by named-row tests and the manual run.

Known red, not ours: `baseline_check_with_spells_compares_the_embedded_spell_table` in `bench/tests/cli.rs`.
