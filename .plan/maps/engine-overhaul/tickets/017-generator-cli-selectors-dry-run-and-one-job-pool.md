---
id: 017
title: "Generator CLI: selectors, dry run and one job pool"
type: task
mode: AFK
status: closed
blocked_by: [016]
---

## Question

The CLI cannot regenerate one monster, one spell or one level, and it cannot say what a run will cost before it starts. Parallelism is per spell, so one heavy spell runs on one thread (bane: about 345 s at 100 fights). Add selectors and a dry run, and put every job in one pool.

## Done when

- [ ] `--fixture <id>...`, `--spell <id>...` and `--level <n>...` limit a run. The selected rows are merged into the committed table, and the rest are untouched.
- [ ] `--dry-run` prints the rows that would run and the total fight count, and runs nothing.
- [ ] A CLI test runs `baseline generate --spells --spell sleep --fights 1 --out <tmp>` and `baseline panel --fights 1 --out <tmp>` on the passing path. Neither command has any test today.
- [ ] One pool runs row x member x shape jobs. Timed: `generate --spells --spell bane --fights 5 --threads 4` against `--threads 1` (17.8 s at the audit). Output is identical.
- [ ] The baseline arms live in their own file, one function per arm, with one progress helper (four copies today).

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench` (new flags must reach the command catalog and the skill docs).
- Sources: A6, Q2 (`--only`, `--levels`, `--dry-run`), Q11 (main.rs baseline arm), missing test (e). Conflict C5 in [merge notes](../assets/merge-notes.md).
- From [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): the interface is in `bench-core/src/regen.rs` (`Regen {mode, selector, prior}`, `Selector::Only(ids)`). The CLI `--full` ignores `--out` (prior is `None`); `Regen::full_over` keeps rows outside the selector, for a selected `--full` run. A unit with no committed row always runs. Add the selector flags there and wire `only` from them.
- Files: `bench/src/main.rs:450-490` (`BaselineAction` has no subset flags), `:1260` (`only: vec![]` hard-coded), `:1172-1298`, `spell_baseline.rs:96-97, 111-133` (parallel over spells with `threads: 1` inside).
- Incremental is the default, so there is no `--stale-only` flag. `--full` comes from ticket 016.
- The pool is the same one [Monster batch honors --threads](021-monster-batch-honors-threads.md) will use.
- Baseline: moves no numbers. No regen.

## Scope change from ADR 0033 (ticket 001)

Unchanged. The ADR 0033 provenance and evidence rules apply to rows it writes.

## Resolution

Done. `bench baseline generate` and `baseline panel` take `--fixture <id>...` (curve), `--spell <id>...` (with `--spells`) and `--level <n>...` (panel). A selected unit is rerun and merged into the table at `--out`; every other row is kept. An unknown id is `not_found`; a selector for another table is `invalid_argument`. `--dry-run` prints `would_run`, `reused`, `fights` and a `note`, writes nothing and skips the debug-build refusal. The three arms live in `bench/src/generate.rs` (one function each, one `progress_line`, one `refuse_debug_build`, both `pub(crate)`). `spell_lift::run_shared` is split into `LiftRun::{prepare, pair, finish, jobs}` and `spell_baseline::generate_journaled` puts every spell's panel-member jobs in one `run_parallel`, journaling a spell when its last job lands.

Timed on the `fast` build: `generate --spells --spell bane --fights 5` takes 7.0 s at `--threads 4` and 25.9 s at `--threads 1`; the two outputs are byte-identical (`cmp`). Moves no numbers; no regen.

Tests: five new CLI tests (level selector, spells selector with dry run, fixture selector merge, unit-of-its-own-table errors, curve dry run) plus a fresh `baseline panel --fights 1` run (98 s in debug). `spell_baseline` unit test now checks per-job progress labels. The calibration test `committed_spell_baseline_is_current...` still fails, as the map says until ticket 018.

For the merge of the Canary ticket (015): `bench/src/verify.rs` imports `progress_line` and `refuse_debug_build` from `super`; change that line to `use super::{batch_error, checkout_default, default_threads, ok};` plus `use crate::generate::{progress_line, refuse_debug_build};`. `run_shared`, `ControlCache` and `spell_panel::{Job, measure}` keep their signatures. `bench/src/main.rs` conflicts only on the `mod` lines: keep both. A trial merge with that change passes `cargo check --all-targets`.

Audit: two-seat council, approved at round 2 (claude 8, gemini 9). Report: [decision report](../assets/017-generator-cli-selectors-dry-run-and-one-job-pool-report.md).

Decisions: Selectors are one flag per table, and a flag for another table is an error. `--full` plus a selector reruns only the selected units over the prior. `--dry-run` skips the debug refusal. Spell `would_run` lists panel-member jobs; `reused` counts spells.

Timing: wall 43m, active 28m, user 0s, wait 13m, blocked 0s | implement 21m, audit 6m (2 rounds), handoff 14m | tools 127 (9 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 158k | cost $4.12 sonnet-5-5 + $0.02 haiku-5-5
