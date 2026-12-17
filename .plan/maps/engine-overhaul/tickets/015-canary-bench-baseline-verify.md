---
id: 015
title: "Canary: bench baseline verify"
type: task
mode: AFK
status: open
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


## Handoff

Branch `t3/canary-bench-baseline-verify`, built and tested; all work committed in the wip commit below.

Done: `bench-core/src/verify.rs` (picks, sample, named, parse_key, run), `bench/src/verify.rs` (CLI), one `Verify` variant, one dispatch arm and one `mod` line in `bench/src/main.rs`, `Job`, `Job::new` and `measure` made `pub(crate)` in `spell_panel.rs` (the only visibility change), `bench/tests/verify.rs` (4 tests pass), 2 unit tests, a bullet in `verify-homebrew-bench/SKILL.md`, timings in `assets/timings.md`. All Done-when items met. Doctored lift row fails with rc 3 (manual run on fast binary). The cli.rs red test `baseline_check_with_spells_compares_the_embedded_spell_table` is the known main failure.

Council round 1 (claude + gemini; gpt skipped, Copilot credits 18): claude haiku DISAPPROVE 7. Blocking: timings.md did not say 100 fights per member (fixed: text now explains 1,200 simulated). Minor, to decline: no lift integration test (60 s in debug), early return in release for the debug-refusal test, default_threads is the project helper. Gemini seat started as task `node:delegated-task:command%3Amcp%3Ad7f5e15d-55ad-42b7-b393-5f1a270f67ce%3Adelegate-task%3Ae90bee1b-bc14-4d97-be54-a7f34466555b`; its reply was not read.

Left, in order: read the gemini reply with task_status; run round 2 on the timings fix (round counter is 1 used); deslop is done by hand (nothing to strip); write report `assets/015-canary-bench-baseline-verify-report.md`; Timing close; delete this section; record resolution in the ticket and the Decisions line; commit; push without force; return DONE.

Read first: `bench-core/src/verify.rs`, `bench/src/verify.rs`.

Gemini round 1 reply (read after the first handoff): APPROVE 8, four minor problems. (1) `--rows` without `--table` loads all three tables, so `Table::of` is unused and a missing unrelated table file fails the run. (2) `--dry-run` overstates fights for unmeasured lift rows. (3) `--sample` is only tested with `--dry-run`. (4) The SKILL.md bullet sits in the `vb preflight` list. All minor; fix (1), (2) and (4) cheaply or decline with a line each. Claude seat's blocking timings problem is fixed, so round 2 needs a claude re-check on that hunk plus a gemini confirm of any fixes.
