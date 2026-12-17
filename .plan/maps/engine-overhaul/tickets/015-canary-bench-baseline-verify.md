---
id: 015
title: "Canary: bench baseline verify"
type: task
mode: AFK
status: closed
blocked_by: [010, 014]
claimed: true
---

## Question

Reusing rows is only safe if a behavior change that skipped its epoch bump gets caught. Add `bench baseline verify`: it re-simulates committed rows at their stored fight count and demands bit equality. Seeds are deterministic (ADR 0007), so an honest row always reproduces.

## Done when

- [ ] `bench baseline verify --sample N [--seed S] [--table curve|panel|spells]` re-simulates N random rows and exits non-zero when any row moved, naming each one. `--rows <keys>` checks named rows.
- [ ] A test doctors one number in a scratch copy of a table and sees `verify` fail and name that row. A clean sample passes.
- [ ] The same `--seed` picks the same sample. `--dry-run` prints the rows and the fight count before anything runs.
- [ ] It reads the tables from disk, writes nothing under `data/`, honors `--threads` (default 4) and refuses a debug build like the generators do.
- [ ] Timed and recorded: one curve cell, one panel cell and one lift row at 100 fights.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: A5 (the canary), Q1 (the drift probe). Conflict C6 in [merge notes](../assets/merge-notes.md).
- Files: a new subcommand in `bench/src/main.rs` (or the baseline command file), a new module in bench-core beside `baseline.rs`. It reuses `run_fixture` (`baseline.rs:400`), the panel member run and `spell_lift::run` with shared controls.
- Debug guard: call `refuse_debug_build(allow_debug, fights)` in `bench/src/main.rs` (from [Release-only regen entry point](011-release-only-regen-entry-point.md)). Do not write a second check.
- Cost guide: a curve cell is about 0.3 s. A lift row is 600 spell fights plus its controls, about 20 to 40 s. So the sample size is per table.
- This replaces the exact-regen tests in `calibration.rs` (`:76`, `:124`, `:148`). [Drift checks move from cargo test to the canary](025-drift-checks-move-to-the-canary.md) removes them.
- Baseline: reads only. No number moves.

## Scope change from ADR 0033 (ticket 001)

The failure message names the three causes (changed code, fingerprint gap, nondeterminism) and forbids hand edits. A failing nondeterminism run is kept as evidence. It runs on a larger sample after adoption.

## Resolution

`bench baseline verify` re-simulates committed curve, panel and lift rows at their stored fights and demands bit equality. It exits rc 3 naming every moved row. Flags: `--sample N [--seed S] [--table ...]`, `--rows`, `--dry-run`, `--threads`, `--tables`, `--allow-debug`. Logic is in `bench-core/src/verify.rs`, the CLI in `bench/src/verify.rs`. Tests: 4 integration, 2 unit. Timings in `assets/timings.md`. Report: `assets/015-canary-bench-baseline-verify-report.md`. Audit: round 2 APPROVE, claude 8, gemini 9.

Timing: wall 16m, active 14m, user 0s, wait 1m, blocked 0s | setup 7m, implement 4m, audit 2m (2 rounds), handoff 1m | tools 77 (3 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $2.67 sonnet-5-5 + $0.01 haiku-5-5
